"""Royal Capital (#209): Grand Inn (`capital_grand_inn`, #229).

A high-class coaching inn, 3x2 squares (76.2 x 50.8 mm), three prints:

    ground - flagstone plate and the dressed-ashlar ground storey (quoins), 64 x 35.6 mm, 38 mm to
             the wall top. A columned porch over the arched double door carries the balcony: two
             free-standing columns and two wall pilasters under a slab with a 45-degree cove, a
             turned-baluster balustrade with newel posts and ball finials, and two entrance steps.
             Large mullioned windows either side of the door; a carved signboard (a tankard in
             relief inside a moulded border, both faces) on a scrolled iron bracket at the right
             corner. Inside, the common room: flagstones, a fireplace on the left wall, two long
             tables with benches and tankards, a bar counter with a foot rail and three casks on
             cradles behind it, and a straight stair along the back wall climbing to the upper floor.
    upper  - the removable upper floor: ashlar storey on a floor slab with a locating lip, a French
             door onto the balcony under a carved crest board, mullioned windows, a moulded string
             course and cornice. Inside, floorboards, a stairwell with a railing over the stair head,
             a partition between two guest rooms, a bed and chest in each, a writing table and stool.
    roof   - removable 45-degree slate gable roof with stone gables, three gabled dormers on the
             street slope and a chimney over the fireplace.

Frame: front = -Y, z up; everything inside 76.2 x 50.8 mm.
"""
from detailkit import rustmodel


def grand_inn():
    return rustmodel.pieces("capital_grand_inn")


grand_inn.open_view = (("roof",), ("upper", "roof"))
grand_inn.open_el = 60.0

CAPITAL_GRAND_INN = {
    "capital_grand_inn": ("Grand Inn", (3, 2), grand_inn),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_grand_inn.py",
#  "items": [
#   {"id": "village:capital_grand_inn", "name": "Grand Inn", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_grand_inn.jpg", "function": "grand_inn",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
