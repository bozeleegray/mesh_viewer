"""Allosaurus, Large, 50 mm base: the great hunting theropod of the lost-world plains, a fast,
heavy-skulled predator that pounces on its prey. It strides forward in mid-charge, its body level and
balanced over the hips, its head low and thrust forward with the jaws gaping in a roar. Its tail is held
high behind it and swings to its left so the whole animal fits the base.

Built in the 25 mm frame and scaled x1.85 onto the 50 mm base (as the Giant Owl and Axe Beak are):
- Body: a laterally compressed theropod swept along an S-curved spine from the snout to the tail tip,
  each section a long ellipsoid, deeper than wide, so the chest is a deep keel and the tail a tall blade
  that tapers to a point. A row of low dorsal scutes runs from the neck down the tail.
- Head: a long, narrow box skull with a nasal ridge running back to a triangular lacrimal horn over each
  eye, a shallow antorbital recess, a deep-set eye under a brow, and a lower jaw dropped open about 32
  degrees. Recurved teeth line both jaws; a tongue lies in the floor of the mouth; a throat fold and
  jowl muscle tie the jaw into the neck.
- Arms: short, strong arms held forward under the chest, each with three fingers ending in long hooked
  claws, the thumb claw biggest.
- Legs: a long stride. The left leg reaches forward and plants; the right leg pushes off behind with the
  heel raised. Each leg has a heavy thigh (tied into the tail by the caudofemoral muscle), a muscled
  shin, a long metatarsus, three forward toes with scutes and claws, and a dewclaw.
- Skin: pebbly scales over the whole animal, larger beaded scales on the flanks, and soft cross-banding
  on the back and tail.

Base (earth): a dry plain with a broken rib cage and a long bone from an old kill, two low cycad-fern
fronds, and stones.

SRD 5.1 stat block: Allosaurus, HP 51.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Allosaurus", "diam": 50.0, "size": "L", "height": 20.4, "color": (122, 112, 86)}
TAGS = {"category": "monster", "race": "allosaurus", "creature_type": "beast", "role": "beast",
        "weapons": ["bite", "claws"], "gear": [], "armor": "none",
        "features": ["dinosaur", "theropod", "open jaws", "teeth", "lacrimal horns", "scales", "dorsal scutes",
                     "clawed arms", "bones", "rib cage", "cycad ferns", "stones"],
        "pose": "striding charge, head low with jaws gaping, tail raised and swung to one side"}
INFO = {}


def build():
    return rustmodel.build("allosaurus", INFO)  # dnd-models/src/models/allosaurus.rs


def measure_height(m):
    """Top of the hips / lacrimal horns above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/allosaurus.py",
#  "items": [
#   {"id": "detail:allosaurus", "name": "Allosaurus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 20.4, "hp": 51, "armor_class": 13, "challenge": 2.0, "stat_block": "Allosaurus (SRD 5.2)", "engraved": "HP 51",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["grassland", "jungle"],
#     "features": ["bones", "clawed arms", "cycad ferns", "dinosaur", "dorsal scutes", "lacrimal horns", "open jaws", "rib cage", "scales", "stones", "teeth", "theropod"],
#     "pose": ["striding charge, head low with jaws gaping, tail raised and swung to one side"],
#     "race": ["allosaurus"],
#     "role": ["beast"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
