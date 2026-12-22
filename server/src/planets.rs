//! SpaceCraft.PlanetNetworkLoader and PlanetUnlocker, server side: the whole session moving to
//! another planet (SwitchToPlanetServerRpc), what the server does once that planet is loaded
//! (SessionController's planetIsLoaded), and the unlocked planets. Also WorldRandomizer and
//! Unity.Mathematics.Random, and the hooks of the instance, loot and toxic-area ports.
//!
//! Where the port differs from the game, because the server has no scene:
//! - The landing spot on a planet that has a departure platform is the platform's
//!   MachineDeparturePlatform._landingPosition child; with game tables extracted before the
//!   dump carried its pose, the platform's own position and rotation stand in for it.
//! - The host loads the new planet's scene before planetIsLoaded runs; here it runs right after
//!   the RPC, in the same tick.
//! - Only planets in _availablePlanets can be travelled to (the game does not check): the
//!   standalone server offers the free planets and the DLC planets the operator states they own
//!   (the rule world.dlcPlanets), because it cannot ask Steam about an account.

mod loot;

use std::collections::HashMap;

use serde_json::json;

use crate::doc::Doc;
use crate::data::stable_hash;
use crate::geometry::MathRandom;
use crate::game::{Args, Game};
use crate::model::WorldObject;
use crate::net::{enc, Target};

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct State {
    pub instances: crate::instances::State,
}

fn singleton_group(game: &Game, class: &str, field: &str) -> Option<usize> {
    game.data.group_of_ref(game.data.singletons[class][field].as_str()?)
}

fn interplanetary_pod(game: &Game) -> Option<usize> {
    singleton_group(game, "PlanetNetworkLoader", "_interplanetaryPodGroup")
}

/// A DLC planet whose ground the tables do not hold: its ore veins, water, toxic areas and world
/// instances are in scenes/<planet>.json, which `pcds extract` reads from the game folder (tables
/// from before the server knew the DLC planets have none). A world there would run on an empty
/// ground, so it does not start; the text says what to do.
pub fn ground_missing(game: &Game, index: usize) -> Option<String> {
    let planet = &game.net_data.planets[index];
    (planet.steam_app_id != 0 && !game.scenes.planets.contains_key(&planet.id)).then(|| {
        format!(
            "{0} is a DLC planet and the game tables have no ground for it (no scenes/{0}.json): its ore veins, water, toxic areas and world instances would be missing and the planet would run empty. Run `pcds extract` to read them from the game folder (or `pcds update`)",
            planet.id
        )
    })
}

/// A world on a DLC planet the operator has not stated they own (`rules.world.dlcPlanets`). The
/// server cannot ask Steam about an account, so it asks the operator, and says exactly what to
/// set. `rules` are the ones the world would run with (at start, or a change being made).
pub fn ownership_unstated(game: &Game, rules: &crate::rules::Rules) -> Option<String> {
    let planet = &game.net_data.planets[game.planet];
    (planet.steam_app_id != 0 && !rules.world.dlc_planets.contains(&planet.id)).then(|| {
        let owned: Vec<&str> = rules.world.dlc_planets.iter().map(String::as_str).chain([planet.id.as_str()]).collect();
        format!(
            "the world is on {0}, a DLC planet. This server cannot ask Steam whether you own it, so you state it: `pcds rules set world.dlcPlanets={1}` (list the DLC planets you own; it is your statement of ownership, not a check). Without it the world does not run on {0}",
            planet.id,
            owned.join(",")
        )
    })
}

// The travel window can select separate progression before the first visit. This
// flag never grants access, creates units, or makes an unavailable DLC selectable.
const SPECIFIC: &str = "_planetsSpecificUnlocks";

fn specific_index(game: &Game, hash: i32) -> Option<usize> {
    let (obj, _) = game.net.find_class("PlanetUnlocker")?;
    let crate::net::VarValue::List(items) = game.net.get(obj, "PlanetUnlocker", SPECIFIC)? else { return None };
    let value = enc::int(hash);
    items.iter().position(|v| *v == value)
}

pub(crate) fn specific_unlocks(game: &Game, hash: i32) -> bool {
    specific_index(game, hash).is_some()
}

fn set_specific_unlocks(game: &mut Game, hash: i32, enabled: bool) {
    use crate::net::ListEvent;
    let Some(i) = game.net_data.planets.iter().position(|p| stable_hash(&p.id) == hash) else { return };
    if !crate::scene::available_planets(game).contains(&i) || ground_missing(game, i).is_some() { return; }
    let event = match (specific_index(game, hash), enabled) {
        (None, true) => ListEvent::Add(enc::int(hash)),
        (Some(at), false) => ListEvent::RemoveAt(at as i32),
        _ => return,
    };
    game.list_events_on("PlanetUnlocker", SPECIFIC, vec![event]);
    game.save_requested = true;
}

