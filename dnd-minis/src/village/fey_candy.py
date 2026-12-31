"""Feywild Court (#1582), batch 5: sweets, on the kits `kits::fey` and `kits::fey_sweets` in dnd-models/.

  fey_candy_works  Confectioner's Kitchen (#1597, 2x2): a gingerbread house in which candy creatures are made. Copper kettles, a hook
                   for pulling taffy and a rack of molds inside; three gingerbread guards on a baking tray before the door, from the
                   bare biscuit to the finished soldier. The roof with its chimney of whipped cream lifts off.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def candy_works():
    """Confectioner's Kitchen (#1597), 2x2. Pieces: kitchen, roof."""
    return rustmodel.pieces("fey_candy_works")


candy_works.open_view = (("roof",),)


FEY_CANDY = {
    "fey_candy_works": ("Confectioner's Kitchen", (2, 2), candy_works),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/fey_candy.py",
#  "items": [
#   {"id": "village:fey_candy_works", "name": "Confectioner's Kitchen", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "candy_works",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}}
#  ]}
# ///
