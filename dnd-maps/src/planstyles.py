"""Colours of the model plans (modelplan.py): what horizontal slices of a one-material model cannot tell.

Positions are millimetres from the back left corner of the footprint, x along the front, y towards the front.
Keys: ground (base plate), wall, floor (inside the walls), furn (tones of loose pieces), roof, body (base piece seen
from above), cut (height of the plan cut above the floor), level (floor height, when it is not the ground floor),
room (floor area, when the walls are too open to enclose one), cut_open (cut scenery that has no loose roof),
lifted (pieces taken off for layer 22, when it is to show another storey than the ground floor),
water / liquid: [(shape, colour)] under and over the furniture, paint / top_paint: [(shape, colour, z from)],
top: {piece: colour}, fire / lamp: [(x, y, radius)]."""
from reportlab.lib.colors import HexColor as H
from shapely.geometry import Point, box as rect
from shapely.ops import unary_union

WOODS = [H("#a67c4e"), H("#97703f"), H("#b48a5a"), H("#8c6640"), H("#b99463")]
WOOD, SNOW, SNOWBLK, ICE, ICEFLOOR = WOODS[0], H("#eef2f4"), H("#cfdfe9"), H("#a9cfe0"), H("#cfe2ea")
HIDE, FUR, BONE, TURF, TURFSNOW = H("#b98f60"), H("#8a6a4c"), H("#e9dfc6"), H("#98a077"), H("#cdd3bb")
STONE, STONE_LT, SLATE, ROCK = H("#8f8b86"), H("#b4aea4"), H("#5c6470"), H("#8a8277")
LIME, TAR, PLASTER = H("#efe7d4"), H("#54483f"), H("#d5c9ae")
ADOBE, TURQ, TERRA, SANDST = H("#c79a63"), H("#58a8a3"), H("#b9694a"), H("#d2b583")
GREEN, GREEN_DK = H("#6f9a45"), H("#4f7d3a")
RED, BLUE, OCHRE, PLUM = H("#a8463a"), H("#47719a"), H("#cf9a34"), H("#7d5689")
POOL, SEA, BRINE = H("#5fa6bb"), H("#7fb6c6"), H("#cfe3e2")
CLOTHS = [RED, BLUE, OCHRE, PLUM]


def disc(x, y, r):
    return Point(x, y).buffer(r, resolution=12)


ALL = rect(-5, -5, 140, 140)

SETS = {
    "arctic": dict(ground=H("#e6ebee"), wall=H("#7d5b3d"), floor=H("#b39a78"), roof=SNOW, furn=WOODS, cut=14.0),
    "coast": dict(ground=H("#cfc3a4"), wall=H("#75695c"), floor=H("#b0936c"), roof=SLATE, furn=WOODS, cut=14.0),
    "desert": dict(ground=H("#dfc48f"), wall=ADOBE, floor=H("#e3cda2"), roof=H("#dcb67f"), furn=WOODS, cut=14.0),
}
_SNOWS = [SNOWBLK, H("#c5d7e2")]
_GREYS = [STONE, STONE_LT, H("#a19b92")]
_POTS = [TERRA, H("#a8603f"), H("#c98258"), H("#b48a5a")]

