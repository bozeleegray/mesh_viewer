"""Island Fortress (#1540), batch 1: walls, on the set kit `kits::isle` in dnd-models/.

  isle_sea_gate  Sea Gate (#1541, 3x2): arch 36.4 mm high over a channel 18 mm wide between two half-round towers whose tops lift
                 off, a portcullis that lifts out through the wall-walk, and a landing step inside.
  isle_sea_wall  Sea Wall Segments (#1542): a straight wall of 2x1 squares with two casemates, an outer and an inner corner of
                 one square each. The three are laid out together on 2x2.
  isle_bastion   Round Bastion (#1543, 2x2): squat corner of the sea wall with sloped ashlar, a vaulted room behind a 30 mm door and
                 joints for the wall at the left and rear ends. The fighting deck lifts off with the vault; the ballista on it
                 lifts out too, once the gull that nests on it agrees. A seal in a kettle hat keeps watch on the rocks.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def sea_gate():
    """Sea Gate (#1541), 3x2. Pieces: gate, top_left, top_right, portcullis, clip."""
    return rustmodel.pieces("isle_sea_gate")


def sea_wall():
    """Sea Wall Segments (#1542), laid out on 2x2. Pieces: straight (2x1), outer_corner, inner_corner (1x1 each), clip, clip_2."""
    return rustmodel.pieces("isle_sea_wall")


def bastion():
    """Round Bastion (#1543), 2x2. Pieces: bastion, deck, ballista, clip."""
    return rustmodel.pieces("isle_bastion")


bastion.open_view = (("deck", "ballista", "clip"),)
bastion.open_el = 60.0
sea_gate.open_view = (("top_left", "top_right", "portcullis", "clip"),)
sea_gate.open_el = 60.0


ISLE_WALLS = {
    "isle_sea_gate": ("Sea Gate", (3, 2), sea_gate),
    "isle_sea_wall": ("Sea Wall Segments", (2, 2), sea_wall),
    "isle_bastion": ("Round Bastion", (2, 2), bastion),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/isle_walls.py",
#  "items": [
#   {"id": "village:isle_bastion", "name": "Round Bastion", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "bastion",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}},
#   {"id": "village:isle_sea_gate", "name": "Sea Gate", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "sea_gate",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}},
#   {"id": "village:isle_sea_wall", "name": "Sea Wall Segments", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "sea_wall",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}}
#  ]}
# ///
