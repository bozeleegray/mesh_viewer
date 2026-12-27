"""Mountain Stone Town (#167): Stone Guard Tower (`mtn_guard_tower`, #175, 2x2).

A square ashlar tower in three stacked prints, so each level's floor lifts off with the storey
above it and figures can be placed on every level:

    ground   - a gravel plate with boulders and stepping flags up to the door. A 40 mm square tower
               on a battered plinth with 3.2 mm walls, corner quoins, an arched doorway 11 x 31 mm
               (stone jambs and arch ring, iron-strapped plank leaf standing open against the front
               wall) and through arrow slits (cross loops in dressed frames, splayed inside). Inside:
               a flagstone floor 33.6 mm square, a pole ladder up the back wall, barrels and a crate.
    level2   - the upper storey with its own plank floor. An open hatch sits over the ground-floor
               ladder with its lid flipped back. A string course carved with a chevron band runs
               round the foot. Inside: arrow slits on all four walls, a second ladder to the roof
               hatch, a spear rack with three spears, a round shield on the wall, barrels and a
               crate. At the top a machicolation gallery: corbels on 45-degree undersides carry a
               crenellated parapet 4 mm out from the wall, with small pointed arches between them
               and open drop holes behind the parapet between every pair of corbels.
    roof     - the roof platform, a 3 mm flagstone slab 40 x 40 mm that drops in inside the parapet
               (a 25 mm base stands on it with room to spare), with an open hatch and its lid, a
               heap of drop-stones and a cauldron on a fire ring. The open hatches come from the flat-roof kit (`vkit_flat.roof_hatch`, #138).

Each print locates on the one below with a lip on the wall tops (flush with the inner wall face,
45-degree outer flank) and a matching groove in the underside of the next piece, so every piece prints flat on its floor without supports.
Frame: front = -Y, z up; everything stays inside 50.8 x 50.8 mm.
"""
from detailkit import rustmodel


def guard_tower():
    """Stone Guard Tower (#175), 2x2. See the module docstring."""
    return rustmodel.pieces("mtn_guard_tower")


guard_tower.open_view = (("roof",), ("roof", "level2"))
guard_tower.open_el = 62.0

MTN_GUARD_TOWER = {
    "mtn_guard_tower": ("Stone Guard Tower", (2, 2), guard_tower),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_guard_tower.py",
#  "items": [
#   {"id": "village:mtn_guard_tower", "name": "Stone Guard Tower", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_guard_tower.jpg", "function": "guard_tower",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
