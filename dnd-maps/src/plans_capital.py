"""Colours of the Royal Capital model plans (#33). Keys and units: see planstyles.py."""
from planstyles import GREEN, H, OCHRE, POOL, RED, STONE, STONE_LT, WOOD, WOODS, disc, rect

ASHLAR, FLAG, FLOORS = H("#a59c8d"), H("#cbc5b7"), H("#dcd3c0")
SLATE, SLATE_BLUE, SLATE_GREEN, SLATE_PLUM = H("#6d7a8a"), H("#4f6c94"), H("#6a8379"), H("#80748a")
LEAD, COPPER, GOLD, IVORY = H("#98a3ab"), H("#6fae9b"), H("#d9ae45"), H("#efe8d6")
BOARDS = H("#c39b68")
HEDGE = [H("#5f8a3f"), H("#6b9646")]
GOODS = [WOOD, RED, OCHRE, GREEN, H("#b48a5a"), H("#c98258"), H("#d9c7a8")]

SETS = {"capital": dict(ground=FLAG, wall=ASHLAR, floor=FLOORS, roof=SLATE, furn=WOODS, body=ASHLAR, cut=14.0)}

_BASIN = disc(25.3, 25.0, 13.6)
STYLES = {
    "capital_palace": dict(roof=SLATE_BLUE, water=[(rect(46.4, 33, 55.6, 86), RED)], furn=[STONE_LT],
                           paint=[(rect(38, 19, 64, 33), IVORY), (rect(45.5, 19, 56.5, 26.5), GOLD)],
                           top_paint=[(rect(38, 38, 64, 64), LEAD, 128), (disc(51, 51, 6.6), COPPER, 128)],
                           top=dict(upper=ASHLAR, **{"tower_roof_" + c: SLATE_BLUE for c in ("fl", "fr", "bl", "br")})),
    "capital_gatehouse": dict(floor=None, roof=ASHLAR, top={"portcullis": STONE, "drawbridge": WOOD, "spire_l": SLATE_BLUE, "spire_r": SLATE_BLUE}, furn=[OCHRE], body=ASHLAR),
    "capital_curtain_wall": dict(body=H("#b3aa9b"), wall=ASHLAR),
    "capital_wall_tower": dict(roof=SLATE_BLUE),
    "capital_cathedral": dict(lifted=["nave_roof", "spire_l", "spire_r"], water=[(rect(48.2, 34, 53.6, 121), RED)],
                              paint=[(rect(37, 7, 65, 33.4), IVORY), (rect(43.5, 16.5, 58, 25), GOLD), (disc(63.4, 38.2, 4), STONE_LT)],
                              lamp=[(47.3, 20.7, 0.9), (55.4, 20.7, 0.9)], top={"west_front": H("#b5ab9b"), "spire_l": COPPER, "spire_r": COPPER},
                              top_paint=[(rect(17, 26, 29.3, 122), LEAD, 20), (rect(72, 26, 85, 122), LEAD, 20), (rect(48.5, 26, 53, 141), LEAD, 116)]),
    "capital_townhouse": dict(floor=BOARDS, top={"first": IVORY, "second": IVORY}, roof=SLATE_PLUM, fire=[(8, 7, 0.1)]),
    "capital_row_houses": dict(floor=BOARDS, top={"upper_a": IVORY, "upper_b": H("#d7b9a0"), "upper_c": H("#c9d3cf"), "roof_a": SLATE, "roof_b": SLATE_PLUM, "roof_c": SLATE_GREEN}),
    "capital_guildhall": dict(floor=BOARDS, roof=SLATE_GREEN, paint=[(rect(34, 4, 43, 10), STONE_LT)], top={"upper": ASHLAR}, fire=[(38.4, 7.2, 1.4)],
                              top_paint=[(rect(30, 17, 47, 33), COPPER, 118)]),
    "capital_bank": dict(roof=LEAD, paint=[(rect(3, 4, 26, 15), GOLD)], furn=[WOOD, H("#8c6640"), H("#b48a5a")]),
    "capital_library": dict(floor=BOARDS, top={"dome": COPPER}, paint=[(disc(38, 25.4, 6.9), WOODS[3]), (disc(38, 25.4, 3.2), GOLD)],
                            water=[(rect(19, 12, 57, 39), H("#8f4038"))]),
    "capital_courthouse": dict(top={"spire": SLATE_BLUE}, furn=[WOODS[3], WOODS[1], WOODS[0]], paint=[(rect(18, 38.6, 58, 50.8), STONE_LT)],
                               water=[(rect(34, 27, 42, 38), RED)]),
    "capital_barracks": dict(floor=BOARDS, room=rect(5, 12, 47.8, 41), top_paint=[(rect(53, 5, 73, 47), WOOD, 2.5)],
                             paint=[(rect(8, 11, 15, 23), RED), (rect(22, 11, 45, 16), RED)]),
    "capital_manor": dict(floor=BOARDS, room=rect(11, 5, 66, 28), roof=SLATE_PLUM, top={"upper": IVORY}, furn=[WOODS[3], WOODS[0]],
                          paint=[(rect(5, 34, 72, 71), HEDGE[0]), (rect(18, 50, 58, 55), STONE_LT), (disc(38.2, 52, 8), STONE_LT), (rect(0, 29, 3.9, 76.2), ASHLAR), (rect(72.4, 29, 76.2, 76.2), ASHLAR),
                                 (rect(0, 71.6, 76.2, 76.2), ASHLAR)],
                          liquid=[(disc(38.2, 52, 5.2).difference(disc(38.2, 52, 2.0)), POOL)],
                          top_paint=[(rect(5, 34, 72, 71).difference(disc(38.2, 52, 8).union(rect(18, 50, 58, 55))), HEDGE[0], 2.6), (rect(9, 11, 21, 20), STONE_LT, 60), (rect(56, 11, 69, 20), STONE_LT, 60)]),
    "capital_playhouse": dict(floor=H("#d9c295"), wall=IVORY, roof=H("#b7955a"), body=WOOD, furn=[WOODS[1], WOODS[4], WOODS[3]], room=disc(38.1, 38.1, 33.5)),
    "capital_mage_tower": dict(room=disc(25.2, 25, 11), roof=H("#5d5a93"), top={"observatory": ASHLAR, "floor": BOARDS}, top_paint=[(disc(25.4, 25.2, 1.6), GOLD, 118)]),
    "capital_market_hall": dict(room=rect(3, 5, 73, 46), floor=H("#d6cbb4"), furn=GOODS, top={"hall": ASHLAR}, roof=SLATE,
                                paint=[(rect(17, 21, 24, 28), STONE_LT), (rect(35, 21, 42, 28), STONE_LT), (rect(52, 21, 59, 28), STONE_LT)] +
                                [(rect(x, y, x + 6, y + 4.4), STONE_LT) for x in (2, 17.5, 35, 52.5, 69) for y in (4.8, 42)]),
    "capital_fountain": dict(body=STONE_LT, liquid=[(_BASIN.difference(disc(25.3, 25.0, 8.4)), POOL)],
                             top_paint=[(disc(25.3, 25.0, 7.0), H("#86c0cc"), 14), (disc(25.3, 25.0, 3.1), GOLD, 28), (disc(4.6, 4.3, 3.4), GREEN, 2.5), (disc(46.4, 46.4, 3.4), GREEN, 2.5)]),
    "capital_city_arch": dict(cut_open=True, floor=None, wall=H("#c4b9a4"), body=H("#cfc4ae"), top_paint=[(rect(0, 0, 5, 5), GOLD, 62), (rect(71, 0, 76, 5), GOLD, 62), (rect(0, 20, 5, 25.4), GOLD, 62), (rect(71, 20, 76, 25.4), GOLD, 62)]),
    "capital_royal_stables": dict(floor=H("#d3b678"), room=rect(4.5, 5, 72, 38), roof=SLATE_GREEN, furn=[WOOD, H("#8f5f3a"), H("#b48a5a")], liquid=[(rect(7.6, 44.6, 16.6, 47.2), POOL)],
                                  paint=[(rect(47, 9, 62, 36), H("#7c2f35"))], top_paint=[(rect(5, 42.6, 32, 49), WOOD, 2.6)]),
    "capital_jail": dict(roof=SLATE, furn=[H("#7d6a55"), H("#96805f")]),
    "capital_grand_inn": dict(floor=BOARDS, roof=SLATE_PLUM, top={"upper": IVORY}, paint=[(rect(27, 37, 51, 49.5), STONE_LT)], fire=[(12.8, 16.8, 1.2)],
                              top_paint=[(rect(26, 38, 52, 49), LEAD, 20)]),
}
