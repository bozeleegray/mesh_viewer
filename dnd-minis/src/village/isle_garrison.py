"""Island Fortress (#1540), batch 4: garrison, on the set kits `kits::isle` and `kits::isle_yard` in dnd-models/.

  isle_barracks   Garrison Barracks (#1550, 3x2): quarters behind a piece of the ring wall, with the joints of the set at both ends of
                  the wall-walk. Six berths, hearth, long table and arms; a stair on arches leads to the deck, which lifts off with
                  its vaults and is the drill floor. A gull drills a rank of five, one of which looks the wrong way.
  isle_armory     Armory (#1551, 2x2): strong room with an iron-bound door and barred windows under a stepped roof of stone slabs that
                  lifts off. Racks of spears, shields and crossbows, the armorer's bench. A hermit crab leaves with a helmet.
"""
from detailkit import rustmodel


def barracks():
    """Garrison Barracks (#1550), 3x2. Pieces: barracks, deck, clip."""
    return rustmodel.pieces("isle_barracks")


def armory():
    """Armory (#1551), 2x2. Pieces: armory, roof."""
    return rustmodel.pieces("isle_armory")


barracks.open_view = (("deck", "clip"),)
barracks.open_el = 60.0
armory.open_view = (("roof",),)
armory.open_el = 60.0


ISLE_GARRISON = {
    "isle_barracks": ("Garrison Barracks", (3, 2), barracks),
    "isle_armory": ("Armory", (2, 2), armory),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/isle_garrison.py",
#  "items": [
#   {"id": "village:isle_armory", "name": "Armory", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "armory",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}},
#   {"id": "village:isle_barracks", "name": "Garrison Barracks", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "barracks",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}}
#  ]}
# ///
