"""Ethereal Mist Village (#1496), batch 1: homes, on the set kits `kits::eth` and `kits::eth_house` in dnd-models/.

  eth_mist_cottage   Mist Cottage (#1497, 2x2): a slate-roofed cottage on three columns of mist, one corner fading away.
  eth_veil_house     Veil-Weaver's House (#1498, 2x2): an eight-sided house under a spire, veils draped over its porch,
                     and a loom that draws threads out of a basin of mist.
  eth_fading_manor   Fading Manor (#1499, 3x3): a grand house whose east wing is half gone, with a stair into nowhere.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def mist_cottage():
    """Mist Cottage (#1497), 2x2. Pieces: cottage, roof."""
    return rustmodel.pieces("eth_mist_cottage")


mist_cottage.open_view = (("roof",),)


def veil_house():
    """Veil-Weaver's House (#1498), 2x2. Pieces: house, roof."""
    return rustmodel.pieces("eth_veil_house")


veil_house.open_view = (("roof",),)


def fading_manor():
    """Fading Manor (#1499), 3x3. Pieces: manor, upper, roof."""
    return rustmodel.pieces("eth_fading_manor")


fading_manor.open_view = (("roof",), ("upper", "roof"))


ETH_HOMES = {
    "eth_mist_cottage": ("Mist Cottage", (2, 2), mist_cottage),
    "eth_veil_house": ("Veil-Weaver's House", (2, 2), veil_house),
    "eth_fading_manor": ("Fading Manor", (3, 3), fading_manor),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/eth_homes.py",
#  "items": [
#   {"id": "village:eth_fading_manor", "name": "Fading Manor", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/eth_fading_manor.jpg", "function": "fading_manor",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}},
#   {"id": "village:eth_mist_cottage", "name": "Mist Cottage", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/eth_mist_cottage.jpg", "function": "mist_cottage",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}},
#   {"id": "village:eth_veil_house", "name": "Veil-Weaver's House", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/eth_veil_house.jpg", "function": "veil_house",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}}
#  ]}
# ///
