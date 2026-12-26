"""Colours of the Japan-Inspired Village model plans (#34). Keys and units: see planstyles.py."""
from planstyles import BLUE, H, OCHRE, POOL, RED, STONE, STONE_LT, TERRA, WOOD, disc, rect

EARTH, RAKED, GRAVEL = H("#dcc79c"), H("#dedacb"), H("#d3cdbd")
TATAMI, BOARDS, DIRT = H("#cdc78f"), H("#c49c69"), H("#b7986b")
TIMBER, PLASTER, TILE, TILE_DK, THATCH, BARK = H("#6a4a34"), H("#efe9da"), H("#6e7982"), H("#5b656f"), H("#c0a05e"), H("#8f6c4e")
VERMILION, PINE, MOSS, ROCK = H("#c4482f"), [H("#4f7d3a"), H("#5d8a3c")], H("#8aa556"), H("#97948c")
CEDAR = [H("#a67c4e"), H("#b48a5a"), H("#8c6640"), H("#c0945f")]

SETS = {"jp": dict(ground=EARTH, wall=TIMBER, floor=TATAMI, roof=TILE, furn=CEDAR, body=BOARDS, cut=14.0)}

STYLES = {
    "jp_farmhouse": dict(level=7.0, cut=10.0, roof=THATCH, water=[(rect(9, 11, 28.5, 46), DIRT)], fire=[(50.2, 25.2, 2.0)],
                         paint=[(rect(44, 19, 56, 31), STONE), (rect(8, 10, 19, 16.5), STONE_LT)]),
    "jp_townhouse": dict(level=5.8, cut=10.0, water=[(rect(4, 9, 12, 40), DIRT), (rect(4, 52, 12.5, 73), DIRT), (rect(2, 41, 23, 50), MOSS)],
                         paint=[(rect(2, 40.5, 23, 50.5), ROCK)], top={"upper": PLASTER},
                         top_paint=[(rect(2, 41, 24, 50.4), PINE[0], 6), (disc(7.5, 4.5, 4), STONE, 1.6)]),
    "jp_shrine": dict(ground=RAKED, level=9.9, cut=10.0, floor=BOARDS, roof=BARK, wall=VERMILION, body=BOARDS,
                      paint=[(disc(3.3, 31, 3.3), STONE), (disc(47.3, 31, 3.3), STONE)], top_paint=[(disc(3.3, 31, 3.4), STONE, 4), (disc(47.3, 31, 3.4), STONE, 4), (rect(18, 27.6, 32, 35.4), STONE_LT, 4)]),
    "jp_gate": dict(ground=RAKED, body=VERMILION, top_paint=[(disc(10.3, 12.4, 6.4), STONE_LT, 1.8), (disc(40.6, 12.4, 6.4), STONE_LT, 1.8), (rect(0, 9.4, 50.8, 15.2), VERMILION, 8)]),
    "jp_temple_hall": dict(ground=RAKED, level=6.2, cut=11.0, floor=BOARDS, wall=VERMILION, roof=TILE_DK, body=BOARDS,
                           paint=[(rect(25, 19, 51, 31), H("#d9ae45")), (disc(28, 28.2, 2.4), VERMILION), (disc(48.6, 28.2, 2.4), VERMILION), (disc(28, 40, 2.4), VERMILION), (disc(48.6, 40, 2.4), VERMILION),
                                  (rect(30, 41.6, 46, 45.6), H("#7d5689")), (disc(22, 66.3, 3), STONE), (disc(54.4, 66.3, 3), STONE), (rect(27, 60.6, 49, 68.6), STONE_LT)],
                           top_paint=[(disc(22, 66.3, 3), STONE, 2), (disc(54.4, 66.3, 3), STONE, 2), (rect(27, 60.6, 49, 68.6), STONE_LT, 2)], lamp=[(33.6, 34.2, 0.8), (42.6, 34.2, 0.8)]),
    "jp_pagoda": dict(ground=RAKED, level=6.4, cut=11.0, floor=BOARDS, wall=VERMILION, roof=TILE_DK, top={"tier1": TILE_DK, "tier2": TILE_DK, "top": TILE_DK},
                      paint=[(disc(14, 45, 3), STONE), (disc(37, 45, 3), STONE), (rect(20, 18, 31, 29), H("#d9ae45"))],
                      top_paint=[(disc(25.4, 23.6, 2.6), H("#d9ae45"), 100), (disc(14, 45, 3), STONE, 2), (disc(37, 45, 3), STONE, 2)]),
    "jp_castle_keep": dict(ground=RAKED, level=12.0, cut=10.0, floor=BOARDS, wall=PLASTER, body=ROCK, roof=TILE_DK, top={"tier1": PLASTER, "tier2": PLASTER, "top": TILE_DK},
                           top_paint=[(rect(0, 0, 76.2, 76.2), TILE_DK, 58)], paint=[(rect(17, 36, 22, 50), RED)]),
    "jp_teahouse": dict(ground=MOSS, level=5.2, cut=10.0, roof=THATCH, paint=[(rect(0, 0, 15, 50), ROCK), (rect(15, 39, 46, 50), ROCK), (rect(28, 22, 35, 29), STONE)], fire=[(31.0, 25.4, 1.1)],
                        top_paint=[(rect(0, 0, 11, 50), ROCK, 3), (rect(11, 42, 46, 50), ROCK, 3)]),
    "jp_inn": dict(level=6.0, cut=10.0, water=[(rect(14, 26.4, 62, 36), BOARDS)], top={"upper": PLASTER}, paint=[(rect(42, 38, 48, 44), VERMILION)], top_paint=[(rect(41, 40, 52, 46), WOOD, 5)]),
    "jp_bathhouse": dict(level=5.2, cut=10.0, floor=BOARDS, liquid=[(rect(16.4, 12.4, 31.5, 21.2), H("#8fc7cc")), (disc(54.5, 25, 9.6).union(disc(59.5, 18.5, 8)).union(disc(62, 28, 6.6)), H("#78bcc4"))],
                         paint=[(rect(41, 6, 73, 43), ROCK), (rect(66.6, 0, 76.2, 50.8), H("#b7a24e")), (rect(37, 0, 76.2, 3.6), H("#b7a24e")), (rect(37, 46.8, 76.2, 50.8), H("#b7a24e"))],
                         top_paint=[(rect(73.4, 0, 76.2, 50.8), H("#b7a24e"), 4), (rect(37.6, 0, 76.2, 3.2), H("#b7a24e"), 4), (rect(37.6, 47.6, 76.2, 50.8), H("#b7a24e"), 4), (disc(54, 24, 9.4).union(disc(60, 19, 7.4)), H("#78bcc4"), 0.7)]),
    "jp_storehouse": dict(level=3.2, floor=BOARDS, wall=PLASTER, body=STONE_LT, furn=[WOOD, OCHRE, H("#b48a5a"), H("#8c6640")]),
    "jp_brewery": dict(level=3.2, floor=DIRT, wall=PLASTER, body=WOOD, furn=[H("#c0945f"), H("#a67c4e")], room=rect(11.6, 8.4, 64, 35.6), liquid=[(disc(x, 18.6, 4.8), H("#efe8d2")) for x in (24, 38, 52)],
                       top_paint=[(disc(15, 42.6, 5), PINE[0], 12)]),
    "jp_bell_tower": dict(ground=RAKED, body=STONE_LT, furn=[VERMILION], cut=9.0, room=rect(4, 3, 21.4, 21.4), floor=STONE_LT, top={"bell": H("#6fae9b")}, liquid=[(disc(12.7, 12.4, 3.6), H("#6fae9b"))]),
    "jp_arched_bridge": dict(ground=H("#7fb0b4"), body=H("#c08a5a"), top_paint=[(rect(0, 0, 76.2, 5.0), VERMILION, 6), (rect(0, 20.2, 76.2, 25.4), VERMILION, 6), (rect(0, 0, 10, 25.4), STONE_LT, 0.5), (rect(66, 0, 76.2, 25.4), STONE_LT, 0.5)]),
    "jp_shop": dict(level=6.0, cut=10.0, top={"upper": PLASTER}, furn=[WOOD, OCHRE, TERRA, BLUE], water=[(rect(22, 22, 41, 34), DIRT)], paint=[(rect(9, 21, 21, 35), BOARDS)],
                    top_paint=[(rect(21, 38, 39, 44), OCHRE, 3)]),
    "jp_samurai_residence": dict(ground=GRAVEL, level=6.8, cut=11.0, wall=PLASTER, body=STONE_LT, room=rect(41, 12, 70, 36), roof=TILE_DK,
                                 paint=[(rect(5, 12, 33, 52), ROCK), (disc(18, 44, 5.6), PINE[0])], liquid=[(disc(20, 34.6, 8.4), POOL)],
                                 top_paint=[(rect(8, 40, 27, 58), PINE[0], 14), (rect(0, 0, 76.2, 3.6), TILE, 16), (rect(0, 0, 3.6, 66), TILE, 16), (rect(72.6, 0, 76.2, 66), TILE, 16), (disc(20, 34.6, 7.6), POOL, 0.7)]),
    "jp_dojo": dict(floor=BOARDS, furn=[H("#a67c4e"), H("#8c6640"), OCHRE], roof=TILE, paint=[(disc(71.6, 32, 3.6), STONE), (rect(12, 8.6, 65, 16), TATAMI)], top_paint=[(disc(71.6, 46, 4), WOOD, 4)]),
    "jp_fishing_hut": dict(floor=DIRT, roof=THATCH, room=rect(28.6, 3.8, 46, 16.6), body=WOOD, water=[(rect(0, 18.8, 50.8, 25.4), H("#7fb0b4"))]),
    "jp_lantern_garden": dict(ground=RAKED, body=STONE_LT, liquid=[(rect(20, 14, 29.6, 27.6).buffer(-1).buffer(1), POOL), (rect(35.4, 13, 46, 27).buffer(-3).buffer(3), POOL)],
                              top_paint=[(rect(2, 6, 27, 25).difference(disc(4.4, 26, 3)), PINE[0], 12), (disc(24, 5.4, 6), ROCK, 3.4)]),
    "jp_checkpoint": dict(wall=TIMBER, body=WOOD, floor=BOARDS, room=rect(55, 3.6, 73, 17), top_paint=[(rect(28, 8, 49, 17), TILE, 28)]),
}
