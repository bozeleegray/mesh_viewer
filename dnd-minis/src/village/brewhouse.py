"""Rustic Town Brewhouse (#165, set #146). A 2x2 village brewhouse: a half-timber brewing hall on a fieldstone
plinth with a wide pair of open plank doors in the front wall, beside a fieldstone malt kiln with a pyramidal
shingle roof, a louvred cowl, a fire arch and a perforated drying floor. In the hall stand a brick furnace
carrying a copper kettle with a flue into the back wall, an open mash tun with a paddle, a cooling tray on
legs and two barrels; in the yard stand barrels, a pyramid of lying barrels on chocks and a small cask, and
an ale-stake sign (a leafy bush on a pole above a hanging tankard board) projects from the front wall. Detail
pass (#1737): grain sacks, split firewood, a wall shelf with tankards and a jug, a hop pole with hop bunches, a malt
shovel and mash rake, wort in the cooling tray, a fire in the kiln arch, and a yard bench, spent-grain tub and sack. The
hall carries a removable thatch gable roof. Builder returns {piece_name: Manifold} in assembled position and
is registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def brewhouse():
    """Brewhouse, 2x2. Half-timber hall (29 x 34 mm) with wide open front doors, a fieldstone malt kiln with a
    fixed pyramidal roof and louvred cowl on its east side, and barrels and an ale-stake sign in the yard.
    Two pieces: house and removable thatch roof."""
    return rustmodel.pieces("rustic_brewhouse")


brewhouse.open_view = (("roof",),)


BREWHOUSE = {
    "rustic_brewhouse": ("Brewhouse", (2, 2), brewhouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/brewhouse.py",
#  "items": [
#   {"id": "village:rustic_brewhouse", "name": "Brewhouse", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_brewhouse.jpg", "function": "brewhouse",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
