"""Quasit, Tiny, 25 mm base: a summoner's binding jar has failed. The demon squeezes out of its neck, one foot kicked
through the wall and planted on the floor, the other clawed into the shoulder of the jar. It bites its contract in two;
one half hangs from its teeth, the other from its right fist. The left hand swings up the lid with the seal.
Quasit: warty toad skin, a paunch over the lip of the jar, ribs, spurs on elbows and heels, a ridge of spines, a tail
round the jar to a barb. Slit eyes under a scowl, a grin of interlocking needles, long cupped ears, ringed horns.
Jar: turned clay with signs in a raised band, cracks that run from the hole, a snapped chain with its padlock.
Base (flagstone): the painted circle with its signs, four burning candles and one kicked over, shards, the summoner's
hat and snapped wand. FDM has smooth horns, four teeth, a coarser chain and no signs on the floor.
Engraved HP 7 (SRD 5.1 Quasit).

Conventions: millimetres, Z up, the quasit faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Quasit", "diam": 25.0, "size": "S", "height": 17.8, "color": (104, 138, 86)}
TAGS = {"category": "monster", "race": "quasit", "creature_type": "fiend", "role": "trickster",
        "weapons": ["claws"], "gear": ["binding jar", "contract", "chain", "candles", "wizard hat", "wand"], "armor": "none",
        "features": ["warts", "horns", "pointed ears", "claws", "fangs", "tail", "barbed tail", "dorsal ridge",
                     "broken jar", "torn contract", "summoning circle", "padlock"],
        "pose": "bursting out of a jar, tearing a contract with its teeth"}
INFO = {}


def build():
    return rustmodel.build("quasit", INFO)  # dnd-models/src/models/quasit.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/quasit.py",
#  "items": [
#   {"id": "detail:quasit", "name": "Quasit", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 17.8, "preview": "dnd-minis/previews/detail/quasit.jpg", "hp": 7, "armor_class": 13, "challenge": 1.0, "stat_block": "Quasit (SRD 5.1)", "engraved": "HP 7",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing"],
#     "environment": ["abyss"],
#     "features": ["barbed tail", "broken jar", "claws", "dorsal ridge", "fangs", "horns", "padlock", "pointed ears", "summoning circle", "tail", "torn contract", "warts"],
#     "gear": ["binding jar", "candles", "chain", "contract", "wand", "wizard hat"],
#     "immunity": ["poison"],
#     "pose": ["bursting out of a jar, tearing a contract with its teeth"],
#     "race": ["quasit"],
#     "resistance": ["bludgeoning", "cold", "fire", "lightning", "piercing", "slashing"],
#     "role": ["trickster"],
#     "weapons": ["claws"]}}
#  ]}
# ///
