//! The layers of a battle map, as in `dnd-maps/src/layers.py`.
use super::pdf::{Canvas, Layer};

/// Number and name, visible when the file is opened, never printed (the layers of the DM).
pub struct Row(pub u32, pub &'static str, pub bool, pub bool);

/// 16 and 17 are retired: legend and guide are on the sheets.
pub const LAYERS: [Row; 20] = [
    Row(1, "01 Terrain - full color", true, false),
    Row(2, "02 Terrain - low ink", false, false),
    Row(3, "03 Terrain details", true, false),
    Row(4, "04 Building footprints", true, false),
    Row(5, "05 Building roofs (2D)", false, false),
    Row(6, "06 Elevation and contours", false, false),
    Row(7, "07 Lighting zones", false, false),
    Row(8, "08 Grid - squares", true, false),
    Row(9, "09 Grid - hex flat-top", false, false),
    Row(10, "10 Grid - hex pointy-top", false, false),
    Row(11, "11 Grid coordinates", true, false),
    Row(12, "12 Title and cartouche", true, false),
    Row(13, "13 Place labels", true, false),
    Row(14, "14 Building keys", false, false),
    Row(15, "15 Scale bar and compass", true, false),
    Row(18, "18 DM - secrets and traps", false, true),
    Row(19, "19 DM - encounters and start points", false, true),
    Row(20, "20 Print aids", false, false),
    Row(21, "21 Rules - grid-exact edges", false, false),
    Row(22, "22 Building interiors", true, false),
];

/// Layers of single maps, with the key in the map's file that asks for them.
pub const EXTRA_LAYERS: [(&str, Row); 2] =
    [("tide", Row(23, "23 Tide - high water", false, false)), ("low_tide", Row(24, "24 Tide - low water", false, false))];

impl Row {
    pub fn layer<'a>(&self, art: Canvas<'a>) -> Layer<'a> {
        let Row(number, name, on, never_print) = *self;
        // Interiors are painted straight after the footprints: roofs, grid, labels, keys and DM markers stay on top.
        let paint = if number == 22 { 4.5 } else { number as f64 };
        Layer { number, name: name.to_string(), on, never_print, paint, art }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both tables exist until the last map is ported.
    #[test]
    fn table_is_that_of_python() {
        let source = include_str!("../../../dnd-maps/src/layers.py");
        let py = |b| if b { "True" } else { "False" };
        let row = |Row(n, name, on, never): &Row| format!("({n}, \"{name}\", {}, {})", py(*on), py(*never));
        let common: Vec<String> = LAYERS.iter().map(|r| format!("    {},\n", row(r))).collect();
        assert!(source.contains(&format!("\nLAYERS = [\n{}]\n", common.concat())));
        for (key, r) in &EXTRA_LAYERS {
            assert!(source.contains(&format!("    (\"{key}\", {}),", row(r))), "{key}");
        }
        let extra = source.split_once("\nEXTRA_LAYERS = [\n").and_then(|(_, t)| t.split_once("\n]")).unwrap().0;
        assert_eq!(extra.lines().count(), EXTRA_LAYERS.len());
    }
}
