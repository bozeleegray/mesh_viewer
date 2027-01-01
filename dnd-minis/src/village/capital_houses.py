"""Royal Capital (#209): Grand Townhouse (`capital_townhouse`, #214) and Row-House Terrace
(`capital_row_houses`, #215).

`capital_townhouse` (2x2, 50.8 x 50.8 mm) - four prints:
    ground  - a flagstone plate and the ashlar ground storey (quoins), the shop: a 16 mm shop
              window with mullion and transom, a stone lintel, a painted fascia board above, a
              stall board on 45-degree brackets set out with crates and a bolt of cloth, an
              arched door with a voussoir ring and a plank leaf standing open inward, and a hanging
              sign (coin emblem) on an iron bracket. Inside: flagstones, a counter with scales, a
              till box and a ledger, three shelves on 45-degree cleats with jars, two barrels, a
              stack of cloth bolts, and a ladder up to a trap hatch in the first-storey floor.
    first   - the removable first storey, jettied 2 mm out over the street on joist-end corbels:
              timber framing with plaster panels on a floor slab with a locating lip, a canted
              oriel bay window (leaded panes, 45-degree corbel under it, lead roof on top),
              shuttered windows, floorboards, a table and two stools, the trap hatch (curb, open
              lid) and a dresser with a plate rack.
    second  - the removable second storey, jettied another 2 mm; shuttered windows, floorboards,
              a bed, a chest, a washstand with basin and jug, and a wardrobe.
    roof    - the removable slate gable roof, gable to the street (timber gable with a shuttered
              window), a gabled dormer on each side slope and a chimney; lip into the second storey.

`capital_row_houses` (3x1, 76.2 x 25.4 mm) - seven prints:
    base    - a cobbled plate and the ground storeys of three narrow houses (party walls between),
              each with a raised floor, a hearth, a table with stools, a shelf of jars, a door leaf
              standing open inward and its own front: A dressed ashlar with an
              arched door and a window; B banded rustication with a square-headed door and a
              window; C ashlar with a door between two engaged columns under a coved entablature.
              Each door has a three-step stoop with railings, newel posts and ball finials.
              Pilaster strips divide the fronts; downpipes run up the back at the party walls.
    upper_a, upper_b, upper_c
            - the removable upper storeys (lip, floorboards, a bed, a chest, a side table with
              a candle, a stool), each a different height:
              A ashlar with two dressed windows, B smooth stucco with pedimented windows and a
              string course, C ashlar with an arcade of three round-arched windows; cornices;
              downpipes with hopper heads on A and C.
    roof_a  - crow-stepped front gable (ashlar steps, oculus) over a slate gable roof.
    roof_b  - plain stucco front gable with a round window and a ball finial, slate roof.
    roof_c  - side-gabled slate roof behind a balustraded parapet, with a gabled dormer; the
              stone gable end rises over roof B. Rooflines step: A 89 mm, B 80 mm, C 88 mm.
              Each roof carries a brick chimney above its house's hearth.

Frame: x across, y deep (front -Y), z up, mm; everything stays inside its footprint box."""

from detailkit import rustmodel


def townhouse():
    """Grand Townhouse (#214), 2x2. See the module docstring."""
    return rustmodel.pieces("capital_townhouse")


townhouse.open_view = (("second", "roof"), ("first", "second", "roof"))   # first storey and shop (the sheet holds two pairs)
townhouse.open_el = 60.0


def row_houses():
    """Row-House Terrace (#215), 3x1. See the module docstring."""
    return rustmodel.pieces("capital_row_houses")


row_houses.open_view = (("roof_a", "roof_b", "roof_c"),
                        ("upper_a", "upper_b", "upper_c", "roof_a", "roof_b", "roof_c"))
row_houses.open_el = 60.0

CAPITAL_HOUSES = {
    "capital_townhouse": ("Grand Townhouse", (2, 2), townhouse),
    "capital_row_houses": ("Row-House Terrace", (3, 1), row_houses),
}

# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_houses.py",
#  "items": [
#   {"id": "village:capital_row_houses", "name": "Row-House Terrace", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "row_houses",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}},
#   {"id": "village:capital_townhouse", "name": "Grand Townhouse", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "townhouse",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
