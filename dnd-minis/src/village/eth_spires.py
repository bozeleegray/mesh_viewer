"""Ethereal Mist Village (#1496), batch 2: spires.

  eth_beacon   Wayfinder Beacon (#1503, 1x1): a tall crystal held by a stone claw on a plinth ringed with direction marks, three
               star lanterns on brackets round it, mist curling round its foot.
  eth_bell_tower   Silent Bell Tower (#1502, 1x1): an open belfry on four piers over a marked base; mist hangs in the bell in
               place of a clapper and spills down the front; separate slate spire. The gnome who rings it hears
               nothing, a bat hears too much, and the ghost of a child is about to slide down the mist.
  eth_star_spire   Stargazer's Spire (#1500, 2x2): a twisted eight-sided shaft on a flare of mist, a curved stair to its door;
               a lift-off gallery with an armillary sphere, and an open crown of crystals over it.

The geometry is in dnd-models/src/models/. Builders return {piece_name: Manifold} in assembled position and are
registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def beacon():
    """Wayfinder Beacon (#1503), 1x1. One piece."""
    return rustmodel.pieces("eth_beacon")


def bell_tower():
    """Silent Bell Tower (#1502), 1x1. Pieces: tower, spire."""
    return rustmodel.pieces("eth_bell_tower")


bell_tower.open_view = (("spire",),)


def star_spire():
    """Stargazer's Spire (#1500), 2x2. Pieces: tower, gallery, crown."""
    return rustmodel.pieces("eth_star_spire")


star_spire.open_view = (("crown",), ("crown", "gallery"))


ETH_SPIRES = {
    "eth_beacon": ("Wayfinder Beacon", (1, 1), beacon),
    "eth_bell_tower": ("Silent Bell Tower", (1, 1), bell_tower),
    "eth_star_spire": ("Stargazer's Spire", (2, 2), star_spire),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/eth_spires.py",
#  "items": [
#   {"id": "village:eth_beacon", "name": "Wayfinder Beacon", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "beacon",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}},
#   {"id": "village:eth_bell_tower", "name": "Silent Bell Tower", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "bell_tower",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}},
#   {"id": "village:eth_star_spire", "name": "Stargazer's Spire", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "star_spire",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}}
#  ]}
# ///
