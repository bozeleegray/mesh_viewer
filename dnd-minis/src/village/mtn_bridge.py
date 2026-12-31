"""Mountain Stone Town (#167): Stone Arch Bridge (`mtn_stone_bridge`, #173).

A single-arch dressed-stone bridge over a chasm, 3x1 squares, laid along X. One print:

    bridge - two craggy rock outcrops (one under each end, falling steeply into the chasm) carrying
             ashlar end abutments; a segmental arch of radial voussoirs with a proud, carved
             keystone springs from them, its soffit jointed in staggered barrel courses. Ashlar
             spandrels rise to a projecting string course carved with a chevron band; above it a
             flagstone deck runs between two parapets with weep holes at deck level, capped with
             jointed, weathered coping, and ends in four terminal piers with pyramid caps.

The deck is flat and level with the top of the outcrops' cliff edges in a chasm layout, so it butts
against rock-face or cliff-top pieces at each end. Frame: front = -Y, x along the bridge, z up.
Everything stays inside the 76.2 x 25.4 mm footprint.

Detail pass (#2762): the troll of the bridge hides under the arch with a finger on his lips. Two billy goats
search the parapets for him, and the kid has already found him: it eats the end of his tail.
"""
from detailkit import rustmodel


# ------------------------------------------------------------------ builder
def stone_bridge():
    """Stone Arch Bridge (#173), 3x1. See the module docstring."""
    return rustmodel.pieces("mtn_stone_bridge")


MTN_BRIDGE = {
    "mtn_stone_bridge": ("Stone Arch Bridge", (3, 1), stone_bridge),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_bridge.py",
#  "items": [
#   {"id": "village:mtn_stone_bridge", "name": "Stone Arch Bridge", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "stone_bridge",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
