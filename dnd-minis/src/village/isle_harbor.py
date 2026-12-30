"""Island Fortress (#1540), batch 3: harbor, on the set kits `kits::isle` and `kits::isle_yard` in dnd-models/.

  isle_galley_shed   Galley Shed (#1547, 4x2): two vaults side by side on a row of piers behind an arcade. The front one holds a war
                     galley with a ram on a slip that runs into the water, the rear one is the workshop. The roof lifts off, the
                     galley as well. Crabs man the benches, oars upright, under a coxswain in a kettle hat.
  isle_chain_tower   Harbor Chain Tower (#1548, 2x2): round tower whose great drum pays out a chain through the jaws of a sea beast
                     into the water. The room of the watch and the deck with the signal fire lift off. The washing of the watch
                     dries on the deck.
  isle_landing       Cliff Landing (#1549, 3x1): landing stage, a stair of deep treads cut into the rock, a niche for the guard and a
                     ledge from which steps lead down to the paving. The guard is away; a crab has his fishing line.
"""
from detailkit import rustmodel


def galley_shed():
    """Galley Shed (#1547), 4x2. Pieces: shed, roof, galley."""
    return rustmodel.pieces("isle_galley_shed")


def chain_tower():
    """Harbor Chain Tower (#1548), 2x2. Pieces: tower, watch, deck."""
    return rustmodel.pieces("isle_chain_tower")


def landing():
    """Cliff Landing (#1549), 3x1. Piece: landing."""
    return rustmodel.pieces("isle_landing")


galley_shed.open_view = (("roof",), ("roof", "galley"))
galley_shed.open_el = 60.0
chain_tower.open_view = (("deck",), ("deck", "watch"))
chain_tower.open_el = 60.0


ISLE_HARBOR = {
    "isle_galley_shed": ("Galley Shed", (4, 2), galley_shed),
    "isle_chain_tower": ("Harbor Chain Tower", (2, 2), chain_tower),
    "isle_landing": ("Cliff Landing", (3, 1), landing),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/isle_harbor.py",
#  "items": [
#   {"id": "village:isle_chain_tower", "name": "Harbor Chain Tower", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "chain_tower",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}},
#   {"id": "village:isle_galley_shed", "name": "Galley Shed", "kind": "building", "grid_w": 4, "grid_h": 2, "function": "galley_shed",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}},
#   {"id": "village:isle_landing", "name": "Cliff Landing", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "landing",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}}
#  ]}
# ///
