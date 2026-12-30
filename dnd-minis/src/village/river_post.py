"""River Trading Post (#1518), batch 1, on the set kit `kits::river` in dnd-models/.

  river_trading_house  Trading House (#1519, 3x3): two storeys of squared logs with a trade porch under a gallery, store room
                and factor's office below, living quarters above, a roof with a lookout cupola and a flagpole.
  river_warehouse  River Warehouse (#1520, 3x2): long log store with loading doors toward the water and the land, a hoist in a
                loading dormer, racks, bales and casks, a removable roof of shakes.
  river_wharf   Wharf Segments (#1521, 3x1): straight, stair and outer corner, one square each, on log cribs filled with
                stone; the river runs along +X in front of them. The deck lies 16 mm high, as on the Stone Quay and the
                Wooden Dock. Dog-bone clips (kits::village_join) in the deck join the modules in any order.

The geometry is in dnd-models/src/models/. Builders return {piece_name: Manifold} in assembled position and are
registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def trading_house():
    """Trading House (#1519), 3x3. Pieces: ground, upper, roof."""
    return rustmodel.pieces("river_trading_house")


def warehouse():
    """River Warehouse (#1520), 3x2. Pieces: ground, roof."""
    return rustmodel.pieces("river_warehouse")


def wharf():
    """Wharf Segments (#1521), 3x1. Pieces: straight, stair, corner, clip, clip_2 (the same clip in the second joint)."""
    return rustmodel.pieces("river_wharf")


RIVER_POST = {
    "river_trading_house": ("Trading House", (3, 3), trading_house),
    "river_warehouse": ("River Warehouse", (3, 2), warehouse),
    "river_wharf": ("Wharf Segments", (3, 1), wharf),
}

trading_house.open_view = (("roof",), ("roof", "upper"))
warehouse.open_view = (("roof",),)


# /// mesh_viewer
# {"path": "dnd-minis/src/village/river_post.py",
#  "items": [
#   {"id": "village:river_trading_house", "name": "Trading House", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "trading_house",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}},
#   {"id": "village:river_warehouse", "name": "River Warehouse", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "warehouse",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}},
#   {"id": "village:river_wharf", "name": "Wharf Segments", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "wharf",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}}
#  ]}
# ///
