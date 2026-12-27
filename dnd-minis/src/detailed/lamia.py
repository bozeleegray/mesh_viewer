"""Lamia, Large, 50 mm base: a seductive desert fiend with the body of a great lion and the upper body of a
woman rising from its shoulders, prowling over a ruined desert shrine. She holds a curved dagger raised
in her right hand and beckons with a crooked finger of her left. Long hair falls down her back, and jewellery and a
draped sash adorn her.

Lion body, legs, paws and tail on the Lion / Androsphinx kit (built in the 25 mm frame and scaled x1.9
onto the 50 mm base, like the Androsphinx): ribcage, shoulders, haunches, the wolf-kit legs and paws,
with muscle masses over them (scapula ridge, triceps, chest, biceps femoris, quadriceps), hooked claws
unsheathed on the raised forepaw, and an S-curled tail ending in a flame-shaped tuft of locks. Upper body
on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`, no legs) with a lengthened
torso, its hips blended broadly into the lion's chest under a two-row fur ruff, a belt of coins at the
join, a draped sash, arm rings, a fine circlet hugging the brow with a jewel; refined face (arched
brows, cheekbones, a neat chin), a centre parting and twelve separate, wavy locks down her back. Dagger:
a curved blade (`human.Blade` along a bent spine) with a swept guard, a wrapped grip and a disc pommel.
The beckoning left hand is built here: palm up, the index finger extended and crooked, the others curled.

Base (rocky): a sandy desert shrine with a toppled idol head carved with a face (brow, eyes, nose, lips,
a headband and a pleated headcloth), a fluted pillar broken off at a slant, wind ripples in the sand
and piles of coins.

Engraved HP 97 (SRD 5.1 Lamia).

Conventions: millimetres, Z up, the lamia faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Lamia", "diam": 50.0, "size": "L", "height": 36.0, "color": (196, 160, 112)}
TAGS = {"category": "monster", "race": "lamia", "creature_type": "monstrosity", "role": "deceiver",
        "weapons": ["dagger", "claws"], "gear": ["dagger", "jewellery", "sash"], "armor": "none",
        "features": ["lion body", "woman's torso", "long hair", "circlet", "tail"], "pose": "prowling, dagger raised, beckoning"}
INFO = {}


def build():
    return rustmodel.build("lamia", INFO)  # dnd-models/src/models/lamia.rs


def measure_height(m):
    """Crown of the head above the base top (raised dagger excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lamia.py",
#  "items": [
#   {"id": "detail:lamia", "name": "Lamia", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/lamia.jpg", "hp": 97, "armor_class": 13, "challenge": 4.0, "stat_block": "Lamia (SRD 5.1)", "engraved": "HP 97",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["abyss", "desert", "grassland", "hills"],
#     "features": ["circlet", "lion body", "long hair", "tail", "woman's torso"],
#     "gear": ["dagger", "jewellery", "sash"],
#     "origin": ["greek", "roman"],
#     "pose": ["prowling, dagger raised, beckoning"],
#     "race": ["lamia"],
#     "role": ["deceiver"],
#     "weapons": ["claws", "dagger"]}}
#  ]}
# ///
