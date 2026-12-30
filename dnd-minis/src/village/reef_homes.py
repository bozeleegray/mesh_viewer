"""Sunken Reef Town (#1561), batch 1: homes, on the kit `kits::reef_growth` in dnd-models/.

  reef_coral_house     Living Coral House (#1563, 2x2): a round house of brain coral framed by branching coral, anemones at the
                       door. The top lifts off; it has an oculus for swimmers.
  reef_nautilus_villa  Nautilus Villa (#1564, 3x2): three furnished rooms in the shell of a giant nautilus. The front of the shell
                       slides off; before the mouth lies a terrace with a hedge of sea fans.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def coral_house():
    """Living Coral House (#1563), 2x2. Pieces: house, top."""
    return rustmodel.pieces("reef_coral_house")


coral_house.open_view = (("top",),)


def nautilus_villa():
    """Nautilus Villa (#1564), 3x2. Pieces: villa, side."""
    return rustmodel.pieces("reef_nautilus_villa")


nautilus_villa.open_view = (("side",),)
nautilus_villa.open_el = 15.0


REEF_HOMES = {
    "reef_coral_house": ("Living Coral House", (2, 2), coral_house),
    "reef_nautilus_villa": ("Nautilus Villa", (3, 2), nautilus_villa),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/reef_homes.py",
#  "items": [
#   {"id": "village:reef_coral_house", "name": "Living Coral House", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "coral_house",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}},
#   {"id": "village:reef_nautilus_villa", "name": "Nautilus Villa", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "nautilus_villa",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}}
#  ]}
# ///
