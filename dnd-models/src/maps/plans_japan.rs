//! Colors of the model plans of the Japan-Inspired Village (#34), as in `dnd-maps/src/plans_japan.py`. Keys and units: see `Style`.
use super::modelplan::{Shape::{Disc, Grown, Minus, Or, Rect}, Style, NONE};
use super::planstyles::{BLUE, OCHRE, POOL, RED, STONE, STONE_LT, TERRA, WOOD};
use super::palette::{hex, Color};

const EARTH: Color = hex(0xdcc79c);
const RAKED: Color = hex(0xdedacb);
const GRAVEL: Color = hex(0xd3cdbd);
const TATAMI: Color = hex(0xcdc78f);
const BOARDS: Color = hex(0xc49c69);
const DIRT: Color = hex(0xb7986b);
const TIMBER: Color = hex(0x6a4a34);
const PLASTER: Color = hex(0xefe9da);
const TILE: Color = hex(0x6e7982);
const TILE_DK: Color = hex(0x5b656f);
const THATCH: Color = hex(0xc0a05e);
const BARK: Color = hex(0x8f6c4e);
const VERMILION: Color = hex(0xc4482f);
const MOSS: Color = hex(0x8aa556);
const ROCK: Color = hex(0x97948c);
const PINE: [Color; 2] = [hex(0x4f7d3a), hex(0x5d8a3c)];
const CEDAR: [Color; 4] = [hex(0xa67c4e), hex(0xb48a5a), hex(0x8c6640), hex(0xc0945f)];

pub const SETS: &[(&str, Style)] = &[
    ("jp", Style { ground: Some(EARTH), wall: Some(TIMBER), floor: Some(Some(TATAMI)), roof: Some(TILE), furn: &CEDAR, body: Some(BOARDS), cut: Some(14.0), ..NONE }),
];