/// PlanetUnlocker.GetIsPlanetUnlocked: unlocked planets are the ones with terraformation units.
pub fn is_unlocked(game: &Game, planet_hash: i32) -> bool {
    game.units.planet(planet_hash).is_some()
}

/// PlanetUnlocker.SetPlanetUnlocked: an available planet not unlocked yet becomes unlocked for
/// everyone, and the host's UnlockPlanetClientRpc creates its units.
pub fn set_planet_unlocked(game: &mut Game, index: usize) -> bool {
    let id = game.net_data.planets[index].id.clone();
    let hash = stable_hash(&id);
    if !crate::scene::available_planets(game).contains(&index) || is_unlocked(game, hash) {
        return false;
    }
    game.net.rpc_scene(Target::All, "PlanetUnlocker.UnlockPlanetClientRpc", &[json!(hash)]);
    crate::units::create(game, &id, None);
    // scene::on_client_approved tells joining clients about the saved planets: this is one now.
    game.save.planets.push(json!({ "planetId": id }));
    true
}

/// WorldObjectsHandler.UpdateAllWorldObjectsActivation: objects of other planets go inactive.
fn update_all_world_objects_activation(game: &mut Game) {
    let current = game.planet_hash();
    let objects: Vec<(u64, bool)> = game.wos.values().filter(|w| w.planet_hash() != 0).filter_map(|w| Some((w.net?, w.planet_hash() == current))).collect();
    for (net, active) in objects {
        for class in ["GroupNetworkContainer", "ConstructibleProxy"] {
            if game.net.behaviour_index(net, class).is_some() {
                game.net.set(net, class, "_active", enc::bool(active));
            }
        }
    }
}

/// planetIsLoaded after a planet switch: WorldInstanceHandler closes the opened instance, then
/// SessionController updates the activations (the planet's machines wake up) and unlocks the
/// planet.
fn planet_loaded(game: &mut Game) {
    crate::instances::unload_world_instance(game);
    update_all_world_objects_activation(game);
    crate::machines::planet_loaded(game);
    set_planet_unlocked(game, game.planet);
}

/// Unity's Quaternion.eulerAngles.y, in [0, 360).
fn yaw_degrees(q: [f32; 4]) -> f32 {
    let y = crate::geometry::euler_y(q);
    if y < 0.0 { y + 360.0 } else { y }
}

/// MachineDeparturePlatform.GetLandingTransform: the platform's _landingPosition child, which sits
/// where the dump's pose (relative to the prefab root) puts it; the platform itself without one.
fn landing_transform(game: &Game, platform: &WorldObject) -> ([f32; 3], [f32; 4]) {
    let components = game.data.group_prefabs[&game.data.groups[platform.group].id]["components"].as_array().unwrap_or_default();
    let pose = components.iter().find(|c| c["type"] == "MachineDeparturePlatform").map(|c| c["poses"]["_landingPosition"].clone()).filter(|p| !p.is_null());
    let Some(pose) = pose else { return (platform.position, platform.rotation) };
    let f = |v: &Doc, i: usize| v[i].as_f64().unwrap_or(if i == 3 { 1.0 } else { 0.0 }) as f32;
    let offset = crate::geometry::rotate(platform.rotation, [0, 1, 2].map(|i| f(&pose["position"], i)));
    ([0, 1, 2].map(|i| platform.position[i] + offset[i]), crate::geometry::mul(platform.rotation, [0, 1, 2, 3].map(|i| f(&pose["rotation"], i))))
}

