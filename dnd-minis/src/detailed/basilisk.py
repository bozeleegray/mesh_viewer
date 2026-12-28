"""Basilisk, Medium, 25 mm base: it eats what it has turned to stone.

Detail pass, sculpted from scratch:
- Pose: hauled up over a crag on its eight legs, body in one long S from the raised head to the tail that sweeps round the
  base. One foreleg is braced behind its victim's shoulder, the other claws at whoever comes next.
- Head: a heavy crocodilian wedge under a crown of swept horns (the "little king"), big slit-pupilled eyes set forward
  under ridged brows, cheek and chin spikes, uneven fangs. Between the jaws a stone arm, bitten off at the shoulder,
  its fist still round a broken sword.
- Hide: overlapping keeled scales in rows that follow the spine and shrink toward the tail, cross-banded belly plates,
  pebbled legs and head, a crest of plates and two rows of knobs.
- Victim: a knight in plate, turned to stone as he slid down the crag, mouth open, a hand up before his eyes; right arm
  gone, right leg snapped at the knee, cracks running through him.
- Base: the crag, his shield, his lower leg, chips of stone, and the worn head of an earlier meal at the back.
In FDM the scales are coarser and shallower, the spikes and claws thicker, and there are no cracks.

Engraved HP 52 (SRD 5.1 Basilisk).

Conventions: millimetres, Z up, the basilisk faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Basilisk", "diam": 25.0, "size": "M", "height": 20.0, "color": (128, 142, 100)}
TAGS = {"category": "monster", "race": "basilisk", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite", "petrifying gaze"], "gear": ["petrified knight", "petrified shield"], "armor": "none",
        "features": ["eight legs", "horn crown", "spine crest", "bulging eyes", "keeled scales", "fangs", "long tail"],
        "pose": "climbing over a crag and a petrified knight, his stone arm in its jaws"}
INFO = {}


def build():
    return rustmodel.build("basilisk", INFO)  # dnd-models/src/models/basilisk.rs


def measure_height(m):
    """Top of the skull above the base top (horns and sword excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/basilisk.py",
#  "items": [
#   {"id": "detail:basilisk", "name": "Basilisk", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/basilisk.jpg", "hp": 52, "armor_class": 12, "challenge": 3.0, "stat_block": "Basilisk (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "poison"],
#     "environment": ["caves", "desert", "forest", "hills", "jungle", "mountain", "plane-of-earth", "ruins"],
#     "features": ["bulging eyes", "eight legs", "fangs", "horn crown", "keeled scales", "long tail", "spine crest"],
#     "gear": ["petrified knight", "petrified shield"],
#     "origin": ["greek", "roman"],
#     "pose": ["climbing over a crag and a petrified knight, his stone arm in its jaws"],
#     "race": ["basilisk"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "petrifying gaze"]}}
#  ]}
# ///
