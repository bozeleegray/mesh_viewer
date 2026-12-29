"""Ethereal Mist Village (#1496), batch 4: trade, on the set kits `kits::eth` and `kits::eth_house` in dnd-models/.

  eth_inn   Dreamers' Inn (#1509, 3x2): a porch of five pointed arches hung with lanterns, a common room with a bar, and
            curtained sleeping alcoves upstairs; one end of the roof ridge breaks into drifting shards.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def inn():
    """Dreamers' Inn (#1509), 3x2. Pieces: inn, upper, roof."""
    return rustmodel.pieces("eth_inn")


inn.open_view = (("roof",), ("upper", "roof"))


ETH_TRADE = {
    "eth_inn": ("Dreamers' Inn", (3, 2), inn),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/eth_trade.py",
#  "items": [
#   {"id": "village:eth_inn", "name": "Dreamers' Inn", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "inn",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}}
#  ]}
# ///
