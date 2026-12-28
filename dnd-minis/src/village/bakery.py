"""Rustic Town Bakery (#152, set #146). Bakehouse with a domed bread oven built out from the back wall.
Builder returns {piece_name: Manifold} in assembled position and is registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def bakery():
    """Half-timber bakehouse on a fieldstone plinth. A domed clay oven on a stone base is built out from
    the back wall, with its own small stone chimney rising clear of the roof's back eave; the oven mouth
    opens into the room over a stone apron. The street front has a serving hatch with shutters folded
    open and a counter shelf (loaves on it) and a hanging sign with a loaf emblem. The door is in the
    east end wall. Inside: a kneading table, flour sacks and bin, a bread rack, bread baskets, a peel and an
    oven rake. Two pieces: walls (with the oven) and a removable thatched roof."""
    return rustmodel.pieces("rustic_bakery")


bakery.open_view = (("roof",),)
bakery.open_el = 72.0


BAKERY = {
    "rustic_bakery": ("Bakery", (2, 2), bakery),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/bakery.py",
#  "items": [
#   {"id": "village:rustic_bakery", "name": "Bakery", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_bakery.jpg", "function": "bakery",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
