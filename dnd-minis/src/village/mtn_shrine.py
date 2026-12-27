"""Mountain Stone Town (#167): Mountain Shrine (#176), key `mtn_shrine`.

A carved stone shrine on a 2x2 footprint. The cella stands at the back of the square with its
gable to the front; a paved forecourt in front holds two braziers on carved plinths either side of
the door. Two prints: `walls` (forecourt, cella walls, interior) and `roof` (45-degree stone-slab
roof with dry-stone gables, ridge stones and a carved sun disc in the front gable).

Builders return {piece_name: Manifold} in assembled position (vkit conventions: mm, Z up, front -Y).
"""
from detailkit import rustmodel


# ------------------------------------------------------------------ builder
def shrine():
    """Mountain Shrine (#176), 2x2: dry-stone cella with a carved door (rune-carved posts with
    capitals, chevron lintel with a roundel), carved band course, slit windows; inside an arched
    statue niche with a hooded guardian, an altar with an offering bowl and candles, side benches;
    a paved forecourt with two braziers on carved plinths. Removable 45-degree stone-slab roof."""
    return rustmodel.pieces("mtn_shrine")


shrine.open_view = (("roof",),)

SHRINE = {
    "mtn_shrine": ("Mountain Shrine", (2, 2), shrine),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_shrine.py",
#  "items": [
#   {"id": "village:mtn_shrine", "name": "Mountain Shrine", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_shrine.jpg", "function": "shrine",
#    "tags": {
#     "environment": ["mountain", "temple"],
#     "set": ["mountain"]}}
#  ]}
# ///
