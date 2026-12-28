"""Ethereal Mist Village (#1496), batch 3: sacred places, on the set kits `kits::eth` and `kits::eth_house` in dnd-models/.

  eth_spirit_well   Spirit Well (#1505, 2x2): a broad star-traced rim round a shaft that opens on another sky; three spirits
                    climb out of it on a column of mist under an arch of crystal.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def spirit_well():
    """Spirit Well (#1505), 2x2. One piece."""
    return rustmodel.pieces("eth_spirit_well")


spirit_well.open_view = ((),)               # nothing lifts off: two high views into the well


ETH_SACRED = {
    "eth_spirit_well": ("Spirit Well", (2, 2), spirit_well),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/eth_sacred.py",
#  "items": [
#   {"id": "village:eth_spirit_well", "name": "Spirit Well", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/eth_spirit_well.jpg", "function": "spirit_well",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}}
#  ]}
# ///
