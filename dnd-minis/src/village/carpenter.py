"""Rustic Town Carpenter's Workshop (#154, set #146). Open-sided workshop under a removable shingle
lean-to roof on posts: a saw pit with a log on trestles and a two-man pit saw, a workbench with tools,
and stacked planks and squared timber. Builder returns {piece_name: Manifold} in assembled position
and is registered in buildings.BUILDINGS."""

from detailkit import rustmodel


def carpenter():
    """Open-sided carpenter's workshop. A board wall on a fieldstone plinth closes the back; the front
    and both ends stand open between corner posts with 45-degree knee braces, under a removable 45-degree
    shingle lean-to roof. The packed-earth floor holds a plank-lined saw pit with a ladder and a heap of
    sawdust, bridged by two trestles carrying a bark-covered log; a two-man pit saw stands upright in the
    kerf at the log's end. A joiner's bench with a leg vise and tools stands against the back wall under a
    tool rail, and a stickered stack of planks with squared beams beside it fills the east end.
    Two pieces: workshop and roof."""
    return rustmodel.pieces("rustic_carpenter")


CARPENTER = {
    "rustic_carpenter": ("Carpenter's Workshop", (2, 2), carpenter),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/carpenter.py",
#  "items": [
#   {"id": "village:rustic_carpenter", "name": "Carpenter's Workshop", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_carpenter.jpg", "function": "carpenter",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
