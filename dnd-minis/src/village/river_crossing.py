"""River Trading Post (#1518), batch 3: crossings and the lock, on the set kit `kits::river` in dnd-models/.

  river_cable_ferry  Wagon Ferry (#1526, 3x2): scow with room for a 50 mm base between its railings and a ramp at both ends, a
                  separate piece in its berth; log winch house with capstan and a removable roof; cable post on the bank. Detail pass
                  (#2838): ferryman, wolf, goat and cabbage on a cargo platform that lifts off the deck.
  river_lift_bridge  Lift Bridge (#1527, 1x4): two abutments at the height of the wharf, a span that sits lowered or raised, two
                  frames with balance beams, the keeper's booth astride the front end. The bridge runs along Y, across a
                  river that runs along X.
  river_lock      River Lock (#1528, 3x2): stone chamber between two pairs of mitred gates with balance beams, the upper reach
                  8 mm above the river, with a weir down to it at the left edge, a rowing boat in the chamber, a paved walk 22 mm wide.

The geometry is in dnd-models/src/models/. Builders return {piece_name: Manifold} in assembled position and are
registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def cable_ferry():
    """Wagon Ferry (#1526), 3x2. Pieces: ground (with river and bank), ferry, roof, passengers (stand loose on the deck)."""
    return rustmodel.pieces("river_cable_ferry")


def lift_bridge():
    """Lift Bridge (#1527), 1x4. Pieces: bridge, span, roof."""
    return rustmodel.pieces("river_lift_bridge")


def lock():
    """River Lock (#1528), 3x2. Piece: lock."""
    return rustmodel.pieces("river_lock")


RIVER_CROSSING = {
    "river_cable_ferry": ("Wagon Ferry", (3, 2), cable_ferry),
    "river_lift_bridge": ("Lift Bridge", (1, 4), lift_bridge),
    "river_lock": ("River Lock", (3, 2), lock),
}

cable_ferry.open_view = (("roof",),)
lift_bridge.open_view = (("roof",),)


# /// mesh_viewer
# {"path": "dnd-minis/src/village/river_crossing.py",
#  "items": [
#   {"id": "village:river_cable_ferry", "name": "Wagon Ferry", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "cable_ferry",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}},
#   {"id": "village:river_lift_bridge", "name": "Lift Bridge", "kind": "building", "grid_w": 1, "grid_h": 4, "function": "lift_bridge",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}},
#   {"id": "village:river_lock", "name": "River Lock", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "lock",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}}
#  ]}
# ///
