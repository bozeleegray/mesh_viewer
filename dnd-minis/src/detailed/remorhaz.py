"""Remorhaz (#1155), Huge in the SRD, on the 50 mm Large base like the other Huge figures: the full-grown ice
burrower, coiled on melting ice and rearing over a frost giant's lost arms with its frill spread.

Built here (nothing is shared with the Young Remorhaz, a slimmer worm bursting out of an ice hole):
- Body: one swept tube with relief in body coordinates: back plates that rise to an overlapping rear lip, soft
  double folds on the belly, heat cracks across the plates.
- Back: a keel of backswept heat blades, one per plate, and a pointed spur at each side of every plate.
- Head: a wedge skull over a dropped jaw, two rows of teeth, sickle mandibles, two pairs of eyes under a heavy brow,
  backswept horns, and a wide ribbed frill standing out on both sides of the neck.
- Legs: a jointed, clawed pair per segment; those of the reared front part rake forward.
- Ice: tilted floes and ice spikes, rippled meltwater round the hot coils, a round shield half sunk in the melt
  and a great axe frozen in at an angle.

Statistics: name, size and hit points (HP 195) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Remorhaz", "diam": 50.0, "size": "L", "height": 33.0, "color": (96, 142, 176)}
TAGS = {"category": "monster", "race": "remorhaz", "creature_type": "monstrosity", "role": "burrowing devourer",
        "weapons": ["bite", "mandibles"], "gear": ["giant's shield", "great axe"], "armor": "none",
        "features": ["segmented body", "many legs", "head frill", "heat blades", "mandibles", "horns"],
        "pose": "coiled on melting ice, front reared, frill spread and jaws open"}
INFO = {}


def build():
    return rustmodel.build("remorhaz", INFO)  # dnd-models/src/models/remorhaz.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/remorhaz.py",
#  "items": [
#   {"id": "detail:remorhaz", "name": "Remorhaz", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/remorhaz.jpg", "hp": 195, "armor_class": 17, "challenge": 11.0, "stat_block": "Remorhaz (SRD 5.1)", "engraved": "HP 195",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["fire", "piercing"],
#     "environment": ["arctic", "mountain"],
#     "features": ["head frill", "heat blades", "horns", "mandibles", "many legs", "segmented body"],
#     "gear": ["giant's shield", "great axe"],
#     "immunity": ["cold", "fire"],
#     "pose": ["coiled on melting ice, front reared, frill spread and jaws open"],
#     "race": ["remorhaz"],
#     "role": ["burrowing devourer"],
#     "weapons": ["bite", "mandibles"]}}
#  ]}
# ///