STYLES = {
    # ---------------------------------------------------------------- Arctic Village (#16)
    "arctic_boathouse": dict(paint=[(rect(10, 8, 67, 23), HIDE)], room=rect(3, 3, 73, 25)),
    "arctic_bone_hut": dict(furn=[BONE], room=rect(12, 5, 38.5, 39), top={"cover": HIDE}, body=BONE, fire=[(25.4, 27.5, 2.0)],
                            paint=[(rect(12.7, 5, 38, 22.4) & disc(25.4, 20, 15), HIDE), (disc(21.4, 14.4, 3.6), FUR), (disc(30.3, 15.2, 3.6), FUR),
                                   (disc(17.2, 32.2, 2.6), WOOD), (disc(32.8, 31.3, 4.6), WOOD)]),
    "arctic_cairn_shrine": dict(body=STONE),
    "arctic_fish_racks": dict(body=WOOD),
    "arctic_great_dome": dict(furn=_SNOWS[:1], body=SNOWBLK, room=disc(41.1, 28, 21), floor=H("#c9b99e"),
                              paint=[(disc(41.1, 28, 20.6) & rect(0, 0, 80, 27.4), HIDE), (disc(41.1, 28, 20.6) & rect(22, 33, 34.2, 48), WOOD),
                                     (disc(41.1, 28, 20.6) & rect(48, 33, 62.4, 48), WOOD), (disc(31.6, 19, 4.3), FUR), (disc(41.7, 17.6, 4.3), FUR),
                                     (disc(52.3, 20.3, 3.8), FUR), (disc(68, 52, 9), FUR)],
                              lamp=[(40.9, 8.5, 1.0), (21.4, 28, 1.0), (61, 28, 1.0), (26, 40.7, 1.0), (56.4, 40.7, 1.0)], top_paint=[(disc(68, 52, 9), FUR, 2)]),
    "arctic_hide_tent": dict(room=disc(12.7, 12.7, 8), top={"cover": HIDE}, body=STONE, fire=[(12.7, 12.9, 1.5)]),
    "arctic_ice_gate": dict(wall=ICE, body=ICE, cut_open=True, floor=None),
    "arctic_ice_wall": dict(wall=ICE, body=ICE),
    "arctic_ice_shelter": dict(ground=ICEFLOOR, body=SNOWBLK, liquid=[(disc(12, 17.3, 2.6), POOL)]),
    "arctic_jetty": dict(ground=ICEFLOOR, body=WOOD),
    "arctic_jetty_segment": dict(ground=ICEFLOOR, body=WOOD),
    "arctic_kennel": dict(body=WOOD, paint=[(disc(9, 36, 7.5), FUR)]),
    "arctic_log_cabin": dict(body=SNOW, furn=[SNOW], room=rect(10, 13, 41, 39), fire=[(35.6, 25.4, 1.8)],
                             paint=[(rect(10.5, 13.4, 41, 38.2), WOOD), (rect(12.5, 15.5, 23, 21), RED)],
                             top_paint=[(rect(40.5, 20, 50, 30), STONE, 10)]),
    "arctic_meat_cache": dict(level=18.6, cut=5.5, body=WOOD, room=rect(5, 6, 21, 20)),
    "arctic_sauna": dict(fire=[(40.3, 7.8, 1.7)]),
    "arctic_shaman_lodge": dict(body=SNOW, furn=[SNOW], fire=[(25.2, 24.4, 1.8)], top={"dome": TURFSNOW}, room=disc(25.4, 24.5, 15.5),
                                paint=[(disc(25.4, 24.5, 15.3), HIDE), (rect(16, 14, 34, 19), FUR)]),
    "arctic_smokehouse": dict(body=WOOD, fire=[(20.3, 11.4, 1.5)]),
    "arctic_snow_dome": dict(furn=_SNOWS[:1], body=SNOWBLK, room=disc(25.4, 21.4, 16.6), floor=H("#c9b99e"), lamp=[(19.3, 26.5, 1.1)],
                             paint=[(disc(25.4, 21.4, 16.3) & rect(0, 0, 60, 23.3), HIDE), (disc(19.5, 17, 3.5), FUR), (disc(30.5, 17.2, 3.2), FUR), (disc(8, 43.5, 6.5), WOOD)], top_paint=[(disc(8, 43.5, 6.5), WOOD, 2)]),
    "arctic_storehouse": dict(wall=TURF, body=TURFSNOW, roof=SNOW, room=rect(11.5, 13, 39, 37)),
    "arctic_trading_post": dict(water=[(rect(14, 31.8, 62.3, 50), WOODS[2])]),
    "arctic_turf_longhouse": dict(wall=TURF, body=WOOD, roof=TURFSNOW, fire=[(36.6, 25.4, 2.0)], paint=[(rect(10, 9, 65, 42), HIDE)]),
    "arctic_watchtower": dict(wall=STONE, body=SNOW, furn=[SNOW], top={"stage": STONE, "platform": WOOD}, room=rect(12, 12, 38.5, 39.5),
                              paint=[(rect(13.4, 13.4, 37.6, 38), WOOD)]),
    # ---------------------------------------------------------------- Coastal Fishing Village (#27)
    "coast_boathouse": dict(wall=TAR, body=TAR, room=rect(4.2, 11, 70.3, 41.3), water=[(rect(28, 19.6, 48.3, 50.8), SEA)]),
    "coast_breakwater": dict(ground=SEA, body=STONE, lamp=[(64.6, 12.5, 1.6)]),
    "coast_chandlery": dict(wall=TAR, body=WOOD),
    "coast_cottage": dict(wall=PLASTER, body=WOOD, floor=STONE_LT, fire=[(9.7, 16.3, 1.6)]),
    "coast_customs_house": dict(wall=STONE, body=WOOD, floor=STONE_LT),
    "coast_dock": dict(ground=SEA, body=WOOD),
    "coast_fish_market": dict(body=WOOD, room=rect(3, 3, 73.2, 47.5), floor=STONE_LT, wall=STONE),
    "coast_harbormaster": dict(wall=PLASTER, body=WOOD, ground=H("#b9b1a2")),
    "coast_lighthouse": dict(wall=LIME, body=STONE, top={"upper": LIME, "gallery": STONE, "lantern": RED}),
    "coast_net_loft": dict(wall=TAR, body=WOOD, room=rect(4, 5, 27, 20.5)),
    "coast_quay": dict(ground=SEA, body=STONE_LT),
    "coast_ropewalk": dict(wall=TAR, body=WOOD, room=rect(6.5, 5.5, 95.5, 22)),
    "coast_salt_works": dict(wall=STONE, body=STONE_LT, liquid=[(rect(x, y, x + 13.4, y + 7.4), c) for x, y, c in (
        (1.8, 30.2, LIME), (18.1, 30.2, BRINE), (34.4, 30.2, BRINE), (1.8, 40.9, BRINE), (34.4, 40.9, LIME))] + [(disc(41.5, 9.7, 3.9), SEA)]),
    "coast_sea_shrine": dict(wall=STONE_LT, body=STONE, roof=H("#6d7a80")),
    "coast_shipwright": dict(body=WOOD, water=[(rect(80.7, 0, 101.6, 50.8), SEA)]),
    "coast_smokehouse": dict(wall=TAR, body=WOOD, room=rect(16.5, 5, 46.5, 22), fire=[(36.8, 12.7, 1.8)]),
    "coast_smugglers_cave": dict(wall=ROCK, body=ROCK, roof=H("#9a9285"), floor=H("#cdb98f")),
    "coast_stilt_house": dict(ground=SEA, level=21.5, cut=12.0, wall=TAR, body=WOOD, top={"house": WOOD}),
    "coast_tavern": dict(wall=PLASTER, body=WOOD, top={"upper": PLASTER}, fire=[(9.3, 25.2, 1.7)]),
    "coast_warehouse": dict(wall=STONE, body=WOOD, top={"upper": TAR}),
    # ---------------------------------------------------------------- Desert Oasis Town (#28)
    "desert_adobe_house": dict(body=ADOBE, fire=[(23.5, 21, 1.5)]),
    "desert_bathhouse": dict(furn=[SANDST, LIME], floor=H("#d7e2da"), liquid=[(rect(27.2, 6.9, 44.9, 16.2), POOL), (disc(16.1, 19.3, 1.9), POOL), (disc(16.1, 37.3, 1.5), POOL)],
                             top_paint=[(disc(25.2, 18.2, 13), TURQ, 44), (disc(25.2, 38.3, 6.4), TURQ, 44)]),
    "desert_bazaar_arcade": dict(furn=_POTS, roof=H("#cda26b"), room=rect(3, 3, 73, 47.5), paint=[(rect(32, 20, 47, 31), WOOD)],
                                 top_paint=[(disc(38, 6.3, 4.2), TURQ, 46), (disc(38, 44.3, 4.2), TURQ, 46)]),
    "desert_bazaar_stalls": dict(furn=_POTS, top_paint=[(rect(0, 16.6, 25.4, 25.4), RED, 20), (rect(25.4, 16.6, 50.8, 25.4), BLUE, 20), (rect(50.8, 16.6, 76.2, 25.4), OCHRE, 20)],
                                 paint=[(rect(0, 17.5, 19, 25), RED), (rect(50, 0, 76.2, 8), OCHRE)]),
    "desert_camel_corral": dict(body=WOOD, floor=H("#d8bd7a"), liquid=[(rect(63.7, 5.9, 71.4, 9.4), POOL)], top_paint=[(rect(5, 21, 34, 33), OCHRE, 20)]),
    "desert_caravanserai": dict(furn=[RED, H("#b48a5a"), BLUE, TERRA, OCHRE, WOOD], body=SANDST,
                                liquid=[(disc(51, 50.8, 3.4), POOL), (rect(62.8, 49.2, 64.7, 58.6), POOL)],
                                paint=[(disc(51, 50.8, 7), STONE_LT), (rect(61, 47, 67, 61), STONE_LT)],
                                top_paint=[(disc(50.8, 15.2, 8), TURQ, 44), (disc(20.8, 15.3, 4), TURQ, 44), (disc(80.7, 15.3, 4), TURQ, 44), (disc(50.8, 86.2, 7), TURQ, 44)]),
    "desert_cistern": dict(furn=[SANDST], body=SANDST, paint=[(disc(25.2, 22.2, 14.6) & rect(5, 5, 32.8, 29.6), POOL)], liquid=[(rect(3.3, 43.6, 11.1, 46), POOL)],
                           top_paint=[(disc(25.2, 22.2, 14), TURQ, 46), (disc(44, 6, 6), GREEN, 18)]),
    "desert_city_gate": dict(body=ADOBE, cut_open=True, floor=None),
    "desert_courtyard_house": dict(furn=[TERRA, WOOD, H("#b48a5a"), RED], fire=[(15.5, 49.1, 1.5)], liquid=[(disc(41.3, 42.4, 1.9), POOL)],
                                   paint=[(disc(51.5, 69.5, 6), GREEN)], body=SANDST,
                                   top_paint=[(rect(29.5, 28, 54, 61) & disc(42, 42, 13), GREEN, 22), (disc(51.5, 69.5, 6), GREEN, 2.5)]),
    "desert_dovecote": dict(body=LIME, roof=LIME),
    "desert_dye_pits": dict(furn=[SANDST, TERRA], body=SANDST,
                            liquid=[(disc(x, y, 3.2), c) for (x, y), c in zip([(x, y) for y in (21.2, 31.1, 41.1) for x in (6.4, 16.3, 26.3, 36.2)],
                                                                              [RED, OCHRE, BLUE, PLUM, OCHRE, RED, LIME, BLUE, BLUE, PLUM, OCHRE, RED])],
                            paint=[(rect(46, 28.5, 76, 33.5), RED), (rect(46, 36, 76, 41), BLUE), (rect(46, 43.5, 76, 49), OCHRE)],
                            top_paint=[(rect(46, 28.5, 76, 33.5), RED, 3), (rect(46, 36, 76, 41), BLUE, 3), (rect(46, 43.5, 76, 49), OCHRE, 3)]),
    "desert_kasbah_tower": dict(top={"upper": ADOBE}),
    "desert_nomad_tent": dict(top={"cover": H("#8a5f4a")}, body=WOOD, room=rect(7, 10, 44, 37), floor=SANDST, fire=[(25.2, 43.9, 1.8)],
                              paint=[(rect(10.4, 14.4, 26.6, 29.7), RED), (rect(26.6, 12, 42, 21), PLUM), (rect(21.8, 21.2, 40.5, 34.8), BLUE)]),
    "desert_oasis_well": dict(cut_open=True, floor=None, wall=STONE_LT, furn=[STONE_LT], body=SANDST, roof=OCHRE,
                              liquid=[(rect(44.8, 17.9, 47.1, 32.7), POOL), (rect(18, 43.6, 32.8, 45.4), POOL)],
                              top_paint=[(rect(9, 8, 41, 39), H("#c9a24f"), 24), (disc(8.7, 9.7, 9), GREEN, 20), (disc(42.6, 8.7, 9.5), GREEN, 20), (disc(8, 40.5, 8.5), GREEN, 20)]),
    "desert_palace": dict(furn=[SANDST], body=SANDST, floor=H("#d9b98c"),
                          paint=[(rect(8, 36, 93, 72), GREEN), (rect(12, 50.5, 90, 57.5), LIME), (rect(41, 44.5, 60, 72), LIME), (rect(46, 38, 55, 46), LIME), (rect(33, 14, 69, 31), RED)],
                          liquid=[(rect(13.7, 52.4, 40.6, 55.5), POOL), (rect(60.7, 52.4, 88, 55.5), POOL), (rect(48.4, 63.3, 53.1, 70.3), POOL), (disc(50.6, 53.8, 3.2), POOL)],
                          top_paint=[(disc(x, y, 10.8), GREEN, 20) for x, y in ((27.3, 42.6), (27.3, 61.7), (74, 42.6), (74.6, 62.7))]
                          + [(disc(50.6, 18.9, 10.9), TURQ, 42), (disc(19.5, 32, 6), TURQ, 58), (disc(81.8, 32, 6), TURQ, 58)]),
    "desert_pottery": dict(furn=_POTS, body=TERRA),
    "desert_ruined_temple": dict(body=SANDST),
    "desert_temple": dict(furn=[SANDST], floor=H("#e6dcc0"), body=SANDST, liquid=[(disc(46, 57.8, 4.1), POOL)],
                          paint=[(rect(14, 26, 34, 33.5), RED), (rect(14, 33.5, 34, 41), BLUE), (rect(42, 26, 62, 33.5), BLUE), (rect(42, 33.5, 62, 41), RED)],
                          top_paint=[(disc(38, 24.8, 16.4), TURQ, 46), (disc(15.9, 13.8, 4.8), TURQ, 46), (disc(59.7, 13.8, 4.8), TURQ, 46), (disc(7.8, 67.6, 6.5), TURQ, 62)]),
    "desert_watchtower": dict(body=ADOBE),
    "desert_windcatcher": dict(furn=[WOOD, TERRA], paint=[(rect(20.5, 20.8, 36.7, 33), RED), (disc(7.8, 45.3, 6), GREEN)], body=ADOBE,
                               top_paint=[(disc(7.8, 45.3, 6), GREEN, 2.5)]),
}
