"""Feywild Court (#1582), batch 7: the wilds, on the set kits `kits::fey` and `kits::fey_garden` in dnd-models/.

  fey_leaf_bridge   Leaf Bridge (#1601, 3x1): overlapping giant leaves across a stream, their veins as ribs underneath, railings of
                    curling tendrils; dog-bone joints at both ends with a clip.
  fey_hedge_maze    Hedge Maze (#1602, 3x3): four rooms round a fountain with six gaps of the same length and three hedges on pegs
                    that fit into any of them; clipped beasts on the corners.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def leaf_bridge():
    """Leaf Bridge (#1601), 3x1. Pieces: bridge, clip."""
    return rustmodel.pieces("fey_leaf_bridge")


def hedge_maze():
    """Hedge Maze (#1602), 3x3. Pieces: maze, hedge_1, hedge_2, hedge_3."""
    return rustmodel.pieces("fey_hedge_maze")


hedge_maze.open_view = (("hedge_1", "hedge_2", "hedge_3"),)


FEY_WILDS = {
    "fey_leaf_bridge": ("Leaf Bridge", (3, 1), leaf_bridge),
    "fey_hedge_maze": ("Hedge Maze", (3, 3), hedge_maze),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/fey_wilds.py",
#  "items": [
#   {"id": "village:fey_hedge_maze", "name": "Hedge Maze", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "hedge_maze",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}},
#   {"id": "village:fey_leaf_bridge", "name": "Leaf Bridge", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "leaf_bridge",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}}
#  ]}
# ///
