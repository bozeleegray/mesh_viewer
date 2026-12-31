"""Mountain Stone Town (#167): Ancestral Tomb Entrance (`mtn_tomb`, #186).

A rock-cut tomb front on a 2x2 footprint: a dressed, recessed facade in the mountain with a
carved door frame, a sunk-roundel frieze and a stepped cornice, two guardian statues in niches
either side of the door, a flagged passage with a sun-disc relief on its back wall, and a flagstone
path from the threshold to the front edge with a clay bowl and a candle stub. Two prints:

    tomb - gravel plate, rock face, facade, frame, frieze, niches, statues, passage and path
    door - the loose sealed stone door that seats in the opening (hidden in the open preview)

Frame: front = -Y, x across the facade, z up. The dressed facade stands at y = 2.

Detail pass (#2787): the ancestor went out for his offerings in nightshirt and nightcap, and the door fell shut. The
skeleton has tipped out the basket, stands on it on tiptoe with his candle and stretches for the key, but a jackdaw on the
hood of the right guardian holds it a finger's breadth too high. Its nest, with two chicks and a ring and a spoon from the
tomb, is on the hood of the left one. A loaf and three apples lie on the ground.
"""
from detailkit import rustmodel


# ------------------------------------------------------------------ builder
def mtn_tomb():
    """Ancestral Tomb Entrance (#186), 2x2. See the module docstring."""
    return rustmodel.pieces("mtn_tomb")


mtn_tomb.open_view = (("door",),)

MTN_TOMB = {
    "mtn_tomb": ("Ancestral Tomb Entrance", (2, 2), mtn_tomb),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_tomb.py",
#  "items": [
#   {"id": "village:mtn_tomb", "name": "Ancestral Tomb Entrance", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "mtn_tomb",
#    "tags": {
#     "environment": ["mountain", "tomb"],
#     "set": ["mountain"]}}
#  ]}
# ///
