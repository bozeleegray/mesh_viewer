"""Ethereal Mist Village (#1496), batch 6: crossings.

  eth_mist_bridge   Mist Bridge (#1513, 3x1): two flights of stone steps whose upper courses break up toward a span of mist
               16 mm above the table; star-topped newel posts, railings of stone and of twisted mist, 20 mm of deck between
               them. A socket in each landing (kits::village_join) takes the clip that joins it to the next bridge.

The geometry is in dnd-models/src/models/. Builders return {piece_name: Manifold} in assembled position and are
registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def mist_bridge():
    """Mist Bridge (#1513), 3x1. Pieces: bridge, clip."""
    return rustmodel.pieces("eth_mist_bridge")


ETH_CROSSINGS = {
    "eth_mist_bridge": ("Mist Bridge", (3, 1), mist_bridge),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/eth_crossings.py",
#  "items": [
#   {"id": "village:eth_mist_bridge", "name": "Mist Bridge", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "mist_bridge",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}}
#  ]}
# ///
