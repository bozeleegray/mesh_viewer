//! The baseline figures of `dnd-minis/src/catalog.py` as that program finishes them, for Mesh Viewer: the model
//! `baseline_KEY` scaled to its base and put on it. Not engraved, like every model here.
use crate::bases::{Style, base_dims, on_base};
use crate::{Built, Cfg, Result, models};

/// Before the key of a baseline figure, whose key is often that of a detailed one ("zombie").
pub const PREFIX: &str = "catalog-";

/// Categories "heroes" and "npcs" of `ROSTER`; every other figure is a monster.
const HEROES: [&str; 16] = [
    "tabaxi_storm_cleric_hammer", "tabaxi_storm_cleric_lightning", "human_fighter", "elf_wizard", "dwarf_cleric",
    "dwarf_fighter", "halfling_rogue", "half_orc_barbarian", "tiefling_warlock", "dragonborn_paladin", "gnome_bard",
    "elf_ranger", "human_monk", "half_elf_sorcerer", "human_druid", "tabaxi_rogue",
];
const NPCS: [&str; 18] = [
    "innkeeper", "barmaid", "blacksmith", "village_elder", "merchant", "farmer", "town_guard_spear",
    "town_guard_halberd", "guard_captain", "priestess", "hooded_stranger", "wizard_mentor", "mayor", "child",
    "herbalist", "lamplighter", "hunter", "beggar",
];
/// On a base of 50 mm; the others stand on 25 mm.
const LARGE: [&str; 6] = ["dire_wolf", "giant_spider", "owlbear", "young_dragon", "ogre", "killer_whale"];
/// `FIT_TO_BASE`: made smaller if they reach over the edge.
const FIT: [&str; 9] =
    ["wolf", "dire_wolf", "giant_rat", "boar", "giant_bat", "giant_spider", "young_dragon", "owlbear", "ooze"];

/// The model of a figure and the factor by which `creatures.py` enlarges it.
fn model(key: &str) -> (String, f64) {
    match key {
        "dire_wolf" => ("baseline_wolf".into(), 1.75),
        _ => (format!("baseline_{key}"), 1.0),
    }
}

pub fn has(key: &str) -> bool {
    let name = model(key).0;
    models::MODELS.iter().any(|(k, _)| *k == name)
}

fn diameter(key: &str) -> f64 {
    if LARGE.contains(&key) { 50.0 } else { 25.0 }
}

fn style(key: &str) -> Style {
    if HEROES.contains(&key) {
        Style::Flagstone
    } else if NPCS.contains(&key) {
        Style::Cobblestone
    } else {
        Style::Rocky
    }
}

pub fn build(key: &str, cfg: &Cfg) -> Result<Built> {
    let (name, mut scale) = model(key);
    let (_, figure) = crate::build(&name, cfg)?.pieces.swap_remove(0);
    let diam = diameter(key);
    if FIT.contains(&key) {
        let (props, n, _) = figure.to_mesh_f32();
        let reach = props.chunks_exact(n).map(|p| f64::from(p[0].hypot(p[1]))).fold(0.0, f64::max) * scale;
        scale *= ((diam / 2.0 - 0.4) / reach).min(1.0);
    }
    // sunk into the relief, and never exactly on a face of the base (`minilib.on_base`)
    let figure = figure.scale(scale, scale, scale).translate(0.00113, 0.00071, base_dims(diam).1 - 0.3137);
    Ok(on_base(cfg, diam, style(key), 5, &[figure])?.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lists above are those of `catalog.py`.
    #[test]
    fn roster_is_that_of_catalog_py() {
        let source = include_str!("../../dnd-minis/src/catalog.py");
        let between = |a: &str, b: &str| source.split_once(a).unwrap().1.split_once(b).unwrap().0;
        let mut fit: Vec<&str> = between("\nFIT_TO_BASE = {", "}").split('"').skip(1).step_by(2).collect();
        let mut ours = FIT.to_vec();
        fit.sort_unstable();
        ours.sort_unstable();
        assert_eq!(fit, ours);
        let mut n = 0;
        for line in between("\nROSTER = {", "\n}").lines() {
            // `    "key": ("category", "Name", "M",`
            let q: Vec<&str> = line.split('"').collect();
            let [_, key, _, category, _, _, _, size, ..] = q[..] else { continue };
            let want = match category {
                "heroes" => Style::Flagstone,
                "npcs" => Style::Cobblestone,
                _ => Style::Rocky,
            };
            assert_eq!((style(key), diameter(key)), (want, if size == "L" { 50.0 } else { 25.0 }), "{key}");
            assert!(has(key), "{key}");
            n += 1;
        }
        assert_eq!(n, 60);
        assert!(!has("kuo_toa"));
    }
}
