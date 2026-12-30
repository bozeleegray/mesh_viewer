"""Feywild Court (#1582), batch 1: homes, on the set kit `kits::fey` in dnd-models/.

  fey_teapot_house   Teapot House (#1584, 2x2): a house in a giant cracked teapot on its saucer. The lid lifts off, the spout is
                     the chimney, a flowering vine laces the crack; in the garden a dormouse sleeps in a cup on the tea table.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def teapot_house():
    """Teapot House (#1584), 2x2. Pieces: pot, lid."""
    return rustmodel.pieces("fey_teapot_house")


teapot_house.open_view = (("lid",),)


FEY_HOMES = {
    "fey_teapot_house": ("Teapot House", (2, 2), teapot_house),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/fey_homes.py",
#  "items": [
#   {"id": "village:fey_teapot_house", "name": "Teapot House", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "teapot_house",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}}
#  ]}
# ///
