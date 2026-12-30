"""Ethereal Mist Village (#1496), batch 5: crafts, on the set kits `kits::eth` and `kits::eth_house` in dnd-models/.

  eth_lantern_maker   Star-Lantern Maker (#1511, 2x2): a workshop with a row of lanterns under its eaves and a crystal funnel
                      on the roof that leads starlight down to a lens in the room.

  eth_library         Library of Unwritten Books (#1512, 3x2): bookcases in two storeys round a well, a lift-off gallery, a reading
                      desk and a globe of the planes; blank books leave the shelves on ribbons of mist.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def lantern_maker():
    """Star-Lantern Maker (#1511), 2x2. Pieces: workshop, roof."""
    return rustmodel.pieces("eth_lantern_maker")


lantern_maker.open_view = (("roof",),)


def library():
    """Library of Unwritten Books (#1512), 3x2. Pieces: library, gallery, roof."""
    return rustmodel.pieces("eth_library")


library.open_view = (("roof",), ("roof", "gallery"))


ETH_CRAFTS = {
    "eth_lantern_maker": ("Star-Lantern Maker", (2, 2), lantern_maker),
    "eth_library": ("Library of Unwritten Books", (3, 2), library),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/eth_crafts.py",
#  "items": [
#   {"id": "village:eth_lantern_maker", "name": "Star-Lantern Maker", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "lantern_maker",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}},
#   {"id": "village:eth_library", "name": "Library of Unwritten Books", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "library",
#    "tags": {
#     "environment": ["astral-plane", "ethereal-plane"],
#     "set": ["ethereal"]}}
#  ]}
# ///
