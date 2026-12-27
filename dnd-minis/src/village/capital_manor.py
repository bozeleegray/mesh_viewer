"""Royal Capital (#209): Noble's Manor (`capital_manor`, #221).

A manor house behind a walled formal garden, 3x3 squares (76.2 x 76.2 mm), three prints:

    ground - flagstone plate. At the back, the dressed-ashlar ground storey of the manor (60 x 28 mm,
             39 mm, quoins) with a symmetrical front: a central arched doorway between engaged
             columns under a coved entablature, three entrance steps, and two tall windows each
             side. Inside: an entrance hall with a stair climbing the back wall, partition walls
             with doorways, a dining room (table, six chairs, sideboard, fireplace) on the left and a
             drawing room (settee, low table, fireplace, bookshelves) on the right. In front, the
             walled formal garden: a dressed-stone wall with chamfered coping round three sides,
             a gate between capped piers with ball finials under a wrought-iron arch, gravel walks
             in a cross, four box-hedged parterre beds with topiary cones and balls, and at the
             crossing a fountain: an octagonal basin with water ripples, a pedestal bowl and a
             spray finial. Two stone benches face the fountain.
    upper  - the removable upper storey: ashlar on a floor slab and locating lip, a string course
             and cornice, matching windows over the ground ones and a balconette under the centre
             window. Inside: floorboards, a stairwell with a railing, the master bedchamber
             (four-poster bed, chest, wardrobe) and a second bedchamber (bed, chest, writing table).
    roof   - removable 45-degree slate gable roof with stone gables, three gabled dormers on the
             front slope and two on the back, and a chimney stack with four flues at each end.

Frame: front = -Y, z up; everything inside 76.2 x 76.2 mm.
"""
from detailkit import rustmodel


def manor():
    return rustmodel.pieces("capital_manor")


manor.open_view = (("roof",), ("upper", "roof"))
manor.open_el = 60.0

CAPITAL_MANOR = {
    "capital_manor": ("Noble's Manor", (3, 3), manor),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_manor.py",
#  "items": [
#   {"id": "village:capital_manor", "name": "Noble's Manor", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/capital_manor.jpg", "function": "manor",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
