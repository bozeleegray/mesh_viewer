//! Colors of the model plans of the Royal Capital (#33), as in `dnd-maps/src/plans_capital.py`. Keys and units: see `Style`.
use super::modelplan::{Shape::{Disc, Minus, Or, Rect}, Style, NONE};
use super::planstyles::{GREEN, OCHRE, POOL, RED, STONE, STONE_LT, WOOD, WOODS};
use super::palette::{hex, Color};

const ASHLAR: Color = hex(0xa59c8d);
const FLAG: Color = hex(0xcbc5b7);
const FLOORS: Color = hex(0xdcd3c0);
const SLATE: Color = hex(0x6d7a8a);
const SLATE_BLUE: Color = hex(0x4f6c94);
const SLATE_GREEN: Color = hex(0x6a8379);
const SLATE_PLUM: Color = hex(0x80748a);
const LEAD: Color = hex(0x98a3ab);
const COPPER: Color = hex(0x6fae9b);
const GOLD: Color = hex(0xd9ae45);
const IVORY: Color = hex(0xefe8d6);
const BOARDS: Color = hex(0xc39b68);
const HEDGE: [Color; 2] = [hex(0x5f8a3f), hex(0x6b9646)];
const GOODS: [Color; 7] = [WOOD, RED, OCHRE, GREEN, hex(0xb48a5a), hex(0xc98258), hex(0xd9c7a8)];

pub const SETS: &[(&str, Style)] = &[
    ("capital", Style { ground: Some(FLAG), wall: Some(ASHLAR), floor: Some(Some(FLOORS)), roof: Some(SLATE), furn: &WOODS, body: Some(ASHLAR), cut: Some(14.0), ..NONE }),
];

