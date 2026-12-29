//! SpaceCraft.WaterHandler.IsUnderWater: a position is underwater when it lies inside one of
//! the planet's water boxes, once terraformation has started raising the water. Water boxes
//! move with terraformation (WorldUnitPositioning); the dump holds each box at dump time and
//! the positioning that moves it. In 2.210 the raycast uses dedicated Water layer colliders.
//! Only older game builds use energy boxes as a fallback.

use std::collections::HashMap;

use crate::doc::Doc;
use crate::game::Game;
use crate::geometry::{conj, mul, q, rotate, sub, v3};

#[derive(serde::Serialize, serde::Deserialize)]
struct Volume {
    /// Box in the moving root's local space: center, half size, rotation, scale.
    local_center: [f32; 3],
    half: [f32; 3],
    local_rotation: [f32; 4],
    root_position: [f32; 3],
    root_rotation: [f32; 4],
    #[serde(with = "crate::doc::json")]
    positioning: Doc,
    active: bool,
    #[serde(with = "crate::doc::json")]
    activators: Doc,
    /// WaterVolume.ignoreForEnergyDetection: not water for IsUnderWater, still on the Water layer.
    ignored: bool,
    /// Moved by a SceneInterpolationFromStoryEvent: its world object, starting offset, eased.
    story: Option<(i32, [f32; 3], bool)>,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Water {
    /// Planet id -> its water volumes (loaded from scenes/<planet>.json).
    planets: HashMap<String, Vec<Volume>>,
    // Scene indices are local to the loaded tables. Never trust one from a different snapshot.
    #[serde(skip)]
    anchors: HashMap<i32, Anchor>,
}

#[derive(PartialEq)]
struct Anchor {
    planet: i32,
    position: [f32; 3],
    basin: usize,
    level: f32,
}

impl Water {
    /// Format 8 already reloads every cached planet on restore. Keep the keys in
    /// the same map, with empty lists instead of a second copy of the scene data.
    /// The live cache stays intact even if writing the snapshot fails.
    pub(crate) fn snapshot_index(&self) -> Self {
        Self {
            planets: self.planets.keys().map(|p| (p.clone(), Vec::new())).collect(),
            ..Self::default()
        }
    }

