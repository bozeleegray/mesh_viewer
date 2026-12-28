"""Mountain Stone Town Beacon Tower (#181, set #167): a squat dry-stone signal-fire tower.
Builder returns {piece_name: Manifold} in assembled position and is registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def beacon():
    """Square dry-stone signal tower, 1x1. A 19 mm shaft with big corner quoins rises from a rocky
    plate (gravel and low boulders) to a 25 mm square flagstone platform (a 25 mm base stands on it)
    on a corbel table of individual stepped corbel stones. A stout iron pole set in a dry-stone
    corner pier carries a fire basket of crossed logs on a bracket arm, high enough to clear a
    figure. A wooden ladder runs up the front face through a notch in the corbel table; a plank
    store door in the back face; split logs stacked at the foot. Two pieces: the tower, and an
    optional flame (lit variant) that is glued onto the kindling in the basket."""
    return rustmodel.pieces("mtn_beacon")


MTN_BEACON = {
    "mtn_beacon": ("Beacon Tower", (1, 1), beacon),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_beacon.py",
#  "items": [
#   {"id": "village:mtn_beacon", "name": "Beacon Tower", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "beacon",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
