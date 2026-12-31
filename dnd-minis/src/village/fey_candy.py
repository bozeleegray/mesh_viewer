"""Feywild Court (#1582), batch 5: sugar and gingerbread, on the kits `kits::fey_candy` and `kits::fey_sweets` in dnd-models/.

  fey_gingerbread_cottage  Gingerbread Cottage (#1595, 2x2): biscuit walls with seams of icing behind a candy-cane fence; inside an oven
                     with the witch's legs in it and a cage. The roof of wafer tiles lifts off.
  fey_sugar_hall     Baroness's Sugar Hall (#1596, 3x2): a layer cake of three tiers with candy-cane columns at the door and a throne of
                     spun sugar. The two upper tiers lift off in one piece.
  fey_candy_works  Confectioner's Kitchen (#1597, 2x2): a gingerbread house in which candy creatures are made. Copper kettles, a hook
                   for pulling taffy and a rack of molds inside; three gingerbread guards on a baking tray before the door, from the
                   bare biscuit to the finished soldier. The roof with its chimney of whipped cream lifts off.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def gingerbread_cottage():
    """Gingerbread Cottage (#1595), 2x2. Pieces: cottage, roof."""
    return rustmodel.pieces("fey_gingerbread_cottage")


gingerbread_cottage.open_view = (("roof",),)


def sugar_hall():
    """Baroness's Sugar Hall (#1596), 3x2. Pieces: hall, tiers."""
    return rustmodel.pieces("fey_sugar_hall")


sugar_hall.open_view = (("tiers",),)


def candy_works():
    """Confectioner's Kitchen (#1597), 2x2. Pieces: kitchen, roof."""
    return rustmodel.pieces("fey_candy_works")


candy_works.open_view = (("roof",),)


FEY_CANDY = {
    "fey_gingerbread_cottage": ("Gingerbread Cottage", (2, 2), gingerbread_cottage),
    "fey_sugar_hall": ("Baroness's Sugar Hall", (3, 2), sugar_hall),
    "fey_candy_works": ("Confectioner's Kitchen", (2, 2), candy_works),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/fey_candy.py",
#  "items": [
#   {"id": "village:fey_candy_works", "name": "Confectioner's Kitchen", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "candy_works",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}},
#   {"id": "village:fey_gingerbread_cottage", "name": "Gingerbread Cottage", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "gingerbread_cottage",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}},
#   {"id": "village:fey_sugar_hall", "name": "Baroness's Sugar Hall", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "sugar_hall",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}}
#  ]}
# ///