/// PlanetNetworkLoader.SwitchToPlanetServerRpc: the session moves to another planet. The
/// rocket (a world object, 0 for none) has its inventory moved into the arrival pod.
pub fn switch_to_planet(game: &mut Game, planet_hash: i32, rocket_wo: i32, spawn_index: i32) {
    let Some(index) = game.net_data.planets.iter().position(|p| stable_hash(&p.id) == planet_hash) else { return };
    if !crate::scene::available_planets(game).contains(&index) {
        warn!("switch to planet {}: not available in this world (a DLC planet needs the rule world.dlcPlanets to list it: `pcds rules set world.dlcPlanets=NAME`)", game.net_data.planets[index].id);
        return;
    }
    if let Some(why) = ground_missing(game, index) {
        warn!("switch to planet {}: {why}", game.net_data.planets[index].id);
        return;
    }
    let planet_id = game.net_data.planets[index].id.clone();
    let (mut position, mut rotation) = ([0.0f32; 3], [0.0f32, 0.0, 0.0, 1.0]);
    if !is_unlocked(game, planet_hash) {
        let spawns = game.data.asset(&format!("PlanetData:PlanetData-{planet_id}")).map(|p| p["spawnPositions"][spawn_index.max(0) as usize]["positions"].clone());
        let Some(list) = spawns.as_ref().and_then(|s| s.as_array()).filter(|l| !l.is_empty() && spawn_index >= 0) else {
            warn!("switch to planet {planet_id}: no spawn positions {spawn_index}");
            return;
        };
        let spawn = &list[game.rng.range(0, list.len() as i32) as usize];
        let f = |v: &Doc, i: usize| v[i].as_f64().unwrap_or(0.0) as f32;
        position = [0, 1, 2].map(|i| f(&spawn["position"], i));
        rotation = [0, 1, 2, 3].map(|i| f(&spawn["rotation"], i));
    } else {
        let platforms: Vec<usize> = game.data.singletons["PlanetNetworkLoader"]["_departurePlatformGroups"].as_array().into_iter().flatten().filter_map(|r| game.data.group_of_ref(r.as_str()?)).collect();
        if let Some(w) = platforms.iter().find_map(|g| game.first_world_object_of_group(*g, planet_hash)).and_then(|w| game.wos.get(&w)) {
            (position, rotation) = landing_transform(game, w);
        }
    }
    let standard = interplanetary_pod(game);
    let crafting = singleton_group(game, "PlanetNetworkLoader", "_interplanetaryPodSpecificUnlocksGroup");
    let Some(pod_group) = (if specific_unlocks(game, planet_hash) { crafting.or(standard) } else { standard }) else { return };
    // The pod left at the last arrival: its content drops at the new arrival, then it goes.
    // A changed selection must not strand the other pod or its cargo.
    for group in [standard, crafting].into_iter().flatten() {
        let Some(pod) = game.first_world_object_of_group(group, planet_hash) else { continue };
        let inventory = game.wos[&pod].linked_inventory;
        let items = game.inventories.get(&inventory).map(|i| i.items.clone()).unwrap_or_default();
        for wo in items.iter().rev() {
            game.drop_on_floor(*wo, [position[0], position[1] + 2.0, position[2]], [0.0, 0.0, 0.0, 1.0], 0.0, true, false, 0, 0.0, false, 0);
            game.inventories_rpc(0, "InventoriesHandler.RemoveItemFromInventoryServerRpc", &Args(vec![json!(wo), json!(inventory), json!(false)]));
            if let Some(w) = game.wos.get_mut(wo) {
                w.planet = planet_hash;
            }
        }
        game.destroy_world_object(pod, true);
    }
    game.planet = index;
    game.set_on("PlanetNetworkLoader", "_planetIndex", enc::short(index as i16));
    let arrival = [position[0], position[1] + 1.0, position[2]];
    game.net.rpc_scene(Target::All, "PlanetNetworkLoader.SwitchToPlanetClientRpc", &[json!(index), json!(arrival), json!(yaw_degrees(rotation) as i32)]);
    let pod = game.new_world_object_id();
    game.create_world_object(pod_group, pod, true);
    let w = game.wos.get_mut(&pod).unwrap();
    w.position = position;
    // Kept as given (some spawn positions have a zero quaternion: the save then has no "rot");
    // the spawned object's transform gets the identity Unity makes of it.
    w.rotation = rotation;
    w.planet = planet_hash;
    game.instantiate(pod, false, 0);
    if rocket_wo != 0 {
        if let Some(from) = game.wos.get(&rocket_wo).map(|w| w.linked_inventory) {
            let to = game.wos[&pod].linked_inventory;
            game.inventories_rpc(0, "InventoriesHandler.TransferAllItemsServerRpc", &Args(vec![json!(from), json!(to)]));
            game.destroy_world_object(rocket_wo, true);
        }
    }
    planet_loaded(game);
}

/// WorldRandomizer.GetReplacementForGroup: what a mineable group becomes in a world with
/// randomized mineables (the world seed picks it, the same on every peer). Clients replace
/// their scene minables themselves; the server needs it for ore veins (extractors).
pub fn randomized_group(game: &Game, group: usize) -> Option<usize> {
    if game.save.settings["randomizeMineables"].as_bool() != Some(true) {
        return None;
    }
    let refs = |field: &str| -> Vec<usize> { game.data.singletons["WorldRandomizer"][field].as_array().into_iter().flatten().filter_map(|r| game.data.group_of_ref(r.as_str()?)).collect() };
    let all = refs("canBeReplacedBy");
    // ponytail: a world seed of 0 makes the game seed from the clock; here it draws zeros.
    let mut random = MathRandom::new(game.save.settings["worldSeed"].as_u64().unwrap_or(0) as u32);
    let mut list = all.clone();
    let mut replaced = HashMap::new();
    for g in refs("toReplace") {
        let i = random.next_int(0, list.len() as i32) as usize;
        replaced.insert(g, list.remove(i));
        if list.is_empty() {
            list = all.clone();
        }
    }
    replaced.get(&group).copied()
}

