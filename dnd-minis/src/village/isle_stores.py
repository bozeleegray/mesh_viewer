"""Island Fortress (#1540), batch 6: stores and works, on the set kits `kits::isle`, `kits::isle_yard` and
`kits::isle_life` in dnd-models/.

  isle_cistern   Rain Cistern (#1556, 2x2): paved court that drains to a grate, with a well and its windlass; it lifts off with its
                 vaults from a tank with four columns and water marks. The sea serpent in the tank wears the bucket.
  isle_storehouse  Siege Storehouse (#1557, 2x2): thick walls, a floor raised against damp and rats, a double door; the barrel vault
                 between the gables lifts off full racks and barrels of salt fish. The rats besiege it with a ladder and a spoon.
  isle_smithy    Fortress Smithy (#1558, 2x2): hooded forge with bellows, half an anchor on the anvil, chain along the wall; the slate
                 roof lifts off with its stone chimney. The smith is an octopus with three hammers.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def cistern():
    """Rain Cistern (#1556), 2x2. Pieces: tank, floor."""
    return rustmodel.pieces("isle_cistern")


def storehouse():
    """Siege Storehouse (#1557), 2x2. Pieces: store, vault."""
    return rustmodel.pieces("isle_storehouse")


def smithy():
    """Fortress Smithy (#1558), 2x2. Pieces: smithy, roof."""
    return rustmodel.pieces("isle_smithy")


cistern.open_view = (("floor",),)
cistern.open_el = 60.0
storehouse.open_view = (("vault",),)
storehouse.open_el = 60.0
smithy.open_view = (("roof",),)
smithy.open_el = 60.0


ISLE_STORES = {
    "isle_cistern": ("Rain Cistern", (2, 2), cistern),
    "isle_storehouse": ("Siege Storehouse", (2, 2), storehouse),
    "isle_smithy": ("Fortress Smithy", (2, 2), smithy),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/isle_stores.py",
#  "items": [
#   {"id": "village:isle_cistern", "name": "Rain Cistern", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "cistern",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}},
#   {"id": "village:isle_smithy", "name": "Fortress Smithy", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "smithy",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}},
#   {"id": "village:isle_storehouse", "name": "Siege Storehouse", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "storehouse",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}}
#  ]}
# ///
