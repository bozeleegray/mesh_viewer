//! The baseline figures of `dnd-minis/src/catalog.py` as that program finishes them, for Mesh Viewer: the model
//! `baseline_KEY` put on its base. Not engraved, like every model here.
use crate::bases::{Style, base_dims, on_base};
use crate::{Built, Cfg, Result};

/// Before the key of a baseline figure, whose key can be that of a detailed one ("killer_whale").
pub const PREFIX: &str = "catalog-";

/// `ROSTER`: key, style of the base by category, diameter of the base (mm).
const FIGURES: [(&str, Style, f64); 4] = [
    ("tabaxi_storm_cleric_hammer", Style::Flagstone, 25.0),
    ("tabaxi_storm_cleric_lightning", Style::Flagstone, 25.0),
    ("lamplighter", Style::Cobblestone, 25.0),
    ("killer_whale", Style::Rocky, 50.0),
];

pub fn has(key: &str) -> bool {
    FIGURES.iter().any(|f| f.0 == key)
}

pub fn build(key: &str, cfg: &Cfg) -> Result<Built> {
    let &(_, style, diam) = FIGURES.iter().find(|f| f.0 == key).ok_or_else(|| format!("no baseline figure \"{key}\""))?;
    let (_, figure) = crate::build(&format!("baseline_{key}"), cfg)?.pieces.swap_remove(0);
    // sunk into the relief, and never exactly on a face of the base (`minilib.on_base`)
    let figure = figure.translate(0.00113, 0.00071, base_dims(diam).1 - 0.3137);
    Ok(on_base(cfg, diam, style, 5, &[figure])?.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The list above is that of `catalog.py`, and every figure has its model.
    #[test]
    fn roster_is_that_of_catalog_py() {
        let source = include_str!("../../dnd-minis/src/catalog.py");
        let roster = source.split_once("\nROSTER = {").unwrap().1.split_once("\n}").unwrap().0;
        let mut found = Vec::new();
        for line in roster.lines() {
            // `    "key": ("category", "Name", "M",`
            let q: Vec<&str> = line.split('"').collect();
            let [_, key, _, category, _, _, _, size, ..] = q[..] else { continue };
            let style = match category {
                "heroes" => Style::Flagstone,
                "npcs" => Style::Cobblestone,
                _ => Style::Rocky,
            };
            found.push((key, style, if size == "L" { 50.0 } else { 25.0 }));
            assert!(crate::models::MODELS.iter().any(|(k, _)| k.strip_prefix("baseline_") == Some(key)), "{key}");
        }
        assert_eq!(found, FIGURES);
        assert!(!has("wolf"));
    }
}