pub fn init(game: &mut Game) {
    // The first planetIsLoaded: the save's instances (LoadSavedData), then SetPlanetUnlocked.
    crate::instances::init(game);
    set_planet_unlocked(game, game.planet);
}

pub fn tick(game: &mut Game) {
    crate::instances::tick(game);
}

pub fn rpc(game: &mut Game, client: u64, object: u64, behaviour: u16, name: &str, a: &Args) -> bool {
    match name {
        "PlanetUnlocker.SetPlanetSpecificUnlocksServerRpc" => {
            if game.net.find_class("PlanetUnlocker") == Some((object, behaviour))
                && game.clients.get(&client).is_some_and(|c| c.ready.is_some())
            {
                set_specific_unlocks(game, a.i(0), a.b(1));
            }
        }
        "PlanetNetworkLoader.SwitchToPlanetServerRpc" => switch_to_planet(game, a.i(0), a.i(1), a.i(2)),
        _ => return crate::instances::rpc(game, client, object, name, a) || crate::toxic::rpc(game, client, name, a),
    }
    true
}

pub fn on_instantiated(game: &mut Game, wo: i32) {
    loot::populate_random_inventory(game, wo);
}

pub fn on_destroyed(game: &mut Game, wo: &WorldObject) {
    crate::instances::on_destroyed(game, wo);
}

