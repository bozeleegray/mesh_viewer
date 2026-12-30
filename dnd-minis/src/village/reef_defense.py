"""Sunken Reef Town (#1561), batch 5: defenses, on the kit `kits::reef_growth` in dnd-models/.

  reef_gate         Whalebone Gate (#1574, 3x1): the jaws of a whale between two pillars of coral with perches for the guards; the
                    net gate lifts out. Both ends join the reef wall.
  reef_wall         Reef Wall Segments (#1575, 2x1): a straight and an outer corner, one square each, and a clip for the joint.
  reef_watch_spire  Watch Spire (#1576, 1x1): a twisted spire with a guard room, two perches and a conch; the cap with its pearl
                    lamp lifts off.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def gate():
    """Whalebone Gate (#1574), 3x1. Pieces: gate, net."""
    return rustmodel.pieces("reef_gate")


gate.open_view = (("net",),)


def wall():
    """Reef Wall Segments (#1575), 2x1. Pieces: straight, corner, clip."""
    return rustmodel.pieces("reef_wall")


wall.open_view = ((),)


def watch_spire():
    """Watch Spire (#1576), 1x1. Pieces: spire, cap."""
    return rustmodel.pieces("reef_watch_spire")


REEF_DEFENSE = {
    "reef_gate": ("Whalebone Gate", (3, 1), gate),
    "reef_wall": ("Reef Wall Segments", (2, 1), wall),
    "reef_watch_spire": ("Watch Spire", (1, 1), watch_spire),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/reef_defense.py",
#  "items": [
#   {"id": "village:reef_gate", "name": "Whalebone Gate", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "gate",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}},
#   {"id": "village:reef_wall", "name": "Reef Wall Segments", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "wall",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}},
#   {"id": "village:reef_watch_spire", "name": "Watch Spire", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "watch_spire",
#    "tags": {
#     "environment": ["plane-of-water", "water"],
#     "set": ["underwater"]}}
#  ]}
# ///
