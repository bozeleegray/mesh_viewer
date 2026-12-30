"""River Trading Post (#1518), batch 7: outskirts, on the set kit `kits::river` in dnd-models/.

  river_shrine    River Spirit's Shrine (#1538, 1x1): an old boat set on its stern as the niche of a carved river spirit, with
                  offerings, a post of high-water marks and steps down to the water. A frog guards the coins.
  river_stockade  Stockade Gate and Walls (#1539, 3x1): straight wall, gate and outer corner, one square each, on the land side of
                  the post. The fire-step runs on at 47 mm over the gate and round the corner; the clips of the wharf join it.

The geometry is in dnd-models/src/models/. Builders return {piece_name: Manifold} in assembled position and are
registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def shrine():
    """River Spirit's Shrine (#1538), 1x1. One piece: shrine."""
    return rustmodel.pieces("river_shrine")


def stockade():
    """Stockade Gate and Walls (#1539), 3x1. Pieces: straight, gate, corner, clip, clip_2 (the same clip in the second joint)."""
    return rustmodel.pieces("river_stockade")


RIVER_OUTSKIRTS = {
    "river_shrine": ("River Spirit's Shrine", (1, 1), shrine),
    "river_stockade": ("Stockade Gate and Walls", (3, 1), stockade),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/river_outskirts.py",
#  "items": [
#   {"id": "village:river_shrine", "name": "River Spirit's Shrine", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "shrine",
#    "tags": {
#     "environment": ["grassland", "temple", "water"],
#     "set": ["river"]}},
#   {"id": "village:river_stockade", "name": "Stockade Gate and Walls", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "stockade",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}}
#  ]}
# ///
