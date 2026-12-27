"""Mujina, Small, 25 mm base: the shape-shifting badger of Japanese folklore, a trickster that takes human form to
fool travellers, most famously as the faceless person (noppera-bo) of Lafcadio Hearn's tale on the Kii-no-kuni slope.
Here the badger is caught mid-transformation on a dark road by a moat wall: a squat badger standing upright in a
merchant's kimono and straw hat, half its face still a stripy badger muzzle and half already a smooth, blank, egg-like
face, a paper lantern in one paw, its bushy tail poking out from under the kimono hem.

Built directly as one signed-distance field in the 25 mm frame: a stone moat-wall segment and a willow stump; the
mujina standing upright: stubby legs with claws, a kimono with an obi and wide sleeves, a bushy striped tail
poking out behind, short arms (one holding a lantern on a short pole); a head split down the middle - badger snout
with eye mask stripes on one side, a blank smooth face on the other - under a wide straw hat.

Base (cobblestone): a night road by a moat.

Detail pass (#1986): the straw hat is tipped back 32 degrees (front brim lifted) so the split face reads from the
front; the raised left arm now goes up at the side, the paw clasping the brim's edge clear of the face; the
block-pattern moat wall is replaced by a moat edge (a kerb of rough rounded stones before still water with ripple
rings) and a weeping willow on the bank whose arching boughs trail long shoots, some down into the water; combed
fur on the tail, the badger half and back of the head and the legs (the blank half stays smooth); a hishi
diamond-lattice pattern with a dot in each diamond on the kimono, crossed lapels and collar left plain, and an obi
knot at the back. FDM: the whole field is grown 0.2 mm and the voxel is 0.075 mm.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Mujina", "diam": 25.0, "size": "S", "height": 12.0, "color": (120, 110, 95)}
TAGS = {"category": "monster", "race": "mujina", "creature_type": "fey", "role": "shape-shifter",
        "weapons": [], "gear": ["lantern", "straw hat", "obi"], "armor": "none",
        "features": ["badger", "half faceless", "kimono", "transformation", "fur", "kimono pattern", "moat", "water", "willow tree"],
        "pose": "standing upright mid-transformation, lantern in paw"}
INFO = {}


def build():
    return rustmodel.build("mujina", INFO)  # dnd-models/src/models/mujina.rs


def measure_height(m):
    """Top of its straw hat above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mujina.py",
#  "items": [
#   {"id": "detail:mujina", "name": "Mujina", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 12.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["badger", "fur", "half faceless", "kimono", "kimono pattern", "moat", "transformation", "water", "willow tree"],
#     "gear": ["lantern", "obi", "straw hat"],
#     "origin": ["japanese"],
#     "pose": ["standing upright mid-transformation, lantern in paw"],
#     "race": ["mujina"],
#     "role": ["shape-shifter"]}}
#  ]}
# ///