pub const STYLES: &[(&str, Style)] = &[
    ("jp_farmhouse", Style { level: Some(7.0), cut: Some(10.0), roof: Some(THATCH), water: &[(Rect(9.0, 11.0, 28.5, 46.0), DIRT)], fire: &[[50.2, 25.2, 2.0]], paint: &[(Rect(44.0, 19.0, 56.0, 31.0), STONE), (Rect(8.0, 10.0, 19.0, 16.5), STONE_LT)], ..NONE }),
    ("jp_townhouse", Style { level: Some(5.8), cut: Some(10.0), water: &[(Rect(4.0, 9.0, 12.0, 40.0), DIRT), (Rect(4.0, 52.0, 12.5, 73.0), DIRT), (Rect(2.0, 41.0, 23.0, 50.0), MOSS)], paint: &[(Rect(2.0, 40.5, 23.0, 50.5), ROCK)], top: &[("upper", PLASTER)], top_paint: &[(Rect(2.0, 41.0, 24.0, 50.4), PINE[0], 6.0), (Disc(7.5, 4.5, 4.0), STONE, 1.6)], ..NONE }),
    ("jp_shrine", Style { ground: Some(RAKED), level: Some(9.9), cut: Some(10.0), floor: Some(Some(BOARDS)), roof: Some(BARK), wall: Some(VERMILION), body: Some(BOARDS), paint: &[(Disc(3.3, 31.0, 3.3), STONE), (Disc(47.3, 31.0, 3.3), STONE)], top_paint: &[(Disc(3.3, 31.0, 3.4), STONE, 4.0), (Disc(47.3, 31.0, 3.4), STONE, 4.0), (Rect(18.0, 27.6, 32.0, 35.4), STONE_LT, 4.0)], ..NONE }),
    ("jp_gate", Style { ground: Some(RAKED), body: Some(VERMILION), top_paint: &[(Disc(10.3, 12.4, 6.4), STONE_LT, 1.8), (Disc(40.6, 12.4, 6.4), STONE_LT, 1.8), (Rect(0.0, 9.4, 50.8, 15.2), VERMILION, 8.0)], ..NONE }),
    ("jp_temple_hall", Style { ground: Some(RAKED), level: Some(6.2), cut: Some(11.0), floor: Some(Some(BOARDS)), wall: Some(VERMILION), roof: Some(TILE_DK), body: Some(BOARDS), paint: &[(Rect(25.0, 19.0, 51.0, 31.0), hex(0xd9ae45)), (Disc(28.0, 28.2, 2.4), VERMILION), (Disc(48.6, 28.2, 2.4), VERMILION), (Disc(28.0, 40.0, 2.4), VERMILION), (Disc(48.6, 40.0, 2.4), VERMILION), (Rect(30.0, 41.6, 46.0, 45.6), hex(0x7d5689)), (Disc(22.0, 66.3, 3.0), STONE), (Disc(54.4, 66.3, 3.0), STONE), (Rect(27.0, 60.6, 49.0, 68.6), STONE_LT)], top_paint: &[(Disc(22.0, 66.3, 3.0), STONE, 2.0), (Disc(54.4, 66.3, 3.0), STONE, 2.0), (Rect(27.0, 60.6, 49.0, 68.6), STONE_LT, 2.0)], lamp: &[[33.6, 34.2, 0.8], [42.6, 34.2, 0.8]], ..NONE }),
    ("jp_pagoda", Style { ground: Some(RAKED), level: Some(6.4), cut: Some(11.0), floor: Some(Some(BOARDS)), wall: Some(VERMILION), roof: Some(TILE_DK), top: &[("tier1", TILE_DK), ("tier2", TILE_DK), ("top", TILE_DK)], paint: &[(Disc(14.0, 45.0, 3.0), STONE), (Disc(37.0, 45.0, 3.0), STONE), (Rect(20.0, 18.0, 31.0, 29.0), hex(0xd9ae45))], top_paint: &[(Disc(25.4, 23.6, 2.6), hex(0xd9ae45), 100.0), (Disc(14.0, 45.0, 3.0), STONE, 2.0), (Disc(37.0, 45.0, 3.0), STONE, 2.0)], ..NONE }),
    ("jp_castle_keep", Style { ground: Some(RAKED), level: Some(12.0), cut: Some(10.0), floor: Some(Some(BOARDS)), wall: Some(PLASTER), body: Some(ROCK), roof: Some(TILE_DK), top: &[("tier1", PLASTER), ("tier2", PLASTER), ("top", TILE_DK)], top_paint: &[(Rect(0.0, 0.0, 76.2, 76.2), TILE_DK, 58.0)], paint: &[(Rect(17.0, 36.0, 22.0, 50.0), RED)], ..NONE }),
    ("jp_teahouse", Style { ground: Some(MOSS), level: Some(5.2), cut: Some(10.0), roof: Some(THATCH), paint: &[(Rect(0.0, 0.0, 15.0, 50.0), ROCK), (Rect(15.0, 39.0, 46.0, 50.0), ROCK), (Rect(28.0, 22.0, 35.0, 29.0), STONE)], fire: &[[31.0, 25.4, 1.1]], top_paint: &[(Rect(0.0, 0.0, 11.0, 50.0), ROCK, 3.0), (Rect(11.0, 42.0, 46.0, 50.0), ROCK, 3.0)], ..NONE }),
    ("jp_inn", Style { level: Some(6.0), cut: Some(10.0), water: &[(Rect(14.0, 26.4, 62.0, 36.0), BOARDS)], top: &[("upper", PLASTER)], paint: &[(Rect(42.0, 38.0, 48.0, 44.0), VERMILION)], top_paint: &[(Rect(41.0, 40.0, 52.0, 46.0), WOOD, 5.0)], ..NONE }),
    ("jp_bathhouse", Style { level: Some(5.2), cut: Some(10.0), floor: Some(Some(BOARDS)), liquid: &[(Rect(16.4, 12.4, 31.5, 21.2), hex(0x8fc7cc)), (Or(&Or(&Disc(54.5, 25.0, 9.6), &Disc(59.5, 18.5, 8.0)), &Disc(62.0, 28.0, 6.6)), hex(0x78bcc4))], paint: &[(Rect(41.0, 6.0, 73.0, 43.0), ROCK), (Rect(66.6, 0.0, 76.2, 50.8), hex(0xb7a24e)), (Rect(37.0, 0.0, 76.2, 3.6), hex(0xb7a24e)), (Rect(37.0, 46.8, 76.2, 50.8), hex(0xb7a24e))], top_paint: &[(Rect(73.4, 0.0, 76.2, 50.8), hex(0xb7a24e), 4.0), (Rect(37.6, 0.0, 76.2, 3.2), hex(0xb7a24e), 4.0), (Rect(37.6, 47.6, 76.2, 50.8), hex(0xb7a24e), 4.0), (Or(&Disc(54.0, 24.0, 9.4), &Disc(60.0, 19.0, 7.4)), hex(0x78bcc4), 0.7)], ..NONE }),
    ("jp_storehouse", Style { level: Some(3.2), floor: Some(Some(BOARDS)), wall: Some(PLASTER), body: Some(STONE_LT), furn: &[WOOD, OCHRE, hex(0xb48a5a), hex(0x8c6640)], ..NONE }),
    ("jp_brewery", Style { level: Some(3.2), floor: Some(Some(DIRT)), wall: Some(PLASTER), body: Some(WOOD), furn: &[hex(0xc0945f), hex(0xa67c4e)], room: Some(Rect(11.6, 8.4, 64.0, 35.6)), liquid: &[(Disc(24.0, 18.6, 4.8), hex(0xefe8d2)), (Disc(38.0, 18.6, 4.8), hex(0xefe8d2)), (Disc(52.0, 18.6, 4.8), hex(0xefe8d2))], top_paint: &[(Disc(15.0, 42.6, 5.0), PINE[0], 12.0)], ..NONE }),
    ("jp_bell_tower", Style { ground: Some(RAKED), body: Some(STONE_LT), furn: &[VERMILION], cut: Some(9.0), room: Some(Rect(4.0, 3.0, 21.4, 21.4)), floor: Some(Some(STONE_LT)), top: &[("bell", hex(0x6fae9b))], liquid: &[(Disc(12.7, 12.4, 3.6), hex(0x6fae9b))], ..NONE }),
    ("jp_arched_bridge", Style { ground: Some(hex(0x7fb0b4)), body: Some(hex(0xc08a5a)), top_paint: &[(Rect(0.0, 0.0, 76.2, 5.0), VERMILION, 6.0), (Rect(0.0, 20.2, 76.2, 25.4), VERMILION, 6.0), (Rect(0.0, 0.0, 10.0, 25.4), STONE_LT, 0.5), (Rect(66.0, 0.0, 76.2, 25.4), STONE_LT, 0.5)], ..NONE }),
    ("jp_shop", Style { level: Some(6.0), cut: Some(10.0), top: &[("upper", PLASTER)], furn: &[WOOD, OCHRE, TERRA, BLUE], water: &[(Rect(22.0, 22.0, 41.0, 34.0), DIRT)], paint: &[(Rect(9.0, 21.0, 21.0, 35.0), BOARDS)], top_paint: &[(Rect(21.0, 38.0, 39.0, 44.0), OCHRE, 3.0)], ..NONE }),
    ("jp_samurai_residence", Style { ground: Some(GRAVEL), level: Some(6.8), cut: Some(11.0), wall: Some(PLASTER), body: Some(STONE_LT), room: Some(Rect(41.0, 12.0, 70.0, 36.0)), roof: Some(TILE_DK), paint: &[(Rect(5.0, 12.0, 33.0, 52.0), ROCK), (Disc(18.0, 44.0, 5.6), PINE[0])], liquid: &[(Disc(20.0, 34.6, 8.4), POOL)], top_paint: &[(Rect(8.0, 40.0, 27.0, 58.0), PINE[0], 14.0), (Rect(0.0, 0.0, 76.2, 3.6), TILE, 16.0), (Rect(0.0, 0.0, 3.6, 66.0), TILE, 16.0), (Rect(72.6, 0.0, 76.2, 66.0), TILE, 16.0), (Disc(20.0, 34.6, 7.6), POOL, 0.7)], ..NONE }),
    ("jp_dojo", Style { floor: Some(Some(BOARDS)), furn: &[hex(0xa67c4e), hex(0x8c6640), OCHRE], roof: Some(TILE), paint: &[(Disc(71.6, 32.0, 3.6), STONE), (Rect(12.0, 8.6, 65.0, 16.0), TATAMI)], top_paint: &[(Disc(71.6, 46.0, 4.0), WOOD, 4.0)], ..NONE }),
    ("jp_fishing_hut", Style { floor: Some(Some(DIRT)), roof: Some(THATCH), room: Some(Rect(28.6, 3.8, 46.0, 16.6)), body: Some(WOOD), water: &[(Rect(0.0, 18.8, 50.8, 25.4), hex(0x7fb0b4))], ..NONE }),
    ("jp_lantern_garden", Style { ground: Some(RAKED), body: Some(STONE_LT), liquid: &[(Grown(&Grown(&Rect(20.0, 14.0, 29.6, 27.6), -1.0), 1.0), POOL), (Grown(&Grown(&Rect(35.4, 13.0, 46.0, 27.0), -3.0), 3.0), POOL)], top_paint: &[(Minus(&Rect(2.0, 6.0, 27.0, 25.0), &Disc(4.4, 26.0, 3.0)), PINE[0], 12.0), (Disc(24.0, 5.4, 6.0), ROCK, 3.4)], ..NONE }),
    ("jp_checkpoint", Style { wall: Some(TIMBER), body: Some(WOOD), floor: Some(Some(BOARDS)), room: Some(Rect(55.0, 3.6, 73.0, 17.0)), top_paint: &[(Rect(28.0, 8.0, 49.0, 17.0), TILE, 28.0)], ..NONE }),
];
