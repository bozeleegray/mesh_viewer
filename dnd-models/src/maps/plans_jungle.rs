//! Colors of the model plans of the Jungle Temple City (#1634), as in `dnd-maps/src/plans_jungle.py`. Keys and units: see `Style`.
use super::modelplan::{Shape::{And, Disc, Rect}, Style, NONE};
use super::planstyles::{BLUE, BONE, HIDE, OCHRE, PLUM, RED, TERRA, WOOD, WOODS};
use super::palette::{hex, Color};

const LIMESTONE: Color = hex(0xc2bba4);
const LIME_LT: Color = hex(0xd8d1ba);
const LIME_DK: Color = hex(0xa39d88);
const STUCCO: Color = hex(0xcf7f5a);
const FLOORJ: Color = hex(0xc9b48a);
const EARTH: Color = hex(0xa88f62);
const DAUB: Color = hex(0xc49a68);
const PALM: Color = hex(0xb8984e);
const JADE: Color = hex(0x5fa58c);
const WATER: Color = hex(0x5f9f96);
const DEEP: Color = hex(0x3f8f92);
const LEAF: [Color; 3] = [hex(0x4f8a3c), hex(0x6aa148), hex(0x3f7434)];

pub const SETS: &[(&str, Style)] = &[
    ("jungle", Style { ground: Some(hex(0xa3a56f)), wall: Some(LIMESTONE), floor: Some(Some(FLOORJ)), roof: Some(PALM), furn: &WOODS, body: Some(LIMESTONE), cut: Some(14.0), ..NONE }),
];