    /// Use the receiving bank's tables for both old full caches and new indices.
    /// Anchors contain scene-local indices and are always rebuilt on demand.
    pub(crate) fn rebuilt(&self, game: &Game) -> Self {
        Self {
            planets: self.planets.keys().map(|p| (p.clone(), load(game, p))).collect(),
            ..Self::default()
        }
    }
}

const SAVED_BASINS: &str = "pcdsWaterBasins";

#[derive(serde::Serialize, serde::Deserialize)]
struct SavedBasin {
    planet: i32,
    group: i32,
    position: [f32; 3],
    level: f32,
    surface: i32,
}

// Table order can change on extraction. Identify the authored surface, not
// its transient index or its current height. Reject ambiguous matches.
fn surface_key(doc: &Doc) -> Option<i32> {
    serde_json::to_string(doc).ok().map(|s| crate::data::stable_hash(&s))
}

fn saved_anchor(game: &Game, wo: i32) -> Option<Anchor> {
    let v = game.save.world.get(SAVED_BASINS)?.get(wo.to_string())?;
    let saved: SavedBasin = serde_json::from_value(v.clone()).ok()?;
    let w = game.wos.get(&wo)?;
    if saved.planet != game.planet_hash() || w.planet_hash() != saved.planet
        || game.data.groups[w.group].hash != saved.group
        || (saved.level - saved.position[1] - 0.25).abs() > 0.01
        || (0..3).any(|i| (w.position[i] - saved.position[i]).abs() > 0.005)
    {
        return None;
    }
    let surfaces = game.scenes.planets.get(game.planet_id())?.water_surfaces.as_ref()?;
    let mut matching = surfaces.iter().filter(|v| !v["box"].is_null()).enumerate()
        .filter(|(_, v)| surface_key(v) == Some(saved.surface));
    let (basin, _) = matching.next()?;
    if matching.next().is_some() { return None; }
    Some(Anchor { planet: saved.planet, position: w.position, basin, level: saved.level })
}

pub(crate) fn forget(game: &mut Game, wo: i32) {
    game.ext.water.anchors.remove(&wo);
    if let Some(saved) = game.save.world.get_mut(SAVED_BASINS).and_then(|v| v.as_object_mut()) {
        saved.remove(&wo.to_string());
    }
}

pub(crate) fn anchor_if_missing(game: &mut Game, wo: i32) {
    if !game.ext.water.anchors.contains_key(&wo) { anchor(game, wo); }
}

pub(crate) fn anchor(game: &mut Game, wo: i32) {
    if let Some(anchor) = saved_anchor(game, wo) {
        volumes(game);
        game.ext.water.anchors.insert(wo, anchor);
        return;
    }
    forget(game, wo);
    let [x, y, z] = game.wos[&wo].position;
    if let Some((basin, level)) = surface_hit(game, [x, y + 5.0, z], 105.0) {
        remember(game, wo, basin, level);
    }
}

pub(crate) fn remember(game: &mut Game, wo: i32, basin: usize, level: f32) {
    let a = Anchor { planet: game.planet_hash(), position: game.wos[&wo].position, basin, level };
    if game.ext.water.anchors.get(&wo) == Some(&a) { return; }
    // Keep an observation only when the machine really sits at the waterline.
    // The optional world header travels through saves and live handoffs alike.
    if (level - a.position[1] - 0.25).abs() < 0.01
        && let Some(surface) = game.scenes.planets.get(game.planet_id()).and_then(|s| s.water_surfaces.as_ref())
            .and_then(|v| v.iter().filter(|d| !d["box"].is_null()).nth(basin)).and_then(surface_key)
    {
        let saved = SavedBasin { planet: a.planet, group: game.data.groups[game.wos[&wo].group].hash, position: a.position, level, surface };
        if !game.save.world[SAVED_BASINS].is_object() { game.save.world[SAVED_BASINS] = serde_json::json!({}); }
        game.save.world[SAVED_BASINS][wo.to_string()] = serde_json::json!(saved);
    }
    game.ext.water.anchors.insert(wo, a);
}

/// Only a previously observed surface can lift a stationary machine beyond its ray origin.
/// Never lengthen placement rays or snap an unknown submerged object to an overhead lake.
pub(crate) fn floater_level(game: &mut Game, wo: i32) -> Option<(usize, f32, f32)> {
    let p = game.wos[&wo].position;
    let origin = [p[0], p[1] + 5.0, p[2]];
    if let Some(a) = game.ext.water.anchors.get(&wo)
        .filter(|a| a.planet == game.planet_hash() && a.position == p)
    {
        let boxes = &game.ext.water.planets[game.planet_id()];
        if let Some(t) = boxes.get(a.basin).and_then(|v| entry(game, v, origin)) {
            let level = origin[1] - t;
            if t <= 0.0 && level > a.level {
                // Refuse to cross another surface in the same column.
                let count = game.scenes.planets.get(game.planet_id()).and_then(|s| s.water_surfaces.as_ref())
                    .map_or(boxes.len(), Vec::len);
                if boxes.iter().take(count).enumerate().any(|(i, v)| i != a.basin
                    && entry(game, v, origin).is_some_and(|d| (a.level..=level).contains(&(origin[1] - d))))
                {
                    return None;
                }
                return Some((a.basin, level, level - a.level));
            }
        }
    }
    surface_hit(game, origin, 105.0).map(|(i, y)| (i, y, 0.0))
}

/// Signed distance to the upper face, including a face above the ray origin.
fn entry(game: &Game, v: &Volume, origin: [f32; 3]) -> Option<f32> {
    let (center, rotation) = box_now(game, v)?;
    let (o, d) = (rotate(conj(rotation), sub(origin, center)), rotate(conj(rotation), [0.0, -1.0, 0.0]));
    // Slabs: the ray's entry and exit along each box axis.
    let (mut enter, mut exit) = (f32::MIN, f32::MAX);
    for i in 0..3 {
        if d[i].abs() < 1e-6 {
            if o[i].abs() > v.half[i] {
                enter = f32::MAX;
            }
            continue;
        }
        let (a, b) = ((-v.half[i] - o[i]) / d[i], (v.half[i] - o[i]) / d[i]);
        enter = enter.max(a.min(b));
        exit = exit.min(a.max(b));
    }
    (enter <= exit).then_some(enter)
}

/// A planet's water volumes, from its scene dump (none for a planet without one: no world starts on a
/// DLC planet whose dump is missing, planets::ground_missing).
fn load(game: &Game, planet: &str) -> Vec<Volume> {
    let mut out = Vec::new();
    let Some(scene) = game.scenes.planets.get(planet) else { return out };
    // First N entries are raycast-only surfaces. Preserve the existing snapshot layout.
    for v in scene.water_surfaces.iter().flatten().chain(&scene.water_volumes) {
        if v["box"].is_null() {
            continue;
        }
        let (root_p, root_r) = (v3(&v["root"]["position"]), q(&v["root"]["rotation"]));
        let b = &v["box"];
        let (box_p, box_r, scale) = (v3(&b["position"]), q(&b["rotation"]), v3(&b["scale"]));
        let center = v3(&b["center"]);
        let size = v3(&b["size"]);
        // Box center in world space at dump time, then in the root's frame.
        let world_center = {
            let c = rotate(box_r, [center[0] * scale[0], center[1] * scale[1], center[2] * scale[2]]);
            [box_p[0] + c[0], box_p[1] + c[1], box_p[2] + c[2]]
        };
        out.push(Volume {
            local_center: rotate(conj(root_r), sub(world_center, root_p)),
            half: [size[0] * scale[0].abs() / 2.0, size[1] * scale[1].abs() / 2.0, size[2] * scale[2].abs() / 2.0],
            local_rotation: mul(conj(root_r), box_r),
            root_position: root_p,
            root_rotation: root_r,
            positioning: v["positioning"].clone(),
            active: shown_at_load(game, v),
            activators: v["activators"].clone(),
            ignored: v["ignoreForEnergyDetection"].as_bool() == Some(true),
            story: v["storyInterpolation"].as_object().map(|s| (s["worldObject"].as_i64().unwrap_or(0) as i32, v3(&s["offset"]), s["ease"].as_bool() == Some(true))),
        });
    }
    out
}

/// A scene object's state when its scene loads: active in the scene, and not hidden by its
/// HideDependingOnTerraStage components (on it and its parents, "activators" in the dump),
/// which decide once and can only hide (an inactive object runs none of its own).
pub fn shown_at_load(game: &Game, object: &Doc) -> bool {
    let active = object["active"].as_bool().unwrap_or(true);
    let activators = object["activators"].as_array().unwrap_or_default();
    active && !activators.iter().filter(|a| a["type"] == "HideDependingOnTerraStage").any(|a| {
        let f = &a["fields"];
        let (unit, start) = (stage_unit(game, &f["terraformStage"]), stage_value(game, &f["terraformStage"]).unwrap_or(0.0));
        (f["hideIfGreater"].as_bool() == Some(true) && unit > start) || (f["hideIfLesser"].as_bool() == Some(true) && unit < start)
    })
}

/// Whether a WorldUnitPositioning among the activators hides the object now (hideBefore /
/// hideAfter, UpdateEvolutionPositioning).
pub fn hidden_by_positioning(game: &Game, activators: &Doc) -> bool {
    activators.as_array().into_iter().flatten().filter(|a| a["type"] == "WorldUnitPositioning").any(|a| {
        let p = &a["fields"];
        let before = stage_value(game, &p["hideBefore"]).is_some_and(|start| (stage_unit(game, &p["hideBefore"]) as f32 as f64) < start);
        let after = stage_value(game, &p["hideAfter"]).is_some_and(|end| (stage_unit(game, &p["hideAfter"]) as f32 as f64) > end);
        before || after
    })
}

fn stage_value(game: &Game, reference: &Doc) -> Option<f64> {
    game.data.asset(reference.as_str()?)?["startValue"].as_f64()
}

fn stage_unit(game: &Game, reference: &Doc) -> f64 {
    let unit = reference.as_str().and_then(|r| game.data.asset(r)).and_then(|s| s["unitType"].as_str()).and_then(crate::units::Kind::from_name);
    unit.map(|k| crate::units::value(game, k, 0)).unwrap_or(0.0)
}

/// The root's position and rotation now (WorldUnitPositioning.UpdateEvolutionPositioning), or None when the
/// volume is hidden by its stage limits.
fn root_now(game: &Game, v: &Volume) -> Option<([f32; 3], [f32; 4])> {
    if !v.active || hidden_by_positioning(game, &v.activators) {
        return None;
    }
    let p = &v.positioning;
    if p.is_null() {
        return Some((v.root_position, v.root_rotation));
    }
    if let Some(start) = stage_value(game, &p["hideBefore"]) {
        if (stage_unit(game, &p["hideBefore"]) as f32 as f64) < start {
            return None;
        }
    }
    if let Some(end) = stage_value(game, &p["hideAfter"]) {
        if (stage_unit(game, &p["hideAfter"]) as f32 as f64) > end {
            return None;
        }
    }
    let (Some(start), Some(end)) = (stage_value(game, &p["startTerraformStage"]), stage_value(game, &p["endTerraformStage"])) else { return Some((v.root_position, v.root_rotation)) };

    let value = stage_unit(game, &p["startTerraformStage"]) as f32;
    let t = if (end as f32 - start as f32).abs() > f32::EPSILON { ((value - start as f32) / (end as f32 - start as f32)).clamp(0.0, 1.0) } else { 0.0 };
    let position = if p["changePosition"].as_bool() == Some(true) {
        let (a, b) = (v3(&p["startPosition"]), v3(&p["endPosition"]));
        [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
    } else { v.root_position };
    let rotation = if v.ignored && p["changeRotation"].as_bool() == Some(true) {
        rotation_at(v3(&p["startRotationEulers"]), v3(&p["endRotationEulers"]), t)
    } else { v.root_rotation };
    Some((position, rotation))
}

// Unity Quaternion.Euler applies Z, X, Y, then Quaternion.Lerp uses the shorter arc.
fn rotation_at(start: [f32; 3], end: [f32; 3], t: f32) -> [f32; 4] {
    fn euler(degrees: [f32; 3]) -> [f32; 4] {
        let [(x, cx), (y, cy), (z, cz)] = degrees.map(|a| (a.to_radians() * 0.5).sin_cos());
        mul([0.0, y, 0.0, cy], mul([x, 0.0, 0.0, cx], [0.0, 0.0, z, cz]))
    }
    let (a, b) = (euler(start), euler(end));
    let sign = if (0..4).map(|i| a[i] * b[i]).sum::<f32>() < 0.0 { -1.0 } else { 1.0 };
    let q = [0, 1, 2, 3].map(|i| a[i] + (sign * b[i] - a[i]) * t);
    let len = q.iter().map(|x| x * x).sum::<f32>().sqrt();
    q.map(|x| x / len)
}

/// The current planet's water volumes (loaded on first use).
fn volumes(game: &mut Game) -> &[Volume] {
    let planet = game.planet_id();
    if !game.ext.water.planets.contains_key(planet) {
        let volumes = load(game, planet);
        game.ext.water.planets.insert(planet.to_string(), volumes);
    }
    &game.ext.water.planets[game.planet_id()]
}

/// SceneInterpolationFromStoryEvent.InOutQuad.
fn in_out_quad(t: f32) -> f32 {
    if (t as f64) < 0.5 {
        (t * 2.0) * (t * 2.0) / 2.0
    } else {
        1.0 - ((1.0 - t) * 2.0) * ((1.0 - t) * 2.0) / 2.0
    }
}

/// How far a story interpolation still holds the volume from its scene position: the
/// starting offset at progress 0 (also before the story event made its world object), none
/// at 1 (UpdateInterpolation: lerp(start, destination, progress)).
fn story_shift(game: &Game, v: &Volume) -> [f32; 3] {
    let Some((wo, offset, ease)) = v.story else { return [0.0; 3] };
    let t = game.wos.get(&wo).map_or(0.0, |w| (w.growth / 100.0).clamp(0.0, 1.0));
    let t = if ease { in_out_quad(t) } else { t };
    offset.map(|o| o * (1.0 - t))
}

/// A volume's box now: world center and rotation; None while the volume is hidden.
fn box_now(game: &Game, v: &Volume) -> Option<([f32; 3], [f32; 4])> {
    let (root, rotation) = root_now(game, v)?;
    let shift = story_shift(game, v);
    let root = [root[0] + shift[0], root[1] + shift[1], root[2] + shift[2]];
    let c = rotate(rotation, v.local_center);
    Some(([root[0] + c[0], root[1] + c[1], root[2] + c[2]], mul(rotation, v.local_rotation)))
}

/// Center, rotation and half size of each water box.
pub type Boxes = Vec<([f32; 3], [f32; 4], [f32; 3])>;

/// The boxes WaterHandler.IsUnderWater tests on the current planet now: world center,
/// rotation and half size of each shown volume; empty before the water starts to rise. They
/// only move with terraformation, so one set serves every check of an energy update.
pub fn underwater_boxes(game: &mut Game) -> Boxes {
    volumes(game);
    let game = &*game;
    let volumes = game.ext.water.planets[game.planet_id()].iter().filter(|v| !v.ignored);
    // _hasWaterStartedToRise: past the earliest stage any volume starts rising at.
    let earliest = volumes.clone().filter_map(|v| stage_value(game, &v.positioning["startTerraformStage"])).fold(f64::MAX, f64::min);
    if crate::units::value(game, crate::units::Kind::Terraformation, 0) <= earliest {
        return Vec::new();
    }
    volumes.filter_map(|v| box_now(game, v).map(|(center, rotation)| (center, rotation, v.half))).collect()
}

/// IsUnderWater against underwater_boxes.
pub fn in_boxes(boxes: &[([f32; 3], [f32; 4], [f32; 3])], position: [f32; 3]) -> bool {
    boxes.iter().any(|(center, rotation, half)| {
        let local = rotate(conj(*rotation), sub(position, *center));
        (0..3).all(|i| local[i].abs() <= half[i])
    })
}

/// Whether the current planet's water is known (its scene dump has water volumes): where it is
/// not, a ray at the Water layer cannot be answered.
pub fn known(game: &mut Game) -> bool {
    !volumes(game).is_empty()
}

/// Physics.Raycast straight down from `origin` against the Water layer, within `distance`: the
/// height of the first water surface hit. A ray that starts inside a box does not hit it.
pub fn surface_below(game: &mut Game, origin: [f32; 3], distance: f32) -> Option<f32> {
    surface_hit(game, origin, distance).map(|(_, y)| y)
}

/// The matching volume index is only valid for the current planet and table set.
pub(crate) fn surface_hit(game: &mut Game, origin: [f32; 3], distance: f32) -> Option<(usize, f32)> {
    volumes(game);
    let game = &*game;
    let mut nearest: Option<(usize, f32)> = None;
    let volumes = &game.ext.water.planets[game.planet_id()];
    let count = game.scenes.planets.get(game.planet_id()).and_then(|s| s.water_surfaces.as_ref())
        .map_or(volumes.len(), Vec::len);
    for (index, v) in volumes.iter().take(count).enumerate() {
        let Some(enter) = entry(game, v, origin) else { continue };
        if enter > 0.0 && enter <= distance && nearest.is_none_or(|(_, n)| enter < n) {
            nearest = Some((index, enter));
        }
    }
    nearest.map(|(index, t)| (index, origin[1] - t))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lake(y: f32) -> Volume {
        Volume {
            local_center: [0.0; 3], half: [20.0, 1.0, 20.0],
            local_rotation: [0.0, 0.0, 0.0, 1.0], root_position: [100.0, y - 1.0, 100.0],
            root_rotation: [0.0, 0.0, 0.0, 1.0], positioning: Doc::Null, active: true,
            activators: Doc::Null, ignored: true, story: None,
        }
    }

    #[test]
    fn snapshot_index_cost_depends_on_planets_not_volume_count() {
        let mut water = Water::default();
        water.planets.insert("Prime".into(), vec![lake(1.0)]);
        water.planets.insert("Humble".into(), Vec::new());
        let encode = |w: &Water| {
            let mut bytes = Vec::new();
            crate::bincodec::append(&w.snapshot_index(), &mut bytes).unwrap();
            bytes
        };
        let small = encode(&water);
        water.planets.get_mut("Prime").unwrap().extend((2..500).map(|i| lake(i as f32)));
        let large = encode(&water);
        // The map's iteration order is unspecified. Check both its size and its contents.
        assert_eq!(large.len(), small.len());
        for bytes in [&small, &large] {
            let index: Water = crate::bincodec::from_slice(bytes).unwrap();
            assert_eq!(index.planets.len(), 2);
            assert!(index.planets["Prime"].is_empty() && index.planets["Humble"].is_empty());
        }
        assert_eq!(water.planets["Prime"].len(), 499);
    }

    #[test]
    fn fast_rise_requires_a_known_basin_and_snapshot_reloads_scene_geometry() {
        let Some(mut g) = crate::machines::tests::game() else { return };
        let key = g.planet_id().to_owned();
        let pos = [100.0, 100.0, 100.0];
        let id = crate::machines::tests::build(&mut g, "AlgaeGenerator1", pos);
        g.ext.water.planets.insert(key.clone(), vec![lake(109.25)]);
        forget(&mut g, id);
        assert!(floater_level(&mut g, id).is_none());
        remember(&mut g, id, 0, 100.25);
        assert_eq!(floater_level(&mut g, id), Some((0, 109.25, 9.0)));
        remember(&mut g, id, 0, 100.25);
        g.ext.water.planets.get_mut(&key).unwrap().push(lake(106.0));
        assert!(floater_level(&mut g, id).is_none(), "must not cross a second lake");
        let expected = load(&g, &key);
        let snapshot = crate::handoff::snapshot(&mut g).unwrap();
        let (n, d, s, scenes) = crate::game::test_tables().unwrap();
        let restored = crate::handoff::restore(n, d, s, &snapshot, scenes).unwrap();
        let actual = &restored.ext.water.planets[&key];
        assert_eq!(actual.len(), expected.len());
        assert!(actual.iter().zip(&expected).all(|(a, b)| a.root_position == b.root_position && a.half == b.half));
    }


    #[test]
    fn dormant_algae_resume_on_matching_water_before_join() {
        let Some(mut g) = crate::machines::tests::game() else { return };
        let key = g.planet_id().to_owned();
        let lake = |active| Volume {
            local_center: [0.;3], half:[24.,1.,24.], local_rotation:[0.,0.,0.,1.],
            root_position:[100.,99.25,100.], root_rotation:[0.,0.,0.,1.],
            positioning:Doc::Null, active, activators:Doc::Null, ignored:true, story:None,
        };
        g.ext.water.planets.insert(key.clone(),vec![lake(false)]);
        let id = crate::machines::tests::build(&mut g,"AlgaeGenerator1",[100.,100.,100.]);
        crate::machines::tick(&mut g);
        let inv = g.wos[&id].secondary_inventories[0];
        assert!(g.inventories[&inv].items.is_empty());
        g.ext.water.planets.insert(key,vec![lake(true)]);
        crate::machines::reconcile_floaters(&mut g);
        let crops = g.inventories[&inv].items.clone();
        assert_eq!(crops.len(),5);
        crate::machines::reconcile_floaters(&mut g);
        assert_eq!(crops,g.inventories[&inv].items);
        for id in crops {assert!((g.wos[&id].position[1]-100.15).abs()<0.02);}
    }
    #[test]
    fn rotation_interpolates_across_zero() {
        let q = rotation_at([0.0, 0.0, 340.0], [0.0, 0.0, 20.0], 0.5);
        assert!(q[3].abs() > 0.99999);
        assert!((rotate(rotation_at([90.0, 0.0, 0.0], [0.0; 3], 0.0), [0., 1., 0.])[2] - 1.0).abs() < 0.0001);
    }

    #[test]
    #[ignore = "requires a fresh 2.210 format-8 export from an owned game"]
    fn fresh_2210_water_layers_all_planets() {
        use serde_json::json;
        for (planet, expected) in [("Prime",156), ("Humble",76), ("Selenea",11), ("Toxicity",142),
            ("Aqualis",52), ("Skeo",98), ("Magnetaris",145)] {
            let mut save = crate::save::SaveFile::empty();
            save.settings = json!({"planetId":planet});
            save.planets = vec![json!({"planetId":planet})];
            save.world = json!({});
            save.stats = json!({});
            let mut g = crate::game::test_game(save).unwrap();
            assert_eq!(g.planet_id(), planet);
            let hash = g.planet_hash();
            let rows = g.scenes.planets[planet].water_surfaces.as_ref().unwrap();
            assert_eq!(rows.len(), expected);
            let active = rows.iter().filter(|r| r["active"].as_bool() == Some(true)).count();
            volumes(&mut g);
            let mut checked = std::collections::BTreeSet::new();
            for level in [0.0, 1.0e15] {
                for u in &mut g.units.planet_mut(hash).unwrap().units { u.total = level; }
                let mut sample = None;
                for i in 0..expected {
                    let v = &g.ext.water.planets[planet][i];
                    assert!(v.ignored);
                    let Some((c, r)) = box_now(&g, v) else { continue };
                    let top = rotate(r, [0.0, v.half[1], 0.0]);
                    let p = [0,1,2].map(|j| c[j]+top[j]);
                    let origin = [p[0],p[1]+1.0,p[2]];
                    let (_, y) = surface_hit(&mut g, origin, 2.0).unwrap_or_else(|| panic!("{planet} {i} {p:?}"));
                    assert!(y >= p[1]-0.02);
                    checked.insert(i);
                    if g.ext.water.planets[planet][i].half[0].min(g.ext.water.planets[planet][i].half[2]) > 15.0 {
                        sample = Some(p);
                    }
                }
                if level > 0.0 {
                    let pos = sample.expect("a large active surface");
                    let t1 = crate::machines::tests::build(&mut g, "AlgaeGenerator1", pos);
                    let t2 = crate::machines::tests::build(&mut g, "AlgaeGenerator2", pos);
                    crate::machines::tick(&mut g);
                    assert_eq!(g.inventories[&g.wos[&t1].secondary_inventories[0]].items.len(), 5, "{planet} at {pos:?}");
                    assert_eq!(g.inventories[&g.wos[&t2].secondary_inventories[0]].items.len(), 15, "{planet} at {pos:?}");
                }
            }
            println!("{planet}: {} / {active} active surfaces sampled, T1 5/5, T2 15/15", checked.len());
            assert_eq!(checked.len(), active, "{planet}");
        }
    }

    #[test]
    fn story_interpolated_water_starts_offset_and_ends_at_its_scene_position() {
        let Some(mut g) = crate::game::test_game(crate::game::tests::save()) else { return };
        let v = Volume { local_center: [0.0; 3], half: [1.0; 3], local_rotation: [0.0, 0.0, 0.0, 1.0], root_position: [10.0, 20.0, 30.0], root_rotation: [0.0, 0.0, 0.0, 1.0], positioning: Doc::Null, active: true, activators: Doc::Null, ignored: false, story: Some((123, [0.0, -400.0, 0.0], true)) };
        // Before the story event made its world object: the starting offset.
        assert_eq!(box_now(&g, &v).unwrap().0, [10.0, -380.0, 30.0]);
        let group = g.data.singletons["SceneInterpolationHandler"]["_interpolationGroup"].as_str().and_then(|r| g.data.group_of_ref(r)).unwrap();
        g.create_world_object(group, 123, true);
        for (growth, y) in [(0.0, -380.0), (25.0, -380.0 + 400.0 * 0.125), (50.0, -180.0), (100.0, 20.0)] {
            g.wos.get_mut(&123).unwrap().growth = growth;
            assert_eq!(box_now(&g, &v).unwrap().0, [10.0, y, 30.0], "progress {growth}");
        }
    }

    /// A machine built underwater has no energy from the start (RequireEnergyHandler.
    /// AddToRequester checks it at once), not only from the next 2 s check: the real host left
    /// a new lamp and generator at the shore out of GetEnergyGroupData right away.
    #[test]
    fn machines_built_underwater_have_no_energy_at_once() {
        let Some((mut g, _)) = crate::testkit::world() else { return };
        let stage = g.data.assets.iter().find(|(k, v)| k.starts_with("TerraformStage:") && v["startValue"].as_f64() == Some(0.0)).map(|(k, _)| k.clone()).unwrap();
        let hash = g.planet_hash();
        let p = g.units.planets.iter_mut().find(|p| p.hash == hash).unwrap();
        let k = crate::units::KINDS.iter().position(|k| *k == crate::units::Kind::Terraformation).unwrap();
        p.units[k].total = 10.0;
        volumes(&mut g);
        let planet = g.planet_id().to_string();
        let positioning = serde_json::json!({"startTerraformStage": stage}).into();
        g.ext.water.planets.get_mut(&planet).unwrap().push(Volume { local_center: [0.0; 3], half: [5.0; 3], local_rotation: [0.0, 0.0, 0.0, 1.0], root_position: [570.0, 3.0, 500.0], root_rotation: [0.0, 0.0, 0.0, 1.0], positioning, active: true, activators: Doc::Null, ignored: false, story: None });
        let (generator, _) = crate::testkit::place(&mut g, "EnergyGenerator1", [570.0, 1.0, 500.0]);
        assert_eq!(g.wos[&generator].energy, 0.0);
        assert!(crate::energy::energy_group_data(&g).iter().all(|e| e[0] != serde_json::json!(g.data.groups[g.wos[&generator].group].hash)));
    }

    #[test]
    fn an_inactive_object_stays_hidden_whatever_its_activators() {
        let Some(g) = crate::game::test_game(crate::game::tests::save()) else { return };
        let positioning = serde_json::json!([{"type": "WorldUnitPositioning", "fields": {}}]);
        assert!(!shown_at_load(&g, &serde_json::json!({"active": false, "activators": positioning}).into()));
        assert!(shown_at_load(&g, &serde_json::json!({"active": true, "activators": positioning}).into()));
    }

    #[test]
    fn rotation_round_trip() {
        let r = crate::geometry::from_euler_y(90.0);
        let v = rotate(r, [1.0, 0.0, 0.0]);
        assert!((v[2] + 1.0).abs() < 1e-5 && v[0].abs() < 1e-5, "{v:?}");
        let back = rotate(conj(r), v);
        assert!((back[0] - 1.0).abs() < 1e-5);
    }
}
