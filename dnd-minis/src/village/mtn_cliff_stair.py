"""Mountain Stone Town (#167): Cliff Stair and Landing (`mtn_cliff_stair`, #182).

A flight of steps cut into a rock face, 2x1 squares, one print laid along X:

    stair - a gravel strip at the foot of a craggy cliff (one SDF: stratified rock from
            `mtn_mine._crag`, skyline crags, a rough rock spur under the flight, scree at the foot).
            Seven dressed treads climb left to right out of the spur to a flagged landing at the
            right end. Behind the flight the cliff is cut back to a flat dressed face that follows
            the stair line, with diagonal pick marks; above it the rough rock stands back. On the
            landing a round-headed bench niche is cut into the face under a carved chevron lintel
            band, with a stone bench (slab seat on two carved legs). An iron chain handrail runs on
            stanchions along the open edge of the flight and the landing; an iron lantern hangs on
            a bracket at the head of the stair; a carved waymarker stone stands at the foot.

Modular joins: both end faces are flat at x = +-(G - 0.3). The rock-face profile shared with
other rock-face terrain pieces is: ground (gravel) top at ZG, a dressed face at y = YW, the backing
running to the back edge, the cliff crest at about ZT. The landing at ZL runs out of the right
end face so a ledge or cliff-top piece can continue it. Each end face carries two blind dowel
sockets (DOWEL_D x DOWEL_DEPTH) at y = YD, z = ZD_LO and ZD_HI, for 3 mm dowels or 3 x 3 mm
magnets, so neighbouring pieces line up.

Frame: front = -Y, x along the cliff, z up.
"""
from detailkit import rustmodel
from village.vkit import G
from village.vkit_terrain import engrave_key


# ------------------------------------------------------------------ builder
def cliff_stair():
    """Cliff Stair and Landing (#182), 2x1. See the module docstring."""
    pieces = rustmodel.pieces("mtn_cliff_stair")
    pieces["stair"] = engrave_key(pieces["stair"], "mtn_cliff_stair", 2 * G, G)
    return pieces


MTN_CLIFF_STAIR = {
    "mtn_cliff_stair": ("Cliff Stair and Landing", (2, 1), cliff_stair),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_cliff_stair.py",
#  "items": [
#   {"id": "village:mtn_cliff_stair", "name": "Cliff Stair and Landing", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/mtn_cliff_stair.jpg", "function": "cliff_stair",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
