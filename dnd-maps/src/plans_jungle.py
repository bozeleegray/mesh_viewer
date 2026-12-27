"""Colours of the Jungle Temple City model plans (#1634). Keys and units: see planstyles.py."""
from planstyles import BLUE, BONE, H, HIDE, OCHRE, PLUM, RED, TERRA, WOOD, WOODS, disc, rect

LIMESTONE, LIME_LT, LIME_DK, STUCCO = H("#c2bba4"), H("#d8d1ba"), H("#a39d88"), H("#cf7f5a")
FLOORJ, EARTH, DAUB = H("#c9b48a"), H("#a88f62"), H("#c49a68")
PALM, PALM_LT, JADE, WATER, DEEP = H("#b8984e"), H("#cbad62"), H("#5fa58c"), H("#5f9f96"), H("#3f8f92")
LEAF = [H("#4f8a3c"), H("#6aa148"), H("#3f7434")]

SETS = {"jungle": dict(ground=H("#a3a56f"), wall=LIMESTONE, floor=FLOORJ, roof=PALM, furn=WOODS, body=LIMESTONE, cut=14.0)}

_POOL = disc(41.5, 38, 22).intersection(rect(18, 21, 62, 62))
STYLES = {
    "jungle_step_pyramid": dict(ground=LIME_LT, lifted=["sanctum"], level=52.8, cut=2.0, floor=None, body=LIMESTONE, top={"upper": LIMESTONE, "sanctum": H("#cdbfa2")},
                                top_paint=[(rect(29, 32, 47, 38), STUCCO, 80), (rect(29, 49, 47, 70), LIME_LT, 11)]),
    "jungle_sun_altar": dict(ground=LIME_LT, body=LIMESTONE, top_paint=[(rect(16, 20, 35, 31), STUCCO, 17)] + [(disc(x, y, 1.7), H("#f9b23c"), 24) for x in (11.4, 39.4) for y in (14, 36.6)]),
    "jungle_observatory": dict(ground=LIME_LT, roof=LIME_LT, body=LIMESTONE, room=disc(25.4, 23, 15.5), top_paint=[(disc(25.4, 21.6, 3.2), JADE, 66)]),
    "jungle_ball_court": dict(ground=H("#d6c9a4"), body=LIMESTONE, top_paint=[(disc(x, 25.4, 5.4), STUCCO, 2.2) for x in (18, 35.2, 52.4)] + [(rect(0, 1, 7.4, 50), LEAF[0], 3)]),
    "jungle_palace": dict(ground=LIME_LT, roof=LIME_LT, furn=[RED, WOOD, TERRA, OCHRE, JADE], body=LIMESTONE, top_paint=[(rect(17, 18, 61, 26), STUCCO, 60)]),
    "jungle_skull_rack": dict(ground=LIME_LT, body=LIMESTONE, top_paint=[(rect(3.6, 4, 48, 9.6), BONE, 20)]),
    "jungle_thatch_house": dict(ground=EARTH, wall=DAUB, room=disc(25.4, 24, 16), furn=[HIDE, WOOD, TERRA, OCHRE]),
    "jungle_long_house": dict(lifted=["roof"], level=19.4, cut=11.0, wall=DAUB, body=WOOD, ground=EARTH, floor=H("#b99463"), top={"house": WOOD, "roof": PALM}, furn=[HIDE, WOOD, TERRA, OCHRE]),
    "jungle_tree_shelter": dict(ground=EARTH, lifted=["roof"], level=29.0, cut=9.0, body=WOOD, wall=WOODS[3], floor=None, top={"deck": WOOD}),
    "jungle_market": dict(ground=LIME_LT, body=LIMESTONE, floor=None, wall=WOOD, furn=[OCHRE, TERRA, RED, JADE, WOOD, PLUM], cut=11.0,
                          paint=[(rect(27, 0, 48, 8), LEAF[0]), (rect(24, 14, 46, 50), LEAF[1])], top_paint=[(rect(27, 0, 48, 8), LEAF[0], 2.4), (rect(24, 14, 46, 50), LEAF[1], 2.4)]),
    "jungle_cacao_house": dict(ground=EARTH, level=5.4, cut=11.0, wall=DAUB, furn=[TERRA, WOOD, H("#7a4a2f")], body=WOOD,
                               paint=[(rect(37, 17, 50, 49), H("#7a4a2f")), (rect(36, 0, 50, 8), LEAF[0]), (rect(0, 41, 13, 50), LEAF[0])],
                               top_paint=[(rect(37, 17, 50, 49), H("#7a4a2f"), 4), (rect(36, 0, 50, 8), LEAF[0], 2.4), (rect(0, 41, 13, 50), LEAF[0], 2.4)]),
    "jungle_feather_worker": dict(ground=EARTH, wall=DAUB, furn=[RED, BLUE, JADE, OCHRE, PLUM, WOOD], body=WOOD, top_paint=[(disc(9, 42, 6.4), JADE, 5), (rect(33, 38, 50.8, 44), RED, 5)]),
    "jungle_sacred_pool": dict(ground=H("#7f9a55"), body=LIMESTONE, water=[(_POOL, DEEP)], top_paint=[(disc(x, y, 2.9), LEAF[1], 3.2) for x, y in ((29, 30), (40.4, 27.6), (46, 32), (50, 36.6), (47.6, 47.4), (25.6, 35))]
                               + [(rect(28, 3, 48.5, 23), LIME_LT, 20)]),
    "jungle_rope_bridge": dict(ground=WATER, body=H("#a8834e"), top_paint=[(rect(0, 0, 7, 25.4), LIMESTONE, 3), (rect(69, 0, 76.2, 25.4), LIMESTONE, 3)]),
    "jungle_canoe_landing": dict(ground=WATER, body=H("#a68a5c"), top_paint=[(rect(0, 17, 33, 25), H("#8a5f3c"), 3.4), (rect(45, 15, 74, 22.6), H("#8a5f3c"), 8), (rect(0, 0, 38.4, 16), H("#b48a5a"), 5)]),
    "jungle_stone_gate": dict(cut_open=True, floor=None, wall=LIMESTONE, body=LIMESTONE, ground=LIME_LT, top_paint=[(rect(70, 0, 76, 5), LEAF[0], 38), (rect(0, 20, 6, 25.4), LEAF[0], 38)]),
    "jungle_watch_platform": dict(ground=EARTH, level=28.4, cut=9.0, wall=WOODS[3], body=WOOD, floor=None),
    "jungle_shaman_hut": dict(ground=EARTH, level=5.4, cut=11.0, wall=DAUB, body=LIMESTONE, furn=[WOOD, TERRA, JADE, PLUM], top_paint=[(rect(0, 0, 9, 8), LEAF[0], 2.4), (rect(39, 0, 50.8, 8), LEAF[0], 2.4), (rect(0, 43, 13, 50.8), LEAF[0], 2.4), (rect(40, 43, 50.8, 50.8), LEAF[0], 2.4)],
                              fire=[(33.4, 27.4, 0.9)]),
    "jungle_lost_temple": dict(ground=H("#8f9a62"), roof=LIME_DK, body=LIME_DK, wall=LIME_DK, furn=[LIMESTONE, LIME_DK, H("#b1aa92")], floor=H("#bdb596"), room=rect(14, 17.6, 62, 43.4),
                               paint=[(rect(3, 18, 13, 64), LEAF[0]), (rect(28, 7, 56, 14), LEAF[0]), (rect(64, 26, 72, 33), LEAF[1])],
                               top_paint=[(rect(47, 0, 76, 22), LEAF[2], 30), (rect(3, 18, 9.2, 64), LEAF[0], 11), (rect(28, 5, 54, 12), LEAF[0], 11), (rect(12, 28, 40, 42), LEAF[1], 62.5)]),
    "jungle_stone_head": dict(ground=H("#7f9a55"), body=H("#aaa58f")),
}