pub const STYLES: &[(&str, Style)] = &[
    ("jungle_step_pyramid", Style { ground: Some(LIME_LT), lifted: Some(&["sanctum"]), level: Some(52.8), cut: Some(2.0), floor: Some(None), body: Some(LIMESTONE), top: &[("upper", LIMESTONE), ("sanctum", hex(0xcdbfa2))], top_paint: &[(Rect(29.0, 32.0, 47.0, 38.0), STUCCO, 80.0), (Rect(29.0, 49.0, 47.0, 70.0), LIME_LT, 11.0)], ..NONE }),
    ("jungle_sun_altar", Style { ground: Some(LIME_LT), body: Some(LIMESTONE), top_paint: &[(Rect(16.0, 20.0, 35.0, 31.0), STUCCO, 17.0), (Disc(11.4, 14.0, 1.7), hex(0xf9b23c), 24.0), (Disc(11.4, 36.6, 1.7), hex(0xf9b23c), 24.0), (Disc(39.4, 14.0, 1.7), hex(0xf9b23c), 24.0), (Disc(39.4, 36.6, 1.7), hex(0xf9b23c), 24.0)], ..NONE }),
    ("jungle_observatory", Style { ground: Some(LIME_LT), roof: Some(LIME_LT), body: Some(LIMESTONE), room: Some(Disc(25.4, 23.0, 15.5)), top_paint: &[(Disc(25.4, 21.6, 3.2), JADE, 66.0)], ..NONE }),
    ("jungle_ball_court", Style { ground: Some(hex(0xd6c9a4)), body: Some(LIMESTONE), top_paint: &[(Disc(18.0, 25.4, 5.4), STUCCO, 2.2), (Disc(35.2, 25.4, 5.4), STUCCO, 2.2), (Disc(52.4, 25.4, 5.4), STUCCO, 2.2), (Rect(0.0, 1.0, 7.4, 50.0), LEAF[0], 3.0)], ..NONE }),
    ("jungle_palace", Style { ground: Some(LIME_LT), roof: Some(LIME_LT), furn: &[RED, WOOD, TERRA, OCHRE, JADE], body: Some(LIMESTONE), top_paint: &[(Rect(17.0, 18.0, 61.0, 26.0), STUCCO, 60.0)], ..NONE }),
    ("jungle_skull_rack", Style { ground: Some(LIME_LT), body: Some(LIMESTONE), top_paint: &[(Rect(3.6, 4.0, 48.0, 9.6), BONE, 20.0)], ..NONE }),
    ("jungle_thatch_house", Style { ground: Some(EARTH), wall: Some(DAUB), room: Some(Disc(25.4, 24.0, 16.0)), furn: &[HIDE, WOOD, TERRA, OCHRE], ..NONE }),
    ("jungle_long_house", Style { lifted: Some(&["roof"]), level: Some(19.4), cut: Some(11.0), wall: Some(DAUB), body: Some(WOOD), ground: Some(EARTH), floor: Some(Some(hex(0xb99463))), top: &[("house", WOOD), ("roof", PALM)], furn: &[HIDE, WOOD, TERRA, OCHRE], ..NONE }),
    ("jungle_tree_shelter", Style { ground: Some(EARTH), lifted: Some(&["roof"]), level: Some(29.0), cut: Some(9.0), body: Some(WOOD), wall: Some(WOODS[3]), floor: Some(None), top: &[("deck", WOOD)], ..NONE }),
    ("jungle_market", Style { ground: Some(LIME_LT), body: Some(LIMESTONE), floor: Some(None), wall: Some(WOOD), furn: &[OCHRE, TERRA, RED, JADE, WOOD, PLUM], cut: Some(11.0), paint: &[(Rect(27.0, 0.0, 48.0, 8.0), LEAF[0]), (Rect(24.0, 14.0, 46.0, 50.0), LEAF[1])], top_paint: &[(Rect(27.0, 0.0, 48.0, 8.0), LEAF[0], 2.4), (Rect(24.0, 14.0, 46.0, 50.0), LEAF[1], 2.4)], ..NONE }),
    ("jungle_cacao_house", Style { ground: Some(EARTH), level: Some(5.4), cut: Some(11.0), wall: Some(DAUB), furn: &[TERRA, WOOD, hex(0x7a4a2f)], body: Some(WOOD), paint: &[(Rect(37.0, 17.0, 50.0, 49.0), hex(0x7a4a2f)), (Rect(36.0, 0.0, 50.0, 8.0), LEAF[0]), (Rect(0.0, 41.0, 13.0, 50.0), LEAF[0])], top_paint: &[(Rect(37.0, 17.0, 50.0, 49.0), hex(0x7a4a2f), 4.0), (Rect(36.0, 0.0, 50.0, 8.0), LEAF[0], 2.4), (Rect(0.0, 41.0, 13.0, 50.0), LEAF[0], 2.4)], ..NONE }),
    ("jungle_feather_worker", Style { ground: Some(EARTH), wall: Some(DAUB), furn: &[RED, BLUE, JADE, OCHRE, PLUM, WOOD], body: Some(WOOD), top_paint: &[(Disc(9.0, 42.0, 6.4), JADE, 5.0), (Rect(33.0, 38.0, 50.8, 44.0), RED, 5.0)], ..NONE }),
    ("jungle_sacred_pool", Style { ground: Some(hex(0x7f9a55)), body: Some(LIMESTONE), water: &[(And(&Disc(41.5, 38.0, 22.0), &Rect(18.0, 21.0, 62.0, 62.0)), DEEP)], top_paint: &[(Disc(29.0, 30.0, 2.9), LEAF[1], 3.2), (Disc(40.4, 27.6, 2.9), LEAF[1], 3.2), (Disc(46.0, 32.0, 2.9), LEAF[1], 3.2), (Disc(50.0, 36.6, 2.9), LEAF[1], 3.2), (Disc(47.6, 47.4, 2.9), LEAF[1], 3.2), (Disc(25.6, 35.0, 2.9), LEAF[1], 3.2), (Rect(28.0, 3.0, 48.5, 23.0), LIME_LT, 20.0)], ..NONE }),
    ("jungle_rope_bridge", Style { ground: Some(WATER), body: Some(hex(0xa8834e)), top_paint: &[(Rect(0.0, 0.0, 7.0, 25.4), LIMESTONE, 3.0), (Rect(69.0, 0.0, 76.2, 25.4), LIMESTONE, 3.0)], ..NONE }),
    ("jungle_canoe_landing", Style { ground: Some(WATER), body: Some(hex(0xa68a5c)), top_paint: &[(Rect(0.0, 17.0, 33.0, 25.0), hex(0x8a5f3c), 3.4), (Rect(45.0, 15.0, 74.0, 22.6), hex(0x8a5f3c), 8.0), (Rect(0.0, 0.0, 38.4, 16.0), hex(0xb48a5a), 5.0)], ..NONE }),
    ("jungle_stone_gate", Style { cut_open: true, floor: Some(None), wall: Some(LIMESTONE), body: Some(LIMESTONE), ground: Some(LIME_LT), top_paint: &[(Rect(70.0, 0.0, 76.0, 5.0), LEAF[0], 38.0), (Rect(0.0, 20.0, 6.0, 25.4), LEAF[0], 38.0)], ..NONE }),
    ("jungle_watch_platform", Style { ground: Some(EARTH), level: Some(28.4), cut: Some(9.0), wall: Some(WOODS[3]), body: Some(WOOD), floor: Some(None), ..NONE }),
    ("jungle_shaman_hut", Style { ground: Some(EARTH), level: Some(5.4), cut: Some(11.0), wall: Some(DAUB), body: Some(LIMESTONE), furn: &[WOOD, TERRA, JADE, PLUM], top_paint: &[(Rect(0.0, 0.0, 9.0, 8.0), LEAF[0], 2.4), (Rect(39.0, 0.0, 50.8, 8.0), LEAF[0], 2.4), (Rect(0.0, 43.0, 13.0, 50.8), LEAF[0], 2.4), (Rect(40.0, 43.0, 50.8, 50.8), LEAF[0], 2.4)], fire: &[[33.4, 27.4, 0.9]], ..NONE }),
    ("jungle_lost_temple", Style { ground: Some(hex(0x8f9a62)), roof: Some(LIME_DK), body: Some(LIME_DK), wall: Some(LIME_DK), furn: &[LIMESTONE, LIME_DK, hex(0xb1aa92)], floor: Some(Some(hex(0xbdb596))), room: Some(Rect(14.0, 17.6, 62.0, 43.4)), paint: &[(Rect(3.0, 18.0, 13.0, 64.0), LEAF[0]), (Rect(28.0, 7.0, 56.0, 14.0), LEAF[0]), (Rect(64.0, 26.0, 72.0, 33.0), LEAF[1])], top_paint: &[(Rect(47.0, 0.0, 76.0, 22.0), LEAF[2], 30.0), (Rect(3.0, 18.0, 9.2, 64.0), LEAF[0], 11.0), (Rect(28.0, 5.0, 54.0, 12.0), LEAF[0], 11.0), (Rect(12.0, 28.0, 40.0, 42.0), LEAF[1], 62.5)], ..NONE }),
    ("jungle_stone_head", Style { ground: Some(hex(0x7f9a55)), body: Some(hex(0xaaa58f)), ..NONE }),
];
