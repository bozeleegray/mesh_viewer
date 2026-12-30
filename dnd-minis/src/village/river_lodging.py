"""River Trading Post (#1518), batch 5: board and lodging, on the set kit `kits::river` in dnd-models/.

  river_inn  Boatmen's Inn (#1532, 3x2): log common room with bar, hearth and stair behind a porch on crib piers over the river;
             clapboarded upper floor with a guest's room and a dormitory, a ship's paddle as its sign, and a guest in the river.
  river_bunkhouse  Porters' Bunkhouse (#1533, 2x2): log house with a porch, a double bunk along either side wall and a stove;
                   room for a 25 mm base between the bunks. An ogre sleeps in one of them, his drawers hang on the line.
                   It stands inland: earth to all four edges, no water.
  river_cookhouse  Open Cookhouse (#1534, 2x1): roofed kitchen behind the wharf with a fire pit, kettles and a serving
                   counter; the cook is the pig from the Treadwheel Crane. Room for a 25 mm base on the free half.

The geometry is in dnd-models/src/models/. Builders return {piece_name: Manifold} in assembled position and are
registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def inn():
    """Boatmen's Inn (#1532), 3x2. Pieces: ground (with river and porch), upper, roof."""
    return rustmodel.pieces("river_inn")


def bunkhouse():
    """Porters' Bunkhouse (#1533), 2x2. Pieces: house, roof."""
    return rustmodel.pieces("river_bunkhouse")


def cookhouse():
    """Open Cookhouse (#1534), 2x1. Pieces: kitchen, roof."""
    return rustmodel.pieces("river_cookhouse")


RIVER_LODGING = {
    "river_inn": ("Boatmen's Inn", (3, 2), inn),
    "river_bunkhouse": ("Porters' Bunkhouse", (2, 2), bunkhouse),
    "river_cookhouse": ("Open Cookhouse", (2, 1), cookhouse),
}

inn.open_view = (("roof",), ("roof", "upper"))
bunkhouse.open_view = (("roof",),)
cookhouse.open_view = (("roof",),)


# /// mesh_viewer
# {"path": "dnd-minis/src/village/river_lodging.py",
#  "items": [
#   {"id": "village:river_bunkhouse", "name": "Porters' Bunkhouse", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "bunkhouse",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}},
#   {"id": "village:river_cookhouse", "name": "Open Cookhouse", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "cookhouse",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}},
#   {"id": "village:river_inn", "name": "Boatmen's Inn", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "inn",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}}
#  ]}
# ///
