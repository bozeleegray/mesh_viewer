"""Royal Capital (#209): Market Hall (`capital_market_hall`, #224).

A covered market raised on arches, 3x2 squares, three prints:

    arcade  - flagstone plate; a dressed-ashlar arcade 70 x 40 mm, 28 mm high: four round arches
              (13 mm wide, 24.5 mm to the crown) on each long face and two on each end, voussoir
              rings and keystones, columns with bases and capitals inside; under it four market stalls (trestle
              counters with produce, crates and barrels). A locating rail runs round the top.
    hall    - the enclosed upper hall (removable): a 3.4 mm floor with a groove over the arcade's
              rail, stone walls 20 mm high with arched windows along both long sides and the
              east end.
    roof    - removable slate gable roof with stone gables; the east gable carries the clock: a
              ringed dial with twelve hour marks and two hands.

Frame: front = -Y, z up; everything inside 76.2 x 50.8 mm.
"""
from detailkit import rustmodel


def market_hall():
    return rustmodel.pieces("capital_market_hall")


market_hall.open_view = (("roof",), ("roof", "hall"))
market_hall.open_el = 58.0

CAPITAL_MARKET_HALL = {
    "capital_market_hall": ("Market Hall", (3, 2), market_hall),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_market_hall.py",
#  "items": [
#   {"id": "village:capital_market_hall", "name": "Market Hall", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_market_hall.jpg", "function": "market_hall",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
