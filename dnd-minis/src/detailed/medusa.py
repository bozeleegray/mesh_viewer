"""Medusa, Medium, 25 mm base: she has caught the last hero by the chin and makes him look.

Detail pass, sculpted from scratch:
- Pose: striding down off the step of her ruined temple, leaning over a kneeling hoplite, her right hand clamped under his
  jaw to turn his face up to hers, her left holding a serpent-tipped bow planted on the step.
- Snakes in place of hair: tapering coils with diamond scales, wedge heads, brows and eyes; some rear and strike with
  fangs bared, two go for the hoplite, the long ones hang down her back.
- Dress: a belted chiton blown back by the stride, the left leg bare through its slit, crossed cords over the breast, a
  living snake for a girdle and another round the upper arm. Scales come through the skin of her arms and leg.
- Hoplite: crested helmet, cuirass and a skirt of leather strips. He is stone from the feet to the ribs, cracked through, and
  the flesh is still fighting: his left hand drags at her wrist. The sword arm went first, and has snapped off: it lies
  in front of him, the sword still in its fist.
- Base: worn step, flagstones, his bronze shield propped on the step, a broken fluted column and a stone head from an earlier visit.
In FDM the snakes are fewer, thicker and have their jaws shut; scales, claws and the finest cracks are left out.

Engraved HP 127 (SRD 5.1 Medusa).

Conventions: millimetres, Z up, the medusa faces -Y, x > 0 is her left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Medusa", "diam": 25.0, "size": "M", "height": 30.5, "color": (150, 166, 136)}
TAGS = {"category": "monster", "race": "medusa", "creature_type": "monstrosity", "role": "spellcaster",
        "weapons": ["shortbow", "petrifying gaze", "snake bites"], "gear": ["chiton", "snake girdle", "bow"],
        "armor": "none", "features": ["snake hair", "petrifying gaze", "fangs", "scaly skin", "victim turning to stone"],
        "pose": "striding down a step, forcing a kneeling hoplite to look at her"}
INFO = {}


def build():
    return rustmodel.build("medusa", INFO)  # dnd-models/src/models/medusa.rs


def measure_height(m):
    """Crown of the head above the base top (snakes excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/medusa.py",
#  "items": [
#   {"id": "detail:medusa", "name": "Medusa", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.5, "preview": "dnd-minis/previews/detail/medusa.jpg", "hp": 127, "armor_class": 15, "challenge": 6.0, "stat_block": "Medusa (SRD 5.1)", "engraved": "HP 127",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "poison"],
#     "environment": ["arctic", "caves", "desert", "forest", "jungle", "mountain", "plane-of-earth", "urban"],
#     "features": ["fangs", "petrifying gaze", "scaly skin", "snake hair", "victim turning to stone"],
#     "gear": ["bow", "chiton", "snake girdle"],
#     "origin": ["greek", "roman"],
#     "pose": ["striding down a step, forcing a kneeling hoplite to look at her"],
#     "race": ["medusa"],
#     "role": ["spellcaster"],
#     "weapons": ["petrifying gaze", "shortbow", "snake bites"]}}
#  ]}
# ///
