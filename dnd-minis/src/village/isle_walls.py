"""Island Fortress (#1540), batch 1: walls, on the set kit `kits::isle` in dnd-models/.

  isle_bastion   Round Bastion (#1543, 2x2): squat corner of the sea wall with sloped ashlar, a vaulted room behind a 30 mm door and
                 joints for the wall at the left and rear ends. The fighting deck lifts off with the vault; the ballista on it
                 lifts out too, once the gull that nests on it agrees. A seal in a kettle hat keeps watch on the rocks.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def bastion():
    """Round Bastion (#1543), 2x2. Pieces: bastion, deck, ballista, clip."""
    return rustmodel.pieces("isle_bastion")


bastion.open_view = (("deck", "ballista", "clip"),)
bastion.open_el = 60.0


ISLE_WALLS = {
    "isle_bastion": ("Round Bastion", (2, 2), bastion),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/isle_walls.py",
#  "items": [
#   {"id": "village:isle_bastion", "name": "Round Bastion", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "bastion",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}}
#  ]}
# ///
