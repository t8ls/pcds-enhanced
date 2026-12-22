//! Optional server-side water following for stock client replicas. Never destroy/recreate the
//! authoritative object; reuse its existing world/net IDs and full fresh spawn state.

use std::{collections::BTreeMap, sync::OnceLock, time::{Duration, Instant}};

use super::{growers, is_active};
use crate::{clock::GameTime, game::Game, net::{NetObj, Target}, protocol};

const EPSILON: f32 = 0.02;
const STEP_METERS: f32 = 0.45;
const SETTLE: Duration = Duration::from_millis(400);
const COOLDOWN: Duration = Duration::from_secs(8);
const CHECK_SECONDS: f32 = 0.75;
const RANGE: f32 = 120.0;
const INTERACTION_RADIUS: f32 = 12.0;
const BURST: usize = 4;

#[derive(Default)]
pub(super) struct State {
    next: GameTime,
    // (client, net id) -> last position sent through ordinary spawn/scene sync or this feature.
    presented: BTreeMap<(u64, u64), DisplayState>,
    hidden: Vec<Pending>,
}

#[derive(Clone, Copy)]
struct DisplayState {
    y: f32,
    delay_until: Option<Instant>,
}

impl DisplayState {
    fn new(y: f32) -> Self {
        Self { y, delay_until: None }
    }

    fn should_refresh(self, y: f32, now: Instant) -> bool {
        y.is_finite() && self.y.is_finite() && (y - self.y).abs() >= STEP_METERS
            && self.delay_until.is_none_or(|t| now >= t)
    }
}

struct Pending {
    client: u64,
    net: u64,
    due: Instant,
}

pub(super) fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| crate::config::dev("water-follow").is_some())
}

fn active_device(game: &Game, wo: i32) -> bool {
    is_active(game, wo) && game.ext.machines.list.get(&wo).is_some_and(|s| s.floater.is_some())
}

fn eligible_replica(game: &Game, wo: i32) -> Option<&NetObj> {
    let w = game.wos.get(&wo)?;
    let o = game.net.objects.get(&w.net?)?;
    if o.scene || o.parent.is_some() || o.wo != Some(wo) || !is_active(game, wo) {
        return None;
    }
    let linked_algae = game.data.groups[w.group].id == "Algae1Seed"
        && game.ext.machines.grower_of(wo).is_some_and(|parent| {
            active_device(game, parent) && game.wos.get(&parent).is_some_and(|p|
                matches!(game.data.groups[p.group].id.as_str(), "AlgaeGenerator1" | "AlgaeGenerator2"))
        });
    // A linked crop uses the generic item prefab. While held by the grower
    // it has no live physics stream, even if the prefab has a transform.
    if linked_algae && o.owner == 0 && game.is_held(wo) { return Some(o); }
    (active_device(game, wo) && o.behaviour("NetworkTransform").is_none()
        && o.behaviour("ClientNetworkTransform").is_none()).then_some(o)
}

/// Capture the old display position before the authoritative machine update moves
/// a newly spawned device or crop. Existing client baselines must retain their age.
pub(super) fn before_move(game: &mut Game, wo: i32) {
    if !enabled() { return; }
    let Some(o) = eligible_replica(game, wo) else { return };
    let (net, y) = (o.id, o.position[1]);
    for c in game.clients.values().filter(|c| c.approved && c.ready.is_some()) {
        game.ext.machines.water_follow.presented.entry((c.id, net)).or_insert(DisplayState::new(y));
    }
}

pub(crate) fn joined(game: &mut Game, client: u64) {
    if !enabled() { return; }
    // Called beside the full scene serialization, before any subsequent machine tick.
    let baseline: Vec<_> = game.net.objects.values()
        .filter_map(|o| eligible_replica(game, o.wo?).map(|replica| (replica.id, replica.position[1]))).collect();
    game.ext.machines.water_follow.presented.extend(baseline.into_iter().map(|(net, y)| ((client, net), DisplayState::new(y))));
}

fn inventory_in_use(game: &Game, wo: i32, client: u64, distance: f32) -> bool {
    // At arm's length a world object's panel/collider can be in use without a watch yet.
    // The client may also keep passive watches on a machine even from across the lake.
    if distance <= INTERACTION_RADIUS { return true; }
    // Don't infer that a far-away player is still in a machine menu merely from a streamed proxy
    // watch. Keep them out of the refresh window if they might be remotely watching its inventory.
    let w = &game.wos[&wo];
    distance <= 24.0 && std::iter::once(&w.linked_inventory).chain(&w.secondary_inventories)
        .any(|inv| game.watchers.get(inv).is_some_and(|watchers| watchers.contains_key(&client)))
}

