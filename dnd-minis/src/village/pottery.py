"""Rustic Town Pottery and Kiln (#162, set #146). A potter's open-sided shed beside a brick bottle kiln.
The shed has half-timber west and back walls on a fieldstone plinth; its front and east (kiln) sides stand
open under a front beam and an east wall plate carried on a corner post. Its 50-degree thatched gable
roof lifts off. Inside the shed are a kick wheel with a pot on its head, a plank rack of drying pots
along the back wall and a wedging bench with clay. The bottle kiln stands on a stone plinth ring and has
iron bands round its shoulder, an arched firing door with its iron door swung open on the coals, two
small fire mouths, a log pile and finished storage jars. Builder returns {piece_name: Manifold} in
assembled position and is registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def pottery():
    """Pottery and kiln, 2x2. The shed (west half) has half-timber west and back walls on a fieldstone
    plinth, an open front and an open east side toward the kiln under a front beam and wall plate on a
    corner post with knee braces, and a removable 50-degree thatched gable roof with its ridge running
    front to back. The bottle kiln stands in the east half. Two pieces: pottery (base, shed and kiln)
    and roof."""
    return rustmodel.pieces("rustic_pottery")


pottery.open_view = (("roof",),)


POTTERY = {
    "rustic_pottery": ("Pottery and Kiln", (2, 2), pottery),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/pottery.py",
#  "items": [
#   {"id": "village:rustic_pottery", "name": "Pottery and Kiln", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_pottery.jpg", "function": "pottery",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