pub const STYLES: &[(&str, Style)] = &[
    ("capital_palace", Style { roof: Some(SLATE_BLUE), water: &[(Rect(46.4, 33.0, 55.6, 86.0), RED)], furn: &[STONE_LT], paint: &[(Rect(38.0, 19.0, 64.0, 33.0), IVORY), (Rect(45.5, 19.0, 56.5, 26.5), GOLD)], top_paint: &[(Rect(38.0, 38.0, 64.0, 64.0), LEAD, 128.0), (Disc(51.0, 51.0, 6.6), COPPER, 128.0)], top: &[("upper", ASHLAR), ("tower_roof_fl", SLATE_BLUE), ("tower_roof_fr", SLATE_BLUE), ("tower_roof_bl", SLATE_BLUE), ("tower_roof_br", SLATE_BLUE)], ..NONE }),
    ("capital_gatehouse", Style { floor: Some(None), roof: Some(ASHLAR), top: &[("portcullis", STONE), ("drawbridge", WOOD), ("spire_l", SLATE_BLUE), ("spire_r", SLATE_BLUE)], furn: &[OCHRE], body: Some(ASHLAR), ..NONE }),
    ("capital_curtain_wall", Style { body: Some(hex(0xb3aa9b)), wall: Some(ASHLAR), ..NONE }),
    ("capital_wall_tower", Style { roof: Some(SLATE_BLUE), ..NONE }),
    ("capital_cathedral", Style { lifted: Some(&["nave_roof", "spire_l", "spire_r"]), water: &[(Rect(48.2, 34.0, 53.6, 121.0), RED)], paint: &[(Rect(37.0, 7.0, 65.0, 33.4), IVORY), (Rect(43.5, 16.5, 58.0, 25.0), GOLD), (Disc(63.4, 38.2, 4.0), STONE_LT)], lamp: &[[47.3, 20.7, 0.9], [55.4, 20.7, 0.9]], top: &[("west_front", hex(0xb5ab9b)), ("spire_l", COPPER), ("spire_r", COPPER)], top_paint: &[(Rect(17.0, 26.0, 29.3, 122.0), LEAD, 20.0), (Rect(72.0, 26.0, 85.0, 122.0), LEAD, 20.0), (Rect(48.5, 26.0, 53.0, 141.0), LEAD, 116.0)], ..NONE }),
    ("capital_townhouse", Style { floor: Some(Some(BOARDS)), top: &[("first", IVORY), ("second", IVORY)], roof: Some(SLATE_PLUM), fire: &[[8.0, 7.0, 0.1]], ..NONE }),
    ("capital_row_houses", Style { floor: Some(Some(BOARDS)), top: &[("upper_a", IVORY), ("upper_b", hex(0xd7b9a0)), ("upper_c", hex(0xc9d3cf)), ("roof_a", SLATE), ("roof_b", SLATE_PLUM), ("roof_c", SLATE_GREEN)], ..NONE }),
    ("capital_guildhall", Style { floor: Some(Some(BOARDS)), roof: Some(SLATE_GREEN), paint: &[(Rect(34.0, 4.0, 43.0, 10.0), STONE_LT)], top: &[("upper", ASHLAR)], fire: &[[38.4, 7.2, 1.4]], top_paint: &[(Rect(30.0, 17.0, 47.0, 33.0), COPPER, 118.0)], ..NONE }),
    ("capital_bank", Style { roof: Some(LEAD), paint: &[(Rect(3.0, 4.0, 26.0, 15.0), GOLD)], furn: &[WOOD, hex(0x8c6640), hex(0xb48a5a)], ..NONE }),
    ("capital_library", Style { floor: Some(Some(BOARDS)), top: &[("dome", COPPER)], paint: &[(Disc(38.0, 25.4, 6.9), WOODS[3]), (Disc(38.0, 25.4, 3.2), GOLD)], water: &[(Rect(19.0, 12.0, 57.0, 39.0), hex(0x8f4038))], ..NONE }),
    ("capital_courthouse", Style { top: &[("spire", SLATE_BLUE)], furn: &[WOODS[3], WOODS[1], WOOD], paint: &[(Rect(18.0, 38.6, 58.0, 50.8), STONE_LT)], water: &[(Rect(34.0, 27.0, 42.0, 38.0), RED)], ..NONE }),
    ("capital_barracks", Style { floor: Some(Some(BOARDS)), room: Some(Rect(5.0, 12.0, 47.8, 41.0)), top_paint: &[(Rect(53.0, 5.0, 73.0, 47.0), WOOD, 2.5)], paint: &[(Rect(8.0, 11.0, 15.0, 23.0), RED), (Rect(22.0, 11.0, 45.0, 16.0), RED)], ..NONE }),
    ("capital_manor", Style { floor: Some(Some(BOARDS)), room: Some(Rect(11.0, 5.0, 66.0, 28.0)), roof: Some(SLATE_PLUM), top: &[("upper", IVORY)], furn: &[WOODS[3], WOOD], paint: &[(Rect(5.0, 34.0, 72.0, 71.0), HEDGE[0]), (Rect(18.0, 50.0, 58.0, 55.0), STONE_LT), (Disc(38.2, 52.0, 8.0), STONE_LT), (Rect(0.0, 29.0, 3.9, 76.2), ASHLAR), (Rect(72.4, 29.0, 76.2, 76.2), ASHLAR), (Rect(0.0, 71.6, 76.2, 76.2), ASHLAR)], liquid: &[(Minus(&Disc(38.2, 52.0, 5.2), &Disc(38.2, 52.0, 2.0)), POOL)], top_paint: &[(Minus(&Rect(5.0, 34.0, 72.0, 71.0), &Or(&Disc(38.2, 52.0, 8.0), &Rect(18.0, 50.0, 58.0, 55.0))), HEDGE[0], 2.6), (Rect(9.0, 11.0, 21.0, 20.0), STONE_LT, 60.0), (Rect(56.0, 11.0, 69.0, 20.0), STONE_LT, 60.0)], ..NONE }),
    ("capital_playhouse", Style { floor: Some(Some(hex(0xd9c295))), wall: Some(IVORY), roof: Some(hex(0xb7955a)), body: Some(WOOD), furn: &[WOODS[1], WOODS[4], WOODS[3]], room: Some(Disc(38.1, 38.1, 33.5)), ..NONE }),
    ("capital_mage_tower", Style { room: Some(Disc(25.2, 25.0, 11.0)), roof: Some(hex(0x5d5a93)), top: &[("observatory", ASHLAR), ("floor", BOARDS)], top_paint: &[(Disc(25.4, 25.2, 1.6), GOLD, 118.0)], ..NONE }),
    ("capital_market_hall", Style { room: Some(Rect(3.0, 5.0, 73.0, 46.0)), floor: Some(Some(hex(0xd6cbb4))), furn: &GOODS, top: &[("hall", ASHLAR)], roof: Some(SLATE), paint: &[(Rect(17.0, 21.0, 24.0, 28.0), STONE_LT), (Rect(35.0, 21.0, 42.0, 28.0), STONE_LT), (Rect(52.0, 21.0, 59.0, 28.0), STONE_LT), (Rect(2.0, 4.8, 8.0, 9.2), STONE_LT), (Rect(2.0, 42.0, 8.0, 46.4), STONE_LT), (Rect(17.5, 4.8, 23.5, 9.2), STONE_LT), (Rect(17.5, 42.0, 23.5, 46.4), STONE_LT), (Rect(35.0, 4.8, 41.0, 9.2), STONE_LT), (Rect(35.0, 42.0, 41.0, 46.4), STONE_LT), (Rect(52.5, 4.8, 58.5, 9.2), STONE_LT), (Rect(52.5, 42.0, 58.5, 46.4), STONE_LT), (Rect(69.0, 4.8, 75.0, 9.2), STONE_LT), (Rect(69.0, 42.0, 75.0, 46.4), STONE_LT)], ..NONE }),
    ("capital_fountain", Style { body: Some(STONE_LT), liquid: &[(Minus(&Disc(25.3, 25.0, 13.6), &Disc(25.3, 25.0, 8.4)), POOL)], top_paint: &[(Disc(25.3, 25.0, 7.0), hex(0x86c0cc), 14.0), (Disc(25.3, 25.0, 3.1), GOLD, 28.0), (Disc(4.6, 4.3, 3.4), GREEN, 2.5), (Disc(46.4, 46.4, 3.4), GREEN, 2.5)], ..NONE }),
    ("capital_city_arch", Style { cut_open: true, floor: Some(None), wall: Some(hex(0xc4b9a4)), body: Some(hex(0xcfc4ae)), top_paint: &[(Rect(0.0, 0.0, 5.0, 5.0), GOLD, 62.0), (Rect(71.0, 0.0, 76.0, 5.0), GOLD, 62.0), (Rect(0.0, 20.0, 5.0, 25.4), GOLD, 62.0), (Rect(71.0, 20.0, 76.0, 25.4), GOLD, 62.0)], ..NONE }),
    ("capital_royal_stables", Style { floor: Some(Some(hex(0xd3b678))), room: Some(Rect(4.5, 5.0, 72.0, 38.0)), roof: Some(SLATE_GREEN), furn: &[WOOD, hex(0x8f5f3a), hex(0xb48a5a)], liquid: &[(Rect(7.6, 44.6, 16.6, 47.2), POOL)], paint: &[(Rect(47.0, 9.0, 62.0, 36.0), hex(0x7c2f35))], top_paint: &[(Rect(5.0, 42.6, 32.0, 49.0), WOOD, 2.6)], ..NONE }),
    ("capital_jail", Style { roof: Some(SLATE), furn: &[hex(0x7d6a55), hex(0x96805f)], ..NONE }),
    ("capital_grand_inn", Style { floor: Some(Some(BOARDS)), roof: Some(SLATE_PLUM), top: &[("upper", IVORY)], paint: &[(Rect(27.0, 37.0, 51.0, 49.5), STONE_LT)], fire: &[[12.8, 16.8, 1.2]], top_paint: &[(Rect(26.0, 38.0, 52.0, 49.0), LEAD, 20.0)], ..NONE }),
];