pub(crate) fn tick(game: &mut Game) {
    if !enabled() || game.time < game.ext.machines.water_follow.next { return; }
    game.ext.machines.water_follow.next = game.time + CHECK_SECONDS;
    let now = Instant::now();
    let clients: Vec<_> = game.clients.values().filter(|c| c.approved && c.ready.is_some())
        .filter_map(|c| game.net.objects.get(&c.player?).map(|o| (c.id,o.position))).collect();
    let devices: Vec<_> = game.ext.machines.list.keys().filter(|&&id| active_device(game,id)).copied().collect();
    let mut objects = devices.clone();
    for wo in devices {
        for (crop, pos) in growers::floating_crop_positions(game, wo, 0.0) {
            let w = &game.wos[&crop];
            let dy = pos[1] - w.position[1];
            if let Some(o) = eligible_replica(game, crop) {
                let net = o.id;
                // Seed baselines for freshly spawned crops before their first move.
                for (id, _) in &clients {
                    game.ext.machines.water_follow.presented.entry((*id,net)).or_insert(DisplayState::new(w.position[1]));
                }
                if dy.abs() > EPSILON {
                    game.wos.get_mut(&crop).unwrap().position = pos;
                    game.net.move_object(net, pos, None);
                }
                objects.push(crop);
            }
        }
    }
    let mut made = 0;
    for wo in objects {
        let Some(o) = eligible_replica(game,wo) else { continue };
        let (net, pos) = (o.id, o.position);
        for &(client, p) in &clients {
            let d = (p[0] - pos[0]).hypot(p[2] - pos[2]);
            let state = *game.ext.machines.water_follow.presented.entry((client,net)).or_insert(DisplayState::new(pos[1]));
            if made >= BURST || d > RANGE || !state.should_refresh(pos[1], now)
                || inventory_in_use(game, wo, client, d)
                || game.ext.machines.water_follow.hidden.iter().any(|h| h.client == client && h.net == net)
            {
                continue;
            }
            game.out_to(Target::Only(client), protocol::destroy_object(net));
            game.ext.machines.water_follow.hidden.push(Pending { client, net, due: now + SETTLE });
            made += 1;
        }
    }
    let State { presented, .. } = &mut game.ext.machines.water_follow;
    presented.retain(|(client, net), _| game.clients.contains_key(client) && game.net.objects.contains_key(net));
}

/// Always finish a queued hide, even while the world is paused or if a client moves away.
/// Drain the queue before worker handoff. A harvested object must never be shown again.
pub(crate) fn finish_pending(game: &mut Game, force: bool) {
    if game.ext.machines.water_follow.hidden.is_empty() { return; }
    let now = Instant::now();
    let mut pending = std::mem::take(&mut game.ext.machines.water_follow.hidden);
    pending.retain(|h| {
        if !force && now < h.due { return true; }
        if !game.clients.get(&h.client).is_some_and(|c| c.approved) { return false; }
        let Some(o) = game.net.objects.get(&h.net) else { return false };
        let y = o.position[1];
        let body = [vec![1], o.scene_object(game.net.scene_handle)].concat();
        game.net.out.push((Target::Only(h.client), protocol::CREATE_OBJECT, body));
        game.ext.machines.water_follow.presented.insert((h.client,h.net),DisplayState { y, delay_until: Some(now+COOLDOWN) });
        info!("water follow: refreshed network object {} for one observer at Y {:.3}", h.net, y);
        false
    });
    game.ext.machines.water_follow.hidden = pending;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn threshold_uses_last_display_height_in_either_direction() {
        let now=Instant::now();
        let s=DisplayState::new(100.0);
        assert!(!s.should_refresh(100.2,now));
        assert!(s.should_refresh(100.5,now));
        assert!(s.should_refresh(99.5,now));
        assert!(!s.should_refresh(f32::NAN,now));
    }
    #[test]
    fn cooldown_defers_without_advancing_the_baseline() {
        let now=Instant::now();
        let s=DisplayState { y:100.0, delay_until:Some(now+COOLDOWN) };
        assert!(!s.should_refresh(101.0,now));
        assert!(s.should_refresh(101.0,now+COOLDOWN));
        assert!(!s.should_refresh(100.2,now+COOLDOWN));
    }
}
