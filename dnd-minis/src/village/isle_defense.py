"""Island Fortress (#1540), batch 5: defense, on the set kits `kits::isle`, `kits::isle_yard` and `kits::isle_life` in dnd-models/.

  isle_ballista_tower   Ballista Tower (#1553, 2x2): tower with cut-off corners on the rocks, its lower room open to the yard. The gun
                        floor lifts off with its walls; the ballista turns a full circle on its peg and shoots through splayed
                        openings on three sides. Racks of bolts and a crane. A crab below stands guard with a bolt.
  isle_signal_tower     Signal Tower (#1554, 2x2): two rooms with ladders and hatches under a platform with a shuttered fire. Mast with
                        a cross-yard; a code board with twelve invented signs, the last of which is the long johns on the yard.
  isle_causeway         Causeway Drawbridge (#1555, 3x1): paved way that dips into the surf and ends in a drawbridge, whose leaf is laid
                        over the gap or stood against the gate. A duck leads her young across.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def ballista_tower():
    """Ballista Tower (#1553), 2x2. Pieces: tower, top, ballista."""
    return rustmodel.pieces("isle_ballista_tower")


def signal_tower():
    """Signal Tower (#1554), 2x2. Pieces: base, signal_room, lamp."""
    return rustmodel.pieces("isle_signal_tower")


def causeway():
    """Causeway Drawbridge (#1555), 3x1. Pieces: causeway, leaf, clip."""
    return rustmodel.pieces("isle_causeway")


ballista_tower.open_view = (("top", "ballista"),)
ballista_tower.open_el = 60.0
signal_tower.open_view = (("lamp",), ("signal_room", "lamp"))
signal_tower.open_el = 65.0
causeway.open_view = (("leaf", "clip"),)


ISLE_DEFENSE = {
    "isle_ballista_tower": ("Ballista Tower", (2, 2), ballista_tower),
    "isle_signal_tower": ("Signal Tower", (2, 2), signal_tower),
    "isle_causeway": ("Causeway Drawbridge", (3, 1), causeway),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/isle_defense.py",
#  "items": [
#   {"id": "village:isle_ballista_tower", "name": "Ballista Tower", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "ballista_tower",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}},
#   {"id": "village:isle_causeway", "name": "Causeway Drawbridge", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "causeway",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}},
#   {"id": "village:isle_signal_tower", "name": "Signal Tower", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "signal_tower",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}}
#  ]}
# ///
