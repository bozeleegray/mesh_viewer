"""Feywild Court (#1582), batch 1: homes, on the set kit `kits::fey` in dnd-models/.

  fey_teapot_house   Teapot House (#1584, 2x2): a house in a giant cracked teapot on its saucer. The lid lifts off, the spout is
                     the chimney, a flowering vine laces the crack; in the garden a dormouse sleeps in a cup on the tea table.
  fey_bellflower_cottage  Bellflower Cottage (#1583, 2x2): a round cottage whose lift-off roof is a hanging bellflower; a bent
                     stalk carries its lantern; inside a leaf bed and a nutshell cradle with a sleeping bumblebee.
  fey_acorn_row      Sprites' Acorn Row (#1585, 3x1): five acorn houses on a hollow log with a tunnel 31 mm high. The cap of the
                     middle one lifts off its room; leaf porches, two ladders, a snail, a squirrel in a knothole.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def teapot_house():
    """Teapot House (#1584), 2x2. Pieces: pot, lid."""
    return rustmodel.pieces("fey_teapot_house")


teapot_house.open_view = (("lid",),)


def bellflower_cottage():
    """Bellflower Cottage (#1583), 2x2. Pieces: cottage, bell."""
    return rustmodel.pieces("fey_bellflower_cottage")


bellflower_cottage.open_view = (("bell",),)


def acorn_row():
    """Sprites' Acorn Row (#1585), 3x1. Pieces: row, cap."""
    return rustmodel.pieces("fey_acorn_row")


acorn_row.open_view = (("cap",),)


FEY_HOMES = {
    "fey_teapot_house": ("Teapot House", (2, 2), teapot_house),
    "fey_bellflower_cottage": ("Bellflower Cottage", (2, 2), bellflower_cottage),
    "fey_acorn_row": ("Sprites' Acorn Row", (3, 1), acorn_row),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/fey_homes.py",
#  "items": [
#   {"id": "village:fey_acorn_row", "name": "Sprites' Acorn Row", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "acorn_row",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}},
#   {"id": "village:fey_bellflower_cottage", "name": "Bellflower Cottage", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "bellflower_cottage",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}},
#   {"id": "village:fey_teapot_house", "name": "Teapot House", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "teapot_house",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}}
#  ]}
# ///
