"""River Trading Post (#1518), batch 2: boats, on the set kit `kits::river` in dnd-models/.

  river_keelboat  Moored Keelboat (#1522, 4x2): cargo boat at the bank, bow against the current; low cabin with a removable flat
                  roof, steering sweep, setting poles, mooring lines, gangplank; room for four 25 mm bases.
  river_boatyard  Boatyard (#1524, 3x2): half-planked hull on a cradle across three ways that run into the river; open shed with a
                  removable roof over steam box and trestles; timber stack.
  river_showboat  Floating Gaming House (#1525, 4x2): barge with a gaming hall of two storeys, galleries round both, stage, card
                  tables and wheel of fortune, a landing level with the wharf and a separate gangplank.

The geometry is in dnd-models/src/models/. Builders return {piece_name: Manifold} in assembled position and are
registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def keelboat():
    """Moored Keelboat (#1522), 4x2. Pieces: boat (with river and bank), roof."""
    return rustmodel.pieces("river_keelboat")


def boatyard():
    """Boatyard (#1524), 3x2. Pieces: yard, roof."""
    return rustmodel.pieces("river_boatyard")


def showboat():
    """Floating Gaming House (#1525), 4x2. Pieces: barge, upper, roof, gangplank."""
    return rustmodel.pieces("river_showboat")


RIVER_BOATS = {
    "river_keelboat": ("Moored Keelboat", (4, 2), keelboat),
    "river_boatyard": ("Boatyard", (3, 2), boatyard),
    "river_showboat": ("Floating Gaming House", (4, 2), showboat),
}

keelboat.open_view = (("roof",),)
boatyard.open_view = (("roof",),)
showboat.open_view = (("roof",), ("roof", "upper"))


# /// mesh_viewer
# {"path": "dnd-minis/src/village/river_boats.py",
#  "items": [
#   {"id": "village:river_boatyard", "name": "Boatyard", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "boatyard",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}},
#   {"id": "village:river_keelboat", "name": "Moored Keelboat", "kind": "building", "grid_w": 4, "grid_h": 2, "function": "keelboat",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}},
#   {"id": "village:river_showboat", "name": "Floating Gaming House", "kind": "building", "grid_w": 4, "grid_h": 2, "function": "showboat",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}}
#  ]}
# ///
