"""Ogrillon Ogre, Large, 50 mm base (#1149): half orc, half ogre, on the way home from a raid on a farm.

Right boot up on a rock, the battleaxe over the right shoulder, one of its three javelins upright in the left hand with a
stolen ham and an onion on it; the ham has lost a bite already, and the ogrillon looks at the rest of it.

Head, arms, legs and hands are the Ogre's (`kits/ogre.rs`) on a leaner trunk of its own, with a strip of orcish hair tied
to a tail. It wears a kilt of hide strips, a belt with a boss, a studded strap, an iron plate with three spikes on the left
shoulder, wrapped wrists and hide boots tied with thongs. The other two javelins are in a quiver on its back.

Sculpted at the size of the Ogre (about 10 feet) and scaled by 0.86 to a little over 8 feet.

Base (earth): rock, stones, a gnawed bone and a skull.

Size and numbers from the Monster Manual (2024): Large giant, CR 1, AC 12, 52 hit points; battleaxe and three javelins.
Original sculpt.

Conventions: millimeters, Z up, the front is -Y, x > 0 is the left side.
"""
from detailkit import rustmodel

META = {"name": "Ogrillon Ogre", "diam": 50.0, "size": "L", "height": 42.7, "color": (132, 138, 104)}
TAGS = {"category": "monster", "race": "ogrillon", "creature_type": "giant", "role": "brute",
        "weapons": ["battleaxe", "javelin"], "gear": ["quiver", "belt", "shoulder plate", "ham"], "armor": "hide",
        "features": ["tusks", "muscular", "mohawk", "scars"], "pose": "striding home, axe on the shoulder, a ham on a javelin"}
INFO = {}


def build():
    return rustmodel.build("ogrillon_ogre", INFO)  # dnd-models/src/models/ogrillon_ogre.rs


def measure_height(m):
    """Top of the skull above the base top (the hair, the axe and the javelin are higher)."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ogrillon_ogre.py",
#  "items": [
#   {"id": "detail:ogrillon_ogre", "name": "Ogrillon Ogre", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 42.7, "hp": 52, "armor_class": 12, "challenge": 1.0, "stat_block": "Ogrillon Ogre (Monster Manual 2024)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["giant"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "desert", "forest", "grassland", "hills", "mountain", "swamp", "underdark"],
#     "features": ["mohawk", "muscular", "scars", "tusks"],
#     "gear": ["belt", "ham", "quiver", "shoulder plate"],
#     "pose": ["striding home, axe on the shoulder, a ham on a javelin"],
#     "race": ["ogrillon"],
#     "role": ["brute"],
#     "weapons": ["battleaxe", "javelin"]}}
#  ]}
# ///
