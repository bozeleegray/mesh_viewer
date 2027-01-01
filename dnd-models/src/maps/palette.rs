//! Colors of the battle maps, as in `dnd-maps/src/maplib/palette.py`: like a watercolor, and light enough to print.

pub type Color = [f64; 3];

/// Share of black in the lines of the grid, and their width.
pub const GRID_GRAY: f64 = 0.25;
pub const GRID_LINE_MM: f64 = 0.35;

/// 0xRRGGBB.
pub const fn hex(c: u32) -> Color {
    [(c >> 16) as f64 / 255.0, (c >> 8 & 255) as f64 / 255.0, (c & 255) as f64 / 255.0]
}

macro_rules! colors {
    ($($id:ident = $hex:literal, $name:literal;)*) => {
        $(pub const $id: Color = hex($hex);)*
        /// Every color with its name in the files of the maps.
        pub const ALL: &[(&str, Color)] = &[$(($name, $id)),*];
    };
}

colors! {
    // ground
    GRASS = 0x9cc25a, "grass";
    GRASS_DARK = 0x6f9a3e, "grass_dark";
    FOREST_FLOOR = 0x86ad4e, "forest_floor";
    FIELD = 0xd8c77a, "field";
    LAMP = 0xf2d36b, "lamp";
    DIRT = 0xd9bc7c, "dirt";
    DIRT_DARK = 0xa8834e, "dirt_dark";
    STONE = 0xb9b3a8, "stone";
    STONE_DARK = 0x857d72, "stone_dark";
    SAND = 0xe6cf96, "sand";
    SNOW = 0xeef1f2, "snow";
    ICE = 0xcde1ea, "ice";
    MUD = 0x8a7050, "mud";
    WOOD = 0x94693f, "wood";
    WOOD_DARK = 0x6f4c2b, "wood_dark";
    LAVA = 0xd0643a, "lava";
    ASH = 0xbeb4ad, "ash";
    ASH_DARK = 0x8d827c, "ash_dark";
    BASALT = 0x8f868c, "basalt";
    BASALT_DARK = 0x4d454e, "basalt_dark";
    REED = 0xa7a35c, "reed";
    REED_DARK = 0x6d6a35, "reed_dark";
    GRAVEL = 0xd3c7a6, "gravel";
    GRAVEL_DARK = 0x9d917a, "gravel_dark";
    MOSS = 0x7f9a4a, "moss";
    FUNGUS_GLOW = 0x9fd3b4, "fungus_glow";
    ALPINE = 0xb0ac84, "alpine";
    ISLET = 0xb0b06e, "islet";
    MOSS_FLOOR = 0x93a55c, "moss_floor";
    // water
    WATER_MURK = 0x8ba08a, "water_murk";
    WATER_MURK_DEEP = 0x4d736f, "water_murk_deep";
    WATER_SHALLOW = 0x86bccc, "water_shallow";
    WATER_DEEP = 0x4b86a6, "water_deep";
    WATER_LINE = 0x2f5f78, "water_line";
    // vegetation
    CANOPY = 0x5e9440, "canopy";
    CANOPY_DARK = 0x3f6e2e, "canopy_dark";
    CANOPY_LIGHT = 0x9cc463, "canopy_light";
    UNDERGROWTH = 0x6f9f45, "undergrowth";
    TRUNK = 0x5d4630, "trunk";
    ROCK_LIGHT = 0xd6d0c4, "rock_light";
    SUN = 0xfff1b8, "sun";
    // relief
    RIDGE_TOP = 0xa9c66a, "ridge_top";
    BANK = 0x9a8c76, "bank";
    BANK_LINE = 0x4a3a2a, "bank_line";
    // paper and ink
    PAPER = 0xffffff, "paper";
    PARCHMENT = 0xf4ecd8, "parchment";
    PARCHMENT_EDGE = 0xb39f78, "parchment_edge";
    INK = 0x3b2a1d, "ink";
    INK_SOFT = 0x6a5f50, "ink_soft";
    HALO = 0xffffff, "halo";
    LOWINK_LINE = 0x7d7d7d, "lowink_line";
    LOWINK_HATCH = 0xb4b4b4, "lowink_hatch";
    DM_RED = 0xb0302a, "dm_red";
    DM_BLUE = 0x2d5d9a, "dm_blue";
    PARTY = 0x2f7d3a, "party";
}

/// Color by its name in the files of the maps.
pub fn named(name: &str) -> Option<Color> {
    ALL.iter().find(|c| c.0 == name).map(|c| c.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both tables exist until the last map is ported.
    #[test]
    fn colors_are_those_of_python() {
        let source = include_str!("../../../dnd-maps/src/maplib/palette.py");
        let table = source.split_once("_HEX = {").unwrap().1.split_once("\n}").unwrap().0;
        let rows = table.lines().filter_map(|l| l.trim().strip_prefix('"')?.strip_suffix("\",")?.split_once("\": \"#"));
        let python: Vec<_> = rows.map(|(name, h)| (name, hex(u32::from_str_radix(h, 16).unwrap()))).collect();
        assert_eq!(python, ALL);
        assert_eq!(named("ink"), Some(INK));
        assert!(source.contains(&format!("GRID_GRAY = {GRID_GRAY} ")) && source.contains(&format!("GRID_LINE_MM = {GRID_LINE_MM}\n")));
    }
}
