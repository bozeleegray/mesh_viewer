"""Ethereal Mist Village (#1496), batch 3: sacred places, on the set kits `kits::eth` and `kits::eth_house` in dnd-models/.

  eth_spirit_well   Spirit Well (#1505, 2x2): a broad star-traced rim round a shaft that opens on another sky; three spirits
                    climb out of it on a column of mist under an arch of crystal.

  eth_dream_temple  Temple of Dreams (#1504, 3x3): an eight-sided temple with six sleeping niches in its thick wall, a moon on a
                    stalk of mist over the basin, and a ring of pointed arches under a pierced dome that is open at the top.

  eth_ancestor_garden  Ancestors' Garden (#1506, 2x2): five memorial crystals round a paved circle, two quiet spirits, a curved
                       bench and a garden wall that fades away at the back. A third spirit has caught a goblin who
                       came for the offerings and holds him by the ear.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def spirit_well():
    """Spirit Well (#1505), 2x2. One piece."""
    return rustmodel.pieces("eth_spirit_well")


spirit_well.open_view = ((),)               # nothing lifts off: two high views into the well


def dream_temple():
    """Temple of Dreams (#1504), 3x3. Pieces: temple, dome."""
    return rustmodel.pieces("eth_dream_temple")


dream_temple.open_view = (("dome",),)


def ancestor_garden():
    """Ancestors' Garden (#1506), 2x2. One piece."""
    return rustmodel.pieces("eth_ancestor_garden")


ancestor_garden.open_view = ((),)           # nothing lifts off: two high views over the wall


ETH_SACRED = {
    "eth_spirit_well": ("Spirit Well", (2, 2), spirit_well),
    "eth_dream_temple": ("Temple of Dreams", (3, 3), dream_temple),
    "eth_ancestor_garden": ("Ancestors' Garden", (2, 2), ancestor_garden),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/eth_sacred.py",
#  "items": [
#   {"id": "village:eth_ancestor_garden", "name": "Ancestors' Garden", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "ancestor_garden",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}},
#   {"id": "village:eth_dream_temple", "name": "Temple of Dreams", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "dream_temple",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane", "temple"],
#     "set": ["ethereal"]}},
#   {"id": "village:eth_spirit_well", "name": "Spirit Well", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "spirit_well",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}}
#  ]}
# ///
