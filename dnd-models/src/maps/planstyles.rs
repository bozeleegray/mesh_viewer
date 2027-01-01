//! Colors of the model plans of the six village maps, as in `dnd-maps/src/planstyles.py`. Keys and units: see `Style`.
use super::modelplan::{Shape::{And, Disc, Minus, Rect}, Style, NONE};
use super::palette::{hex, Color};

pub const SNOW: Color = hex(0xeef2f4);
pub const SNOWBLK: Color = hex(0xcfdfe9);
pub const ICE: Color = hex(0xa9cfe0);
pub const ICEFLOOR: Color = hex(0xcfe2ea);
pub const HIDE: Color = hex(0xb98f60);
pub const FUR: Color = hex(0x8a6a4c);
pub const BONE: Color = hex(0xe9dfc6);
pub const TURF: Color = hex(0x98a077);
pub const TURFSNOW: Color = hex(0xcdd3bb);
pub const STONE: Color = hex(0x8f8b86);
pub const STONE_LT: Color = hex(0xb4aea4);
pub const SLATE: Color = hex(0x5c6470);
pub const ROCK: Color = hex(0x8a8277);
pub const LIME: Color = hex(0xefe7d4);
pub const TAR: Color = hex(0x54483f);
pub const PLASTER: Color = hex(0xd5c9ae);
pub const ADOBE: Color = hex(0xc79a63);
pub const TURQ: Color = hex(0x58a8a3);
pub const TERRA: Color = hex(0xb9694a);
pub const SANDST: Color = hex(0xd2b583);
pub const GREEN: Color = hex(0x6f9a45);
pub const GREEN_DK: Color = hex(0x4f7d3a);
pub const RED: Color = hex(0xa8463a);
pub const BLUE: Color = hex(0x47719a);
pub const OCHRE: Color = hex(0xcf9a34);
pub const PLUM: Color = hex(0x7d5689);
pub const POOL: Color = hex(0x5fa6bb);
pub const SEA: Color = hex(0x7fb6c6);
pub const BRINE: Color = hex(0xcfe3e2);
pub const MURK: Color = hex(0x8ba08a);
pub const MUD: Color = hex(0x83704f);
pub const THATCH: Color = hex(0xbba164);
pub const REED: Color = hex(0x8f9a4c);
pub const MOSS: Color = hex(0x93a55c);
pub const BARK: Color = hex(0x755a40);
pub const LEAF: Color = hex(0x6b9441);
pub const LEAF_LT: Color = hex(0x8bb055);
pub const CAP: Color = hex(0xb8543e);
pub const WOODS: [Color; 5] = [hex(0xa67c4e), hex(0x97703f), hex(0xb48a5a), hex(0x8c6640), hex(0xb99463)];
pub const CLOTHS: [Color; 4] = [RED, BLUE, OCHRE, PLUM];
pub const SNOWS: [Color; 2] = [SNOWBLK, hex(0xc5d7e2)];
pub const GREYS: [Color; 3] = [STONE, STONE_LT, hex(0xa19b92)];
pub const POTS: [Color; 4] = [TERRA, hex(0xa8603f), hex(0xc98258), hex(0xb48a5a)];
pub const WOOD: Color = WOODS[0];

pub const SETS: &[(&str, Style)] = &[
    ("arctic", Style { ground: Some(hex(0xe6ebee)), wall: Some(hex(0x7d5b3d)), floor: Some(Some(hex(0xb39a78))), roof: Some(SNOW), furn: &WOODS, cut: Some(14.0), ..NONE }),
    ("coast", Style { ground: Some(hex(0xcfc3a4)), wall: Some(hex(0x75695c)), floor: Some(Some(hex(0xb0936c))), roof: Some(SLATE), furn: &WOODS, cut: Some(14.0), ..NONE }),
    ("desert", Style { ground: Some(hex(0xdfc48f)), wall: Some(ADOBE), floor: Some(Some(hex(0xe3cda2))), roof: Some(hex(0xdcb67f)), furn: &WOODS, cut: Some(14.0), ..NONE }),
    ("mtn", Style { ground: Some(hex(0xb3aa98)), wall: Some(hex(0x8b8680)), floor: Some(Some(hex(0xb9ae9c))), roof: Some(SLATE), furn: &WOODS, cut: Some(14.0), ..NONE }),
    ("swamp", Style { ground: Some(MURK), wall: Some(hex(0x75553a)), floor: Some(Some(hex(0xb0925f))), roof: Some(THATCH), body: Some(hex(0x9a7a50)), furn: &WOODS, cut: Some(14.0), scatter: Some(hex(0x7f9c50)), ..NONE }),
    ("forest", Style { ground: Some(MOSS), wall: Some(BARK), floor: Some(Some(hex(0xb0936c))), roof: Some(LEAF), body: Some(BARK), furn: &WOODS, cut: Some(14.0), scatter: Some(hex(0xb3a06a)), ..NONE }),
];