pub fn inventory_changed(_game: &mut Game, _inventory: i32, _wo: i32, _added: bool) {}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::net::VarValue;

    /// A Prime world with an escape pod, an Iron in a rocket container, and nothing else.
    pub fn game() -> Option<Game> {
        let mut save = crate::save::SaveFile::empty();
        save.world = json!({"terraTokens": 0, "openedInstanceSeed": 0, "openedInstanceTimeLeft": 0});
        save.planets = vec![json!({"planetId": "Prime"})];
        save.objects = vec![
            json!({"id": 208217122, "gId": "EscapePod", "pos": "558.2,2.47,494.1", "rot": "0,0,0,1", "planet": -1140328421}),
            json!({"id": 205000000, "gId": "Container1", "liId": 2, "pos": "560,3,500", "rot": "0,0,0,1", "planet": -1140328421}),
            json!({"id": 205000001, "gId": "Iron"}),
        ];
        save.inventories = vec![json!({"id": 2, "woIds": "205000001", "size": 30})];
        save.stats = json!({"craftedObjects": 0});
        save.settings = json!({"planetId": "Prime", "worldSeed": 620174666, "randomizeMineables": false, "dyingConsequencesLabel": "DropSomeItems"});
        crate::game::test_game(save)
    }

    pub fn rpcs_sent(game: &Game) -> Vec<String> {
        game.net.out.iter().filter(|(_, kind, _)| *kind == crate::protocol::CLIENT_RPC).filter_map(|(_, _, body)| {
            let mut r = crate::wire::Reader::new(body);
            r.packed_u64()?;
            r.packed_u16()?;
            Some(game.net.spec.get(r.packed_u32()?)?.name.clone())
        }).collect()
    }

    #[test]
    fn specific_unlocks_round_trip_and_never_grant_planet_access() {
        use crate::testkit::*;
        let Some((mut g, _)) = world() else { return };
        let name = "PlanetUnlocker.SetPlanetSpecificUnlocksServerRpc";
        if g.net.spec.hash(name).is_none() { assert_ne!(g.net_data.game_version, "2.210"); return; }
        let current = g.planet_hash();
        let other = stable_hash(if g.planet_id() == "Selenea" { "Prime" } else { "Selenea" });
        let unlocker = g.net.find_class("PlanetUnlocker").unwrap().0;
        let planets = g.units.planets.len();
        g.rules.world.dlc_planets.clear();
        for unavailable in [stable_hash("Magnetaris"), stable_hash("Unknown")] {
            send_scene(&mut g, 1, name, &[json!(unavailable), json!(true)]);
            assert!(!specific_unlocks(&g, unavailable));
        }
        g.rules.world.dlc_planets = vec!["Humble".into(), "Toxicity".into(), "Magnetaris".into()];
        for h in [current, other, current] {
            send_scene(&mut g, 1, name, &[json!(h), json!(true)]);
        }
        assert_eq!(list(&g, unlocker, "PlanetUnlocker", SPECIFIC), [enc::int(current), enc::int(other)]);
        assert_eq!(g.units.planets.len(), planets);
        assert!(sent(&g, "PlanetUnlocker.UnlockPlanetClientRpc").is_empty());
        send_scene(&mut g, 1, name, &[json!(other), json!(false)]);
        assert_eq!(list(&g, unlocker, "PlanetUnlocker", SPECIFIC), [enc::int(current)]);
        let mut back = reload(&mut g);
        join(&mut back, 7, "Late");
        assert!(specific_unlocks(&back, current));
        assert!(!specific_unlocks(&back, other));
        back.rules.world.dlc_planets = vec!["Humble".into(), "Toxicity".into(), "Magnetaris".into()];
        send_scene(&mut back, 7, name, &[json!(current), json!(false)]);
        assert!(!specific_unlocks(&reload(&mut back), current));
    }

    #[test]
    fn first_visit_with_specific_unlocks_uses_crafting_pod() {
        use crate::testkit::*;
        let Some(mut g) = game() else { return };
        let rpc = "PlanetUnlocker.SetPlanetSpecificUnlocksServerRpc";
        if g.net.spec.hash(rpc).is_none() { assert_ne!(g.net_data.game_version, "2.210"); return; }
        join(&mut g, 1, "Ann");
        let target = stable_hash(if g.planet_id() == "Selenea" { "Skeo" } else { "Selenea" });
        assert!(!is_unlocked(&g, target));
        send_scene(&mut g, 1, rpc, &[json!(target), json!(true)]);
        assert!(!is_unlocked(&g, target));
        send_scene(&mut g, 1, "PlanetNetworkLoader.SwitchToPlanetServerRpc", &[json!(target), json!(205000000), json!(0)]);
        let group = singleton_group(&g, "PlanetNetworkLoader", "_interplanetaryPodSpecificUnlocksGroup").unwrap();
        let pod = g.first_world_object_of_group(group, target).unwrap();
        assert!(g.inventories[&g.wos[&pod].linked_inventory].items.contains(&205000001));
        let back = reload(&mut g);
        assert!(specific_unlocks(&back, target));
        assert_eq!(back.planet_hash(), target);
    }

    #[test]
    fn math_random_matches_unity_mathematics() {
        // new Random(1): state 1 -> 270369 after the constructor's NextState.
        let mut r = MathRandom::new(1);
        assert_eq!(r.state, 270369);
        assert_eq!(r.next_state(), 270369);
        let mut r = MathRandom::new(123456789);
        let v: Vec<i32> = (0..4).map(|_| r.next_int(0, 5)).collect();
        assert!(v.iter().all(|x| (0..5).contains(x)));
    }

    #[test]
    fn travelling_moves_the_session_and_the_rocket_content() {
        let Some(mut g) = game() else { return };
        let selenea = stable_hash("Selenea");
        assert!(!is_unlocked(&g, selenea));
        let iron = 205000001;
        g.net.out.clear();
        switch_to_planet(&mut g, selenea, 205000000, 0);
        assert_eq!(g.planet_id(), "Selenea");
        assert!(is_unlocked(&g, selenea), "the units of a newly reached planet exist");
        let (loader, _) = g.net.find_class("PlanetNetworkLoader").unwrap();
        assert!(matches!(g.net.get(loader, "PlanetNetworkLoader", "_planetIndex"), Some(VarValue::Plain(b)) if *b == enc::short(2)));
        let sent = rpcs_sent(&g);
        let switch = sent.iter().position(|n| n == "PlanetNetworkLoader.SwitchToPlanetClientRpc").unwrap();
        let unlock = sent.iter().position(|n| n == "PlanetUnlocker.UnlockPlanetClientRpc").unwrap();
        assert!(switch < unlock);
        // The arrival pod on Selenea at the Standard spawn, holding the rocket's content.
        let pod_group = interplanetary_pod(&g).unwrap();
        let pod = g.first_world_object_of_group(pod_group, selenea).unwrap();
        assert_eq!(g.wos[&pod].position, [-415.0, 34.65, -82.0]);
        // The spawn's zero quaternion: kept in the world object (the real host saves the pod
        // without "rot"), the identity on its network object.
        assert_eq!(g.wos[&pod].rotation, [0.0; 4]);
        assert_eq!(g.net.objects[&g.wos[&pod].net.unwrap()].rotation, [0.0, 0.0, 0.0, 1.0]);
        let text = g.snapshot().to_text();
        let saved = text.split('|').find(|r| r.contains(&format!("\"id\":{pod},"))).unwrap();
        assert!(!saved.contains("\"rot\""), "{saved}");
        assert_eq!(g.inventories[&g.wos[&pod].linked_inventory].items, vec![iron]);
        assert!(!g.wos.contains_key(&205000000), "the rocket is gone");
        // Prime's escape pod is now inactive for clients.
        let escape = g.wos[&208217122].net.unwrap();
        assert!(matches!(g.net.get(escape, "ConstructibleProxy", "_active"), Some(VarValue::Plain(b)) if *b == enc::bool(false)));
        assert!(g.save.planets.iter().any(|p| p["planetId"] == "Selenea"));
        // Coming back: Prime is unlocked, there is no platform, so the arrival is at 0,0,0;
        // a second trip to Selenea empties the pod left there onto the floor.
        switch_to_planet(&mut g, stable_hash("Prime"), 0, 0);
        assert_eq!(g.planet_id(), "Prime");
        switch_to_planet(&mut g, selenea, 0, 0);
        assert_eq!(g.wos[&iron].planet, selenea);
        assert!(g.wos[&iron].is_placed());
        assert!(!g.wos.contains_key(&pod), "the old pod is replaced");
    }

    #[test]
    fn arrivals_land_on_the_platform_landing_spot() {
        let Some(mut g) = game() else { return };
        let platform = g.data.group("DeparturePlatform").unwrap();
        let has_pose = g.data.group_prefabs["DeparturePlatform"]["components"].as_array().unwrap().iter().any(|c| c["poses"]["_landingPosition"].is_object());
        assert!(has_pose, "game tables extracted before the dump carried component poses: extract them again");
        let selenea = stable_hash("Selenea");
        switch_to_planet(&mut g, selenea, 0, 0);
        // A departure platform on Selenea, turned a quarter.
        let id = g.new_world_object_id();
        g.create_world_object(platform, id, true);
        let w = g.wos.get_mut(&id).unwrap();
        (w.position, w.rotation, w.planet) = ([100.0, 20.0, 50.0], crate::geometry::from_euler_y(90.0), selenea);
        g.instantiate(id, false, 0);
        switch_to_planet(&mut g, stable_hash("Prime"), 0, 0);
        g.net.out.clear();
        switch_to_planet(&mut g, selenea, 0, 0);
        // _landingPosition sits at (-2.95, 7.062, -9.97) in the platform, turned a quarter more.
        let pod = g.first_world_object_of_group(interplanetary_pod(&g).unwrap(), selenea).unwrap();
        let (p, r) = (g.wos[&pod].position, g.wos[&pod].rotation);
        let expected = [90.03, 27.062, 52.95];
        assert!((0..3).all(|i| (p[i] - expected[i]).abs() < 1e-3), "{p:?}");
        assert!((yaw_degrees(r) - 180.0).abs() < 0.01, "{r:?}");
    }

    /// The travel RPC (a departure platform's SwitchPlanet) moves the world to the planet; a
    /// planet the server does not offer is refused.
    #[test]
    fn players_travel_by_rpc() {
        use crate::testkit::*;
        let Some(mut g) = game() else { return };
        join(&mut g, 1, "Ann");
        send_scene(&mut g, 1, "PlanetNetworkLoader.SwitchToPlanetServerRpc", &[json!(stable_hash("Humble")), json!(0), json!(0)]);
        assert_eq!(g.planet_id(), "Prime");
        send_scene(&mut g, 1, "PlanetNetworkLoader.SwitchToPlanetServerRpc", &[json!(stable_hash("Selenea")), json!(0), json!(0)]);
        assert_eq!(g.planet_id(), "Selenea");
        assert_eq!(sent(&g, "PlanetNetworkLoader.SwitchToPlanetClientRpc").len(), 1);
        let g = reload(&mut g);
        assert_eq!(g.planet_id(), "Selenea", "the save keeps where the world is");
    }


    #[test]
    #[ignore = "requires a fresh 2.210 format-8 export from an owned game"]
    fn fresh_2210_prime_grassland_slope_and_algae() {
        let (net, data, spec, scenes) = crate::game::test_tables().expect("fresh 2.210 game tables required");
        let save = crate::newworld::new_save(&net, &data, "Prime water QA",
            &crate::newworld::Options { planet: Some("Prime".into()), start: "Standard".into(), seed: Some(221006), set: Vec::new() },
            &mut crate::game::Rng::seeded()).unwrap();
        let mut game = crate::game::Game::new(net, data, spec, save, scenes);
        let planet = game.planet_hash();
        // Grassland (16) is tilted and its parent moves along all three axes.
        let ray = [2266.539, 93.45658, 893.001];
        for (total, y) in [(3e6, 76.17814), (26.5e6, 82.31736), (50e6, 88.45658), (13.28e9, 88.45658)] {
            for u in &mut game.units.planet_mut(planet).unwrap().units {
                if u.kind == crate::units::Kind::Terraformation { u.total = total; }
            }
            let hit = crate::water::surface_below(&mut game, ray, 50.0).unwrap();
            assert!((hit - y).abs() < 0.01, "Ti {total}: {hit} vs {y}");
        }
        let build = crate::machines::tests::build;
        let t2 = build(&mut game, "AlgaeGenerator2", [ray[0], 88.45658, ray[2]]);
        let dry = build(&mut game, "AlgaeGenerator2", [ray[0], 188.45658, ray[2]]);
        crate::machines::tick(&mut game);
        assert!(game.inventories[&game.wos[&dry].secondary_inventories[0]].items.is_empty());
        let ids = game.inventories[&game.wos[&t2].secondary_inventories[0]].items.clone();
        assert_eq!(ids.len(), 15);
        for id in ids {
            let [x, y, z] = game.wos[&id].position;
            let surface = crate::water::surface_below(&mut game, [x, ray[1], z], 50.0).unwrap();
            assert!((surface - y - 0.1).abs() < 0.01);
        }
    }

    #[test]
    #[ignore = "release gate: requires a fresh 2.210 format-8 export from an owned game"]
    fn fresh_2210_world_finds_humble_water_and_grows_both_algae_tiers() {
        let (net, data, spec, scenes) = crate::game::test_tables().expect("fresh 2.210 game tables required");
        assert_eq!(net.game_version, "2.210");
        let save = crate::newworld::new_save(&net, &data, "Humble release QA",
            &crate::newworld::Options { planet: Some("Prime".into()), start: "Standard".into(), seed: Some(221006), set: Vec::new() },
            &mut crate::game::Rng::seeded()).unwrap();
        let mut game = crate::game::Game::new(net, data, spec, save, scenes);
        game.rules.world.dlc_planets = vec!["Humble".into()];
        switch_to_planet(&mut game, stable_hash("Humble"), 0, 1);
        assert_eq!(game.planet_id(), "Humble");
        let pos = [478.2061, 227.2642, 1159.504];
        let planet = game.planet_hash();
        for (total, expected) in [(0.69e9, None), (0.7e9, Some(197.8642)), (1.35e9, Some(210.0642)), (2.1e9, Some(222.2642))] {
            for u in &mut game.units.planet_mut(planet).unwrap().units {
                if u.kind == crate::units::Kind::Terraformation { u.total = total; }
            }
            let hit = crate::water::surface_below(&mut game, pos, 50.0);
            match (hit, expected) {
                (Some(y), Some(expected)) => assert!((y - expected).abs() < 0.02, "Ti {total}: {y} vs {expected}"),
                (None,None) => {},
                _ => panic!("Ti {total}: hit={hit:?} vs {expected:?}"),
            }
        }
        // A generator loaded before the surface appears must recover in place.
        let build = crate::machines::tests::build;
        let waiting = build(&mut game, "AlgaeGenerator2", [1405.644, 271.5541, 460.3202]);
        let second = game.wos[&waiting].secondary_inventories[0];
        // CrystalFields (1): the user's second T2 is on a different dynamic surface.
        let shallow_ray = [1405.644, 279.9541, 460.3202];
        for (total, expected) in [(0.19e9, None), (0.20e9, Some(271.5541)),
            (0.45e9, Some(273.2541)), (0.70e9, Some(274.9541)), (2.1e9, Some(274.9541))] {
            for u in &mut game.units.planet_mut(planet).unwrap().units {
                if u.kind == crate::units::Kind::Terraformation { u.total = total; }
            }
            if total <= 0.20e9 {
                for _ in 0..18 {
                    game.time += 1.0;
                    crate::machines::tick(&mut game);
                }
                assert_eq!(game.inventories[&second].items.len(), if expected.is_some() { 15 } else { 0 });
            }
            let hit = crate::water::surface_below(&mut game, shallow_ray, 50.0);
            match (hit, expected) {
                (Some(y), Some(expected)) => assert!((y - expected).abs() < 0.02, "shallow Ti {total}: {y} vs {expected}"),
                (None,None) => {},
                _ => panic!("shallow Ti {total}: hit={hit:?} vs {expected:?}"),
            }
        }
        let t1 = build(&mut game, "AlgaeGenerator1", [485.0, 222.2642, 1165.0]);
        let t2 = build(&mut game, "AlgaeGenerator2", [478.2061, 222.2642, 1159.504]);
        let dry = build(&mut game, "AlgaeGenerator2", [478.0, 222.2642, 100.0]);
        let shallow = build(&mut game, "AlgaeGenerator2", [1405.644, 274.9541, 460.3202]);
        crate::machines::tick(&mut game);
        let count = |id| {
            let ids = &game.inventories[&game.wos[&id].secondary_inventories[0]].items;
            for k in ids { assert!((game.wos[k].position[1]-222.1642).abs()<0.03); }
            ids.len()
        };
        assert_eq!((count(t1), count(t2), count(dry)), (5, 15, 0));
        let ids = &game.inventories[&game.wos[&shallow].secondary_inventories[0]].items;
        assert_eq!(ids.len(), 15);
        assert!(ids.iter().all(|id| (game.wos[id].position[1]-274.8541).abs()<0.03));
    }

    /// The server cannot check DLC ownership, so the operator states it (world.dlcPlanets): travel to
    /// a DLC planet is refused unless the rule lists it, whatever the save lists, and then it needs
    /// the planet's ground in the tables. A world on a DLC planet the rule does not list does not run.
    #[test]
    fn a_dlc_planet_is_travelled_to_only_if_the_operator_states_they_own_it() {
        let Some(mut g) = game() else { return };
        let humble = stable_hash("Humble");
        let index = g.net_data.planet_index("Humble").unwrap();
        let state = |g: &mut Game, planets: &[&str]| g.rules.world.dlc_planets = planets.iter().map(|p| p.to_string()).collect();
        assert!(!crate::scene::available_planets(&g).contains(&index));
        switch_to_planet(&mut g, humble, 0, 0);
        assert_eq!(g.planet_id(), "Prime", "no statement, no Humble");
        // A save that lists Humble (an older server let it stand for the ownership) is no statement.
        g.save.planets.push(json!({"planetId": "Humble"}));
        crate::units::create(&mut g, "Humble", None);
        assert!(!crate::scene::available_planets(&g).contains(&index));
        switch_to_planet(&mut g, humble, 0, 0);
        assert_eq!(g.planet_id(), "Prime", "the save is not the operator's word");
        // Toxicity stated, Humble not: only Toxicity is offered.
        state(&mut g, &["Toxicity"]);
        assert!(!crate::scene::available_planets(&g).contains(&index));
        assert!(crate::scene::available_planets(&g).contains(&g.net_data.planet_index("Toxicity").unwrap()));
        // Stated: the travel works where the tables hold the planet's ground (a stand-in here).
        state(&mut g, &["Humble"]);
        assert!(crate::scene::available_planets(&g).contains(&index));
        let ground = g.scenes.planets.remove("Humble");
        assert!(ground_missing(&g, index).is_some_and(|why| why.contains("pcds extract")), "tables without the planet's ground say what to do");
        switch_to_planet(&mut g, humble, 0, 0);
        assert_eq!(g.planet_id(), "Prime", "no ground, no travel");
        let stand_in = ground.unwrap_or_else(|| g.scenes.planets["Prime"].clone());
        g.scenes.planets.insert("Humble".into(), stand_in);
        assert_eq!(ground_missing(&g, index), None);
        switch_to_planet(&mut g, humble, 0, 0);
        assert_eq!(g.planet_id(), "Humble");
        // On Humble the rule must list it: the start refuses the world otherwise, saying what to set,
        // and so does a rules change that would take the statement away under the players.
        let none = crate::rules::Rules::default();
        let why = ownership_unstated(&g, &none).expect("on Humble without the statement");
        assert!(why.contains("pcds rules set world.dlcPlanets=Humble") && why.contains("statement of ownership"), "{why}");
        let mut stated = none.clone();
        stated.world.dlc_planets = vec!["Humble".into()];
        assert_eq!(ownership_unstated(&g, &stated), None);
        let err = crate::rules::set(&mut g, none).unwrap_err();
        assert!(err.starts_with("world.dlcPlanets: ") && err.contains("world.dlcPlanets=Humble"), "{err}");
        assert_eq!(g.rules.world.dlc_planets, ["Humble"], "the refused change is not applied");
        // A statement that lists more keeps the others in the advice.
        state(&mut g, &["Toxicity"]);
        assert!(ownership_unstated(&g, &g.rules).is_some_and(|w| w.contains("world.dlcPlanets=Toxicity,Humble")));
        // A free planet needs nothing.
        g.planet = g.net_data.planet_index("Prime").unwrap();
        assert_eq!(ownership_unstated(&g, &crate::rules::Rules::default()), None);
    }
}
