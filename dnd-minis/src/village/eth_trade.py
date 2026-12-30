"""Ethereal Mist Village (#1496), batch 4: trade, on the set kits `kits::eth` and `kits::eth_house` in dnd-models/.

  eth_inn   Dreamers' Inn (#1509, 3x2): a porch of five pointed arches hung with lanterns, a common room with a bar, and
            curtained sleeping alcoves upstairs; one end of the roof ridge breaks into drifting shards.

  eth_night_market   Night Market (#1507, 3x2): stalls for bottled dreams, masks and star charts under three kinds of veil along
                     a level aisle; the last stall is fading.

  eth_memory_shop    Memory Seller's Shop (#1508, 2x2): shelves of memory jars, a counter with scales and ledger, a bay window
                     and a chimney of mist.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def inn():
    """Dreamers' Inn (#1509), 3x2. Pieces: inn, upper, roof."""
    return rustmodel.pieces("eth_inn")


inn.open_view = (("roof",), ("upper", "roof"))


def night_market():
    """Night Market (#1507), 3x2. One piece."""
    return rustmodel.pieces("eth_night_market")


night_market.open_view = ((),)              # nothing lifts off: two high views over the stalls


def memory_shop():
    """Memory Seller's Shop (#1508), 2x2. Pieces: shop, roof."""
    return rustmodel.pieces("eth_memory_shop")


memory_shop.open_view = (("roof",),)


ETH_TRADE = {
    "eth_inn": ("Dreamers' Inn", (3, 2), inn),
    "eth_night_market": ("Night Market", (3, 2), night_market),
    "eth_memory_shop": ("Memory Seller's Shop", (2, 2), memory_shop),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/eth_trade.py",
#  "items": [
#   {"id": "village:eth_inn", "name": "Dreamers' Inn", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "inn",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}},
#   {"id": "village:eth_memory_shop", "name": "Memory Seller's Shop", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "memory_shop",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}},
#   {"id": "village:eth_night_market", "name": "Night Market", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "night_market",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}}
#  ]}
# ///