pub const STYLES: &[(&str, Style)] = &[
    ("arctic_boathouse", Style { paint: &[(Rect(10.0, 8.0, 67.0, 23.0), HIDE)], room: Some(Rect(3.0, 3.0, 73.0, 25.0)), ..NONE }),
    ("arctic_bone_hut", Style { furn: &[BONE], room: Some(Rect(12.0, 5.0, 38.5, 39.0)), top: &[("cover", HIDE)], body: Some(BONE), fire: &[[25.4, 27.5, 2.0]], paint: &[(And(&Rect(12.7, 5.0, 38.0, 22.4), &Disc(25.4, 20.0, 15.0)), HIDE), (Disc(21.4, 14.4, 3.6), FUR), (Disc(30.3, 15.2, 3.6), FUR), (Disc(17.2, 32.2, 2.6), WOOD), (Disc(32.8, 31.3, 4.6), WOOD)], ..NONE }),
    ("arctic_cairn_shrine", Style { body: Some(STONE), ..NONE }),
    ("arctic_fish_racks", Style { body: Some(WOOD), ..NONE }),
    ("arctic_great_dome", Style { furn: &[SNOWBLK], body: Some(SNOWBLK), room: Some(Disc(41.1, 28.0, 21.0)), floor: Some(Some(hex(0xc9b99e))), paint: &[(And(&Disc(41.1, 28.0, 20.6), &Rect(0.0, 0.0, 80.0, 27.4)), HIDE), (And(&Disc(41.1, 28.0, 20.6), &Rect(22.0, 33.0, 34.2, 48.0)), WOOD), (And(&Disc(41.1, 28.0, 20.6), &Rect(48.0, 33.0, 62.4, 48.0)), WOOD), (Disc(31.6, 19.0, 4.3), FUR), (Disc(41.7, 17.6, 4.3), FUR), (Disc(52.3, 20.3, 3.8), FUR), (Disc(68.0, 52.0, 9.0), FUR)], lamp: &[[40.9, 8.5, 1.0], [21.4, 28.0, 1.0], [61.0, 28.0, 1.0], [26.0, 40.7, 1.0], [56.4, 40.7, 1.0]], top_paint: &[(Disc(68.0, 52.0, 9.0), FUR, 2.0)], ..NONE }),
    ("arctic_hide_tent", Style { room: Some(Disc(12.7, 12.7, 8.0)), top: &[("cover", HIDE)], body: Some(STONE), fire: &[[12.7, 12.9, 1.5]], ..NONE }),
    ("arctic_ice_gate", Style { wall: Some(ICE), body: Some(ICE), cut_open: true, floor: Some(None), ..NONE }),
    ("arctic_ice_wall", Style { wall: Some(ICE), body: Some(ICE), ..NONE }),
    ("arctic_ice_shelter", Style { ground: Some(ICEFLOOR), body: Some(SNOWBLK), liquid: &[(Disc(12.0, 17.3, 2.6), POOL)], ..NONE }),
    ("arctic_jetty", Style { ground: Some(ICEFLOOR), body: Some(WOOD), ..NONE }),
    ("arctic_jetty_segment", Style { ground: Some(ICEFLOOR), body: Some(WOOD), ..NONE }),
    ("arctic_kennel", Style { body: Some(WOOD), paint: &[(Disc(9.0, 36.0, 7.5), FUR)], ..NONE }),
    ("arctic_log_cabin", Style { body: Some(SNOW), furn: &[SNOW], room: Some(Rect(10.0, 13.0, 41.0, 39.0)), fire: &[[35.6, 25.4, 1.8]], paint: &[(Rect(10.5, 13.4, 41.0, 38.2), WOOD), (Rect(12.5, 15.5, 23.0, 21.0), RED)], top_paint: &[(Rect(40.5, 20.0, 50.0, 30.0), STONE, 10.0)], ..NONE }),
    ("arctic_meat_cache", Style { level: Some(18.6), cut: Some(5.5), body: Some(WOOD), room: Some(Rect(5.0, 6.0, 21.0, 20.0)), ..NONE }),
    ("arctic_sauna", Style { fire: &[[40.3, 7.8, 1.7]], ..NONE }),
    ("arctic_shaman_lodge", Style { body: Some(SNOW), furn: &[SNOW], fire: &[[25.2, 24.4, 1.8]], top: &[("dome", TURFSNOW)], room: Some(Disc(25.4, 24.5, 15.5)), paint: &[(Disc(25.4, 24.5, 15.3), HIDE), (Rect(16.0, 14.0, 34.0, 19.0), FUR)], ..NONE }),
    ("arctic_smokehouse", Style { body: Some(WOOD), fire: &[[20.3, 11.4, 1.5]], ..NONE }),
    ("arctic_snow_dome", Style { furn: &[SNOWBLK], body: Some(SNOWBLK), room: Some(Disc(25.4, 21.4, 16.6)), floor: Some(Some(hex(0xc9b99e))), lamp: &[[19.3, 26.5, 1.1]], paint: &[(And(&Disc(25.4, 21.4, 16.3), &Rect(0.0, 0.0, 60.0, 23.3)), HIDE), (Disc(19.5, 17.0, 3.5), FUR), (Disc(30.5, 17.2, 3.2), FUR), (Disc(8.0, 43.5, 6.5), WOOD)], top_paint: &[(Disc(8.0, 43.5, 6.5), WOOD, 2.0)], ..NONE }),
    ("arctic_storehouse", Style { wall: Some(TURF), body: Some(TURFSNOW), roof: Some(SNOW), room: Some(Rect(11.5, 13.0, 39.0, 37.0)), ..NONE }),
    ("arctic_trading_post", Style { water: &[(Rect(14.0, 31.8, 62.3, 50.0), WOODS[2])], ..NONE }),
    ("arctic_turf_longhouse", Style { wall: Some(TURF), body: Some(WOOD), roof: Some(TURFSNOW), fire: &[[36.6, 25.4, 2.0]], paint: &[(Rect(10.0, 9.0, 65.0, 42.0), HIDE)], ..NONE }),
    ("arctic_watchtower", Style { wall: Some(STONE), body: Some(SNOW), furn: &[SNOW], top: &[("stage", STONE), ("platform", WOOD)], room: Some(Rect(12.0, 12.0, 38.5, 39.5)), paint: &[(Rect(13.4, 13.4, 37.6, 38.0), WOOD)], ..NONE }),
    ("coast_boathouse", Style { wall: Some(TAR), body: Some(TAR), room: Some(Rect(4.2, 11.0, 70.3, 41.3)), water: &[(Rect(28.0, 19.6, 48.3, 50.8), SEA)], ..NONE }),
    ("coast_breakwater", Style { ground: Some(SEA), body: Some(STONE), lamp: &[[64.6, 12.5, 1.6]], ..NONE }),
    ("coast_chandlery", Style { wall: Some(TAR), body: Some(WOOD), ..NONE }),
    ("coast_cottage", Style { wall: Some(PLASTER), body: Some(WOOD), floor: Some(Some(STONE_LT)), fire: &[[9.7, 16.3, 1.6]], ..NONE }),
    ("coast_customs_house", Style { wall: Some(STONE), body: Some(WOOD), floor: Some(Some(STONE_LT)), ..NONE }),
    ("coast_dock", Style { ground: Some(SEA), body: Some(WOOD), ..NONE }),
    ("coast_fish_market", Style { body: Some(WOOD), room: Some(Rect(3.0, 3.0, 73.2, 47.5)), floor: Some(Some(STONE_LT)), wall: Some(STONE), ..NONE }),
    ("coast_harbormaster", Style { wall: Some(PLASTER), body: Some(WOOD), ground: Some(hex(0xb9b1a2)), ..NONE }),
    ("coast_lighthouse", Style { wall: Some(LIME), body: Some(STONE), top: &[("upper", LIME), ("gallery", STONE), ("lantern", RED)], ..NONE }),
    ("coast_net_loft", Style { wall: Some(TAR), body: Some(WOOD), room: Some(Rect(4.0, 5.0, 27.0, 20.5)), ..NONE }),
    ("coast_quay", Style { ground: Some(SEA), body: Some(STONE_LT), ..NONE }),
    ("coast_ropewalk", Style { wall: Some(TAR), body: Some(WOOD), room: Some(Rect(6.5, 5.5, 95.5, 22.0)), ..NONE }),
    ("coast_salt_works", Style { wall: Some(STONE), body: Some(STONE_LT), liquid: &[(Rect(1.8, 30.2, 15.200000000000001, 37.6), LIME), (Rect(18.1, 30.2, 31.5, 37.6), BRINE), (Rect(34.4, 30.2, 47.8, 37.6), BRINE), (Rect(1.8, 40.9, 15.200000000000001, 48.3), BRINE), (Rect(34.4, 40.9, 47.8, 48.3), LIME), (Disc(41.5, 9.7, 3.9), SEA)], ..NONE }),
    ("coast_sea_shrine", Style { wall: Some(STONE_LT), body: Some(STONE), roof: Some(hex(0x6d7a80)), ..NONE }),
    ("coast_shipwright", Style { body: Some(WOOD), water: &[(Rect(80.7, 0.0, 101.6, 50.8), SEA)], ..NONE }),
    ("coast_smokehouse", Style { wall: Some(TAR), body: Some(WOOD), room: Some(Rect(16.5, 5.0, 46.5, 22.0)), fire: &[[36.8, 12.7, 1.8]], ..NONE }),
    ("coast_smugglers_cave", Style { wall: Some(ROCK), body: Some(ROCK), roof: Some(hex(0x9a9285)), floor: Some(Some(hex(0xcdb98f))), ..NONE }),
    ("coast_stilt_house", Style { ground: Some(SEA), level: Some(21.5), cut: Some(12.0), wall: Some(TAR), body: Some(WOOD), top: &[("house", WOOD)], ..NONE }),
    ("coast_tavern", Style { wall: Some(PLASTER), body: Some(WOOD), top: &[("upper", PLASTER)], fire: &[[9.3, 25.2, 1.7]], ..NONE }),
    ("coast_warehouse", Style { wall: Some(STONE), body: Some(WOOD), top: &[("upper", TAR)], ..NONE }),
    ("desert_adobe_house", Style { body: Some(ADOBE), fire: &[[23.5, 21.0, 1.5]], ..NONE }),
    ("desert_bathhouse", Style { furn: &[SANDST, LIME], floor: Some(Some(hex(0xd7e2da))), liquid: &[(Rect(27.2, 6.9, 44.9, 16.2), POOL), (Disc(16.1, 19.3, 1.9), POOL), (Disc(16.1, 37.3, 1.5), POOL)], top_paint: &[(Disc(25.2, 18.2, 13.0), TURQ, 44.0), (Disc(25.2, 38.3, 6.4), TURQ, 44.0)], ..NONE }),
    ("desert_bazaar_arcade", Style { furn: &POTS, roof: Some(hex(0xcda26b)), room: Some(Rect(3.0, 3.0, 73.0, 47.5)), paint: &[(Rect(32.0, 20.0, 47.0, 31.0), WOOD)], top_paint: &[(Disc(38.0, 6.3, 4.2), TURQ, 46.0), (Disc(38.0, 44.3, 4.2), TURQ, 46.0)], ..NONE }),
    ("desert_bazaar_stalls", Style { furn: &POTS, top_paint: &[(Rect(0.0, 16.6, 25.4, 25.4), RED, 20.0), (Rect(25.4, 16.6, 50.8, 25.4), BLUE, 20.0), (Rect(50.8, 16.6, 76.2, 25.4), OCHRE, 20.0)], paint: &[(Rect(0.0, 17.5, 19.0, 25.0), RED), (Rect(50.0, 0.0, 76.2, 8.0), OCHRE)], ..NONE }),
    ("desert_camel_corral", Style { body: Some(WOOD), floor: Some(Some(hex(0xd8bd7a))), liquid: &[(Rect(63.7, 5.9, 71.4, 9.4), POOL)], top_paint: &[(Rect(5.0, 21.0, 34.0, 33.0), OCHRE, 20.0)], ..NONE }),
    ("desert_caravanserai", Style { furn: &[RED, hex(0xb48a5a), BLUE, TERRA, OCHRE, WOOD], body: Some(SANDST), liquid: &[(Disc(51.0, 50.8, 3.4), POOL), (Rect(62.8, 49.2, 64.7, 58.6), POOL)], paint: &[(Disc(51.0, 50.8, 7.0), STONE_LT), (Rect(61.0, 47.0, 67.0, 61.0), STONE_LT)], top_paint: &[(Disc(50.8, 15.2, 8.0), TURQ, 44.0), (Disc(20.8, 15.3, 4.0), TURQ, 44.0), (Disc(80.7, 15.3, 4.0), TURQ, 44.0), (Disc(50.8, 86.2, 7.0), TURQ, 44.0)], ..NONE }),
    ("desert_cistern", Style { furn: &[SANDST], body: Some(SANDST), paint: &[(And(&Disc(25.2, 22.2, 14.6), &Rect(5.0, 5.0, 32.8, 29.6)), POOL)], liquid: &[(Rect(3.3, 43.6, 11.1, 46.0), POOL)], top_paint: &[(Disc(25.2, 22.2, 14.0), TURQ, 46.0), (Disc(44.0, 6.0, 6.0), GREEN, 18.0)], ..NONE }),
    ("desert_city_gate", Style { body: Some(ADOBE), cut_open: true, floor: Some(None), ..NONE }),
    ("desert_courtyard_house", Style { furn: &[TERRA, WOOD, hex(0xb48a5a), RED], fire: &[[15.5, 49.1, 1.5]], liquid: &[(Disc(41.3, 42.4, 1.9), POOL)], paint: &[(Disc(51.5, 69.5, 6.0), GREEN)], body: Some(SANDST), top_paint: &[(And(&Rect(29.5, 28.0, 54.0, 61.0), &Disc(42.0, 42.0, 13.0)), GREEN, 22.0), (Disc(51.5, 69.5, 6.0), GREEN, 2.5)], ..NONE }),
    ("desert_dovecote", Style { body: Some(LIME), roof: Some(LIME), ..NONE }),
    ("desert_dye_pits", Style { furn: &[SANDST, TERRA], body: Some(SANDST), liquid: &[(Disc(6.4, 21.2, 3.2), RED), (Disc(16.3, 21.2, 3.2), OCHRE), (Disc(26.3, 21.2, 3.2), BLUE), (Disc(36.2, 21.2, 3.2), PLUM), (Disc(6.4, 31.1, 3.2), OCHRE), (Disc(16.3, 31.1, 3.2), RED), (Disc(26.3, 31.1, 3.2), LIME), (Disc(36.2, 31.1, 3.2), BLUE), (Disc(6.4, 41.1, 3.2), BLUE), (Disc(16.3, 41.1, 3.2), PLUM), (Disc(26.3, 41.1, 3.2), OCHRE), (Disc(36.2, 41.1, 3.2), RED)], paint: &[(Rect(46.0, 28.5, 76.0, 33.5), RED), (Rect(46.0, 36.0, 76.0, 41.0), BLUE), (Rect(46.0, 43.5, 76.0, 49.0), OCHRE)], top_paint: &[(Rect(46.0, 28.5, 76.0, 33.5), RED, 3.0), (Rect(46.0, 36.0, 76.0, 41.0), BLUE, 3.0), (Rect(46.0, 43.5, 76.0, 49.0), OCHRE, 3.0)], ..NONE }),
    ("desert_kasbah_tower", Style { top: &[("upper", ADOBE)], ..NONE }),
    ("desert_nomad_tent", Style { top: &[("cover", hex(0x8a5f4a))], body: Some(WOOD), room: Some(Rect(7.0, 10.0, 44.0, 37.0)), floor: Some(Some(SANDST)), fire: &[[25.2, 43.9, 1.8]], paint: &[(Rect(10.4, 14.4, 26.6, 29.7), RED), (Rect(26.6, 12.0, 42.0, 21.0), PLUM), (Rect(21.8, 21.2, 40.5, 34.8), BLUE)], ..NONE }),
    ("desert_oasis_well", Style { cut_open: true, floor: Some(None), wall: Some(STONE_LT), furn: &[STONE_LT], body: Some(SANDST), roof: Some(OCHRE), liquid: &[(Rect(44.8, 17.9, 47.1, 32.7), POOL), (Rect(18.0, 43.6, 32.8, 45.4), POOL)], top_paint: &[(Rect(9.0, 8.0, 41.0, 39.0), hex(0xc9a24f), 24.0), (Disc(8.7, 9.7, 9.0), GREEN, 20.0), (Disc(42.6, 8.7, 9.5), GREEN, 20.0), (Disc(8.0, 40.5, 8.5), GREEN, 20.0)], ..NONE }),
    ("desert_palace", Style { furn: &[SANDST], body: Some(SANDST), floor: Some(Some(hex(0xd9b98c))), paint: &[(Rect(8.0, 36.0, 93.0, 72.0), GREEN), (Rect(12.0, 50.5, 90.0, 57.5), LIME), (Rect(41.0, 44.5, 60.0, 72.0), LIME), (Rect(46.0, 38.0, 55.0, 46.0), LIME), (Rect(33.0, 14.0, 69.0, 31.0), RED)], liquid: &[(Rect(13.7, 52.4, 40.6, 55.5), POOL), (Rect(60.7, 52.4, 88.0, 55.5), POOL), (Rect(48.4, 63.3, 53.1, 70.3), POOL), (Disc(50.6, 53.8, 3.2), POOL)], top_paint: &[(Disc(27.3, 42.6, 10.8), GREEN, 20.0), (Disc(27.3, 61.7, 10.8), GREEN, 20.0), (Disc(74.0, 42.6, 10.8), GREEN, 20.0), (Disc(74.6, 62.7, 10.8), GREEN, 20.0), (Disc(50.6, 18.9, 10.9), TURQ, 42.0), (Disc(19.5, 32.0, 6.0), TURQ, 58.0), (Disc(81.8, 32.0, 6.0), TURQ, 58.0)], ..NONE }),
    ("desert_pottery", Style { furn: &POTS, body: Some(TERRA), ..NONE }),
    ("desert_ruined_temple", Style { body: Some(SANDST), ..NONE }),
    ("desert_temple", Style { furn: &[SANDST], floor: Some(Some(hex(0xe6dcc0))), body: Some(SANDST), liquid: &[(Disc(46.0, 57.8, 4.1), POOL)], paint: &[(Rect(14.0, 26.0, 34.0, 33.5), RED), (Rect(14.0, 33.5, 34.0, 41.0), BLUE), (Rect(42.0, 26.0, 62.0, 33.5), BLUE), (Rect(42.0, 33.5, 62.0, 41.0), RED)], top_paint: &[(Disc(38.0, 24.8, 16.4), TURQ, 46.0), (Disc(15.9, 13.8, 4.8), TURQ, 46.0), (Disc(59.7, 13.8, 4.8), TURQ, 46.0), (Disc(7.8, 67.6, 6.5), TURQ, 62.0)], ..NONE }),
    ("desert_watchtower", Style { body: Some(ADOBE), ..NONE }),
    ("desert_windcatcher", Style { furn: &[WOOD, TERRA], paint: &[(Rect(20.5, 20.8, 36.7, 33.0), RED), (Disc(7.8, 45.3, 6.0), GREEN)], body: Some(ADOBE), top_paint: &[(Disc(7.8, 45.3, 6.0), GREEN, 2.5)], ..NONE }),
    ("mtn_bathhouse", Style { liquid: &[(Rect(9.6, 18.6, 40.4, 41.6), POOL), (Rect(15.0, 8.0, 36.6, 17.0), POOL)], ..NONE }),
    ("mtn_beacon", Style { body: Some(STONE_LT), top: &[("flame", hex(0xe4622a)), ("watch", WOOD)], fire: &[[6.8, 6.2, 2.4]], ..NONE }),
    ("mtn_cistern", Style { furn: &[STONE_LT, STONE], body: Some(STONE), liquid: &[(Disc(27.0, 20.3, 13.0), POOL), (Disc(22.4, 40.4, 2.4), POOL)], ..NONE }),
    ("mtn_cliff_dwelling", Style { wall: Some(ROCK), roof: Some(hex(0xa29b90)), fire: &[[35.0, 9.5, 1.4]], ..NONE }),
    ("mtn_cliff_stair", Style { body: Some(hex(0xa29b90)), ground: Some(hex(0xb3aa98)), ..NONE }),
    ("mtn_forge_hall", Style { fire: &[[14.2, 25.4, 2.2], [60.4, 25.4, 2.2]], ..NONE }),
    ("mtn_gatehouse", Style { body: Some(STONE_LT), top: &[("portcullis", SLATE)], room: Some(Rect(27.0, 0.0, 50.0, 50.8)), floor: Some(Some(hex(0xa89f90))), ..NONE }),
    ("mtn_gemcutter", Style { liquid: &[(Disc(35.0, 11.5, 1.8), POOL)], ..NONE }),
    ("mtn_goat_byre", Style { floor: Some(Some(hex(0xc9b27c))), body: Some(STONE_LT), low_paint: &[(Rect(0.0, 0.0, 50.8, 13.0), hex(0xa29b90))], ..NONE }),
    ("mtn_guard_tower", Style { top: &[("level2", STONE_LT), ("roof", SLATE)], ..NONE }),
    ("mtn_lift_station", Style { body: Some(WOOD), wall: Some(STONE), top: &[("basket", HIDE)], paint: &[(Rect(0.0, 46.5, 51.0, 51.0), STONE), (Rect(0.0, 0.0, 34.0, 4.5), STONE), (Rect(0.0, 0.0, 4.5, 28.0), STONE), (Rect(0.0, 23.5, 34.0, 28.5), STONE)], top_paint: &[(Rect(0.0, 46.5, 51.0, 51.0), STONE, 2.0)], ..NONE }),
    ("mtn_longhouse", Style { fire: &[[8.4, 25.4, 1.7]], paint: &[(Rect(56.0, 6.0, 70.0, 16.0), RED)], ..NONE }),
    ("mtn_masons_yard", Style { furn: &[STONE_LT, STONE], body: Some(WOOD), paint: &[(Rect(20.0, 14.0, 50.0, 40.0), WOOD), (Rect(0.0, 0.0, 19.0, 15.0), WOOD)], top_paint: &[(Rect(0.0, 34.0, 16.0, 50.8), STONE_LT, 2.0), (Rect(27.0, 41.0, 50.8, 50.8), STONE_LT, 2.0), (Rect(22.0, 0.0, 51.0, 13.0), STONE, 2.0)], ..NONE }),
    ("mtn_mead_hall", Style { fire: &[[8.6, 25.4, 1.7]], ..NONE }),
    ("mtn_mine_entrance", Style { body: Some(hex(0xa29b90)), top: &[("cart", hex(0x7b6a58))], top_paint: &[(Rect(3.0, 29.0, 26.0, 47.0), WOODS[2], 5.0)], ..NONE }),
    ("mtn_shrine", Style { fire: &[[8.9, 42.6, 1.8], [41.8, 42.6, 1.8]], ..NONE }),
    ("mtn_smelter", Style { body: Some(STONE), top_paint: &[(Disc(5.0, 45.0, 7.0), hex(0x5f5a58), 2.0), (Rect(34.0, 0.0, 51.0, 9.0), hex(0x5f5a58), 2.0)], paint: &[(Rect(34.0, 0.0, 51.0, 9.0), hex(0x5f5a58)), (Disc(6.0, 45.0, 8.0), hex(0x5f5a58))], fire: &[[38.4, 34.6, 1.5]], ..NONE }),
    ("mtn_stone_bridge", Style { body: Some(STONE_LT), paint: &[(Rect(0.0, 4.0, 76.2, 21.4), hex(0xa89f90))], top_paint: &[(Rect(0.0, 4.2, 76.2, 21.2), hex(0xc0b6a4), 0.0)], ..NONE }),
    ("mtn_terrace_store", Style { level: Some(17.0), body: Some(hex(0xa48b63)), room: Some(Rect(4.0, 4.0, 25.5, 18.0)), low_paint: &[(Rect(30.0, 4.0, 47.0, 21.0), GREEN), (Rect(20.0, 24.0, 48.0, 34.5), OCHRE), (Rect(3.0, 36.0, 32.0, 49.0), GREEN)], top_paint: &[(Rect(30.0, 4.0, 47.0, 21.0), GREEN, 14.0), (Rect(20.0, 24.0, 48.0, 34.5), OCHRE, 8.0), (Rect(3.0, 36.0, 32.0, 49.0), GREEN, 2.5)], ..NONE }),
    ("mtn_tomb", Style { wall: Some(ROCK), body: Some(hex(0xa29b90)), roof: Some(STONE_LT), furn: &[STONE_LT], ..NONE }),
    ("swamp_apothecary", Style { level: Some(17.5), fire: &[[20.0, 16.2, 1.6]], low_paint: &[(Rect(36.0, 0.0, 51.0, 13.0), MUD)], furn: &[WOOD, GREEN, WOODS[2], TERRA], ..NONE }),
    ("swamp_boardwalk", Style { planks_over: true, planks: &[(Rect(5.0, 0.4, 20.4, 75.8), WOODS[2])], ..NONE }),
    ("swamp_boardwalk_corner", Style { planks_over: true, planks: &[(Rect(5.0, 5.0, 20.4, 25.0), WOODS[2]), (Rect(20.4, 5.0, 25.0, 20.4), WOODS[2])], ..NONE }),
    ("swamp_boardwalk_ramp", Style { planks_over: true, planks: &[(Rect(5.0, 0.6, 20.4, 48.0), WOODS[2])], ..NONE }),
    ("swamp_boardwalk_t", Style { planks_over: true, planks: &[(Rect(0.4, 5.0, 25.0, 20.4), WOODS[2]), (Rect(5.0, 20.4, 20.4, 25.0), WOODS[2])], ..NONE }),
    ("swamp_bog_forge", Style { body: Some(MUD), top_paint: &[(Disc(41.0, 13.0, 9.0), hex(0xa8603f), 3.0)], paint: &[(Disc(41.0, 13.0, 9.0), hex(0xa8603f))], floor: Some(Some(hex(0x8d7a58))), fire: &[[8.7, 12.8, 1.8], [41.0, 13.0, 1.9]], low_paint: &[(Rect(0.0, 0.0, 51.0, 39.0), MUD), (Rect(6.0, 40.0, 28.0, 49.0), WOOD)], ..NONE }),
    ("swamp_ferry", Style { top: &[("raft", WOODS[2])], ..NONE }),
    ("swamp_fishing_platform", Style { low_paint: &[(Rect(37.0, 0.0, 51.0, 12.0), MUD)], top_paint: &[(Rect(2.0, 6.0, 24.0, 26.0), THATCH, 14.0)], ..NONE }),
    ("swamp_longhouse", Style { lift: Some(&["roof"]), level: Some(16.5), fire: &[[37.8, 16.6, 1.9]], low_paint: &[(Rect(68.0, 0.0, 77.0, 13.0), MUD)], ..NONE }),
    ("swamp_palisade_gate", Style { top: &[("gate", hex(0x8a6844)), ("palisade_w", hex(0x8a6844)), ("palisade_e", hex(0x8a6844))], ..NONE }),
    ("swamp_pens", Style { lift: Some(&[]), low_paint: &[(Rect(35.0, 0.0, 51.0, 14.0), MUD)], ..NONE }),
    ("swamp_raft_house", Style { room: Some(Rect(23.0, 10.0, 45.0, 29.0)), ..NONE }),
    ("swamp_smokehouse", Style { lift: Some(&["roof"]), level: Some(15.5), fire: &[[12.7, 9.5, 1.4]], ..NONE }),
    ("swamp_stilt_hut", Style { lift: Some(&["roof"]), level: Some(19.5), fire: &[[19.4, 18.2, 1.6]], low_paint: &[(Rect(36.0, 0.0, 51.0, 13.0), MUD)], ..NONE }),
    ("swamp_storehouse", Style { lift: Some(&["roof"]), level: Some(25.5), ..NONE }),
    ("swamp_sunken_shrine", Style { body: Some(hex(0x97a08e)), scatter_max: Some(0.05), ..NONE }),
    ("swamp_tavern", Style { level: Some(16.5), low_paint: &[(Rect(58.0, 0.0, 77.0, 6.0), MUD)], ..NONE }),
    ("swamp_trading_post", Style { level: Some(13.5), low_paint: &[(Rect(62.0, 0.0, 77.0, 12.0), MUD)], ..NONE }),
    ("swamp_tree_hut", Style { lift: Some(&["roof", "crown"]), level: Some(23.0), cut: Some(12.0), top: &[("crown", LEAF)], body: Some(hex(0x9a7a50)), ..NONE }),
    ("swamp_watchtower", Style { lift: Some(&["roof"]), level: Some(43.5), cut: Some(8.0), ..NONE }),
    ("swamp_witch_hut", Style { level: Some(17.5), fire: &[[17.4, 17.0, 1.4]], low_paint: &[(Rect(0.0, 0.0, 21.0, 5.0), MUD)], liquid: &[(Disc(14.4, 36.4, 3.0), hex(0x8ec653))], ..NONE }),
    ("forest_burrow_home", Style { body: Some(hex(0x7d9a48)), roof: Some(LEAF_LT), wall: Some(hex(0x7d9a48)), room: Some(And(&Disc(25.4, 20.0, 15.0), &Rect(8.0, 6.0, 43.0, 31.0))), top_paint: &[(Rect(1.0, 37.0, 19.0, 50.0), GREEN, 2.4)], paint: &[(Rect(1.0, 37.0, 19.0, 50.0), GREEN)], fire: &[[16.0, 8.5, 1.4]], ..NONE }),
    ("forest_council_hall", Style { scatter: Some(hex(0xc9a24f)), ..NONE }),
    ("forest_druid_circle", Style { body: Some(STONE_LT), top_paint: &[(Rect(26.0, 0.0, 50.0, 34.0), BARK, 2.0), (Rect(0.0, 0.0, 76.2, 40.0), LEAF, 34.0)], scatter: Some(STONE_LT), ..NONE }),
    ("forest_elk_stables", Style { floor: Some(Some(hex(0xc9b27c))), room: Some(Rect(6.0, 5.0, 70.0, 44.0)), ..NONE }),
    ("forest_great_trunk", Style { lift: Some(&["section", "crown"]), top: &[("crown", LEAF), ("section", BARK)], roof: Some(LEAF), ..NONE }),
    ("forest_greenhouse", Style { wall: Some(hex(0x9aa870)), roof: Some(hex(0xb9cf9a)), paint: &[(Rect(3.0, 8.0, 18.0, 43.0), GREEN), (Rect(32.0, 8.0, 47.0, 43.0), GREEN)], ..NONE }),
    ("forest_hedge_wall", Style { body: Some(GREEN_DK), scatter: Some(LEAF), ..NONE }),
    ("forest_lantern_market", Style { lift: Some(&["awning_l", "awning_c", "awning_r"]), level: Some(27.5), body: Some(WOODS[2]), top: &[("deck", WOODS[2]), ("awning_l", RED), ("awning_c", OCHRE), ("awning_r", BLUE)], ..NONE }),
    ("forest_living_gate", Style { top: &[("perch", WOOD)], top_paint: &[(Rect(31.0, 0.0, 62.0, 26.0), LEAF, 44.0)], low_paint: &[(Rect(-1.0, 0.0, 11.5, 26.0), GREEN_DK), (Rect(65.0, 0.0, 77.0, 26.0), GREEN_DK)], paint: &[(Rect(-1.0, 0.0, 11.5, 26.0), GREEN_DK), (Rect(65.0, 0.0, 77.0, 26.0), GREEN_DK)], ..NONE }),
    ("forest_moonwell", Style { cut_open: true, floor: Some(None), top_paint: &[(Disc(25.4, 25.4, 15.0), LEAF, 40.0)], paint: &[(Disc(25.8, 25.8, 11.5), hex(0xa9d6e4))], scatter: Some(STONE_LT), scatter_max: Some(0.02), ..NONE }),
    ("forest_mushroom_house", Style { roof: Some(CAP), wall: Some(hex(0xe2d6bd)), ..NONE }),
    ("forest_overgrown_ruins", Style { body: Some(STONE), top_paint: &[(Rect(0.0, 0.0, 19.0, 19.0), LEAF, 34.0)], scatter: Some(STONE_LT), ..NONE }),
    ("forest_platform_house", Style { ground: Some(WOODS[2]), body: Some(WOOD), floor: Some(Some(hex(0xc09a68))), ..NONE }),
    ("forest_pod_dwelling", Style { top: &[("pod", hex(0x8a9d4c))], ..NONE }),
    ("forest_ranger_lookout", Style { lift: Some(&[]), top: &[("lookout", WOODS[2])], ..NONE }),
    ("forest_sky_bridge", Style { ground: Some(WOODS[2]), planks: &[(Rect(2.0, 4.0, 74.0, 21.4), WOODS[2])], ..NONE }),
    ("forest_waterfall_bath", Style { wall: Some(STONE), body: Some(STONE), liquid: &[(Disc(36.4, 32.0, 10.6), POOL), (Rect(32.4, 5.6, 39.6, 13.4), POOL)], planks: &[(Minus(&Rect(4.6, 15.9, 26.6, 45.4), &Disc(36.4, 32.0, 12.0)), WOODS[2])], ..NONE }),
    ("forest_woodcarver", Style { room: Some(Rect(5.0, 6.0, 47.0, 41.0)), ..NONE }),
];
