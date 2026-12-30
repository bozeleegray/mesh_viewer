"""Island Fortress (#1540), batch 6: stores, on the set kits `kits::isle` and `kits::isle_life` in dnd-models/.

  isle_cistern   Rain Cistern (#1556, 2x2): paved court that drains to a grate, with a well and its windlass; it lifts off with its
                 vaults from a tank with four columns and water marks. The sea serpent in the tank wears the bucket.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def cistern():
    """Rain Cistern (#1556), 2x2. Pieces: tank, floor."""
    return rustmodel.pieces("isle_cistern")


cistern.open_view = (("floor",),)
cistern.open_el = 60.0


ISLE_STORES = {
    "isle_cistern": ("Rain Cistern", (2, 2), cistern),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/isle_stores.py",
#  "items": [
#   {"id": "village:isle_cistern", "name": "Rain Cistern", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "cistern",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}}
#  ]}
# ///
