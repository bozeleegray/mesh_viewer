"""Ethereal Mist Village (#1496), batch 2: spires.

  eth_beacon   Wayfinder Beacon (#1503, 1x1): a tall crystal held by a stone claw on a plinth ringed with direction marks, three
               star lanterns on brackets round it, mist curling round its foot.

The geometry is in dnd-models/src/models/. Builders return {piece_name: Manifold} in assembled position and are
registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def beacon():
    """Wayfinder Beacon (#1503), 1x1. One piece."""
    return rustmodel.pieces("eth_beacon")


ETH_SPIRES = {
    "eth_beacon": ("Wayfinder Beacon", (1, 1), beacon),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/eth_spires.py",
#  "items": [
#   {"id": "village:eth_beacon", "name": "Wayfinder Beacon", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/eth_beacon.jpg", "function": "beacon",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}}
#  ]}
# ///
