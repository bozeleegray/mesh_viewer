"""Saber-Toothed Tiger, Large, 50 mm base: a Smilodon that has climbed onto the skull of a mammoth and roars over it.

Detail pass, sculpted from scratch (it was the Lion's smooth body with the Lion's head and two thin teeth):
- Pose: forepaws up on the crown of the half-buried skull, the right one ahead of the left, the hind legs braced in the snow;
  the back slopes from high withers to low hips. The head is turned to its left with the jaws dropped wide.
- Head of its own, meshed on a finer grid: a long, deep muzzle, 7.5 mm sabers (flat, curved, standing in swollen
  gums), incisors, cheek teeth, a grooved tongue, stretched cheeks, wrinkled nose, scowling brow, ears laid back.
- Body: a bear's forequarters on a cat: shoulder blades, triceps, thick forearms and spread claws; ribs, a tucked belly,
  tendons at the hocks. A coat of layered locks, a ruff, hackles, chest and elbow fringes, a bobbed tail and an old scar.
- Base: the mammoth skull with twin-domed crown, high nasal opening, eye sockets and tusk sheaths; one tusk sweeps out and
  up past the cat, the other is snapped and its end lies in the snow; ribs and a run of the backbone, drifts, rocks and paw prints.
In FDM the locks, claws, teeth and sabers are thicker, the cheek teeth are one ridge, and incisors, whisker pits and wrinkles are left out.

Engraved HP 52 (SRD 5.1 Saber-Toothed Tiger).

Conventions: millimetres, Z up, z = 0 at the base top, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Saber-Toothed Tiger", "diam": 50.0, "size": "L", "height": 26.0, "color": (196, 152, 92)}
TAGS = {"category": "monster", "race": "saber-toothed tiger", "creature_type": "beast", "role": "predator",
        "weapons": ["bite", "claws"], "gear": ["bones"], "armor": "none",
        "features": ["sabers", "roar", "bobbed tail", "cheek ruff", "mammoth skull"],
        "pose": "forepaws up on a mammoth skull, roaring"}
INFO = {}


def build():
    return rustmodel.build("saber_toothed_tiger", INFO)  # dnd-models/src/models/saber_toothed_tiger.rs


def measure_height(m):
    """Top of the withers above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/saber_toothed_tiger.py",
#  "items": [
#   {"id": "detail:saber_toothed_tiger", "name": "Saber-Toothed Tiger", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/saber_toothed_tiger.jpg", "hp": 52, "armor_class": 12, "challenge": 2.0, "stat_block": "Saber-Toothed Tiger (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "mountain"],
#     "features": ["bobbed tail", "cheek ruff", "mammoth skull", "roar", "sabers"],
#     "gear": ["bones"],
#     "pose": ["forepaws up on a mammoth skull, roaring"],
#     "race": ["saber-toothed tiger"],
#     "role": ["predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
