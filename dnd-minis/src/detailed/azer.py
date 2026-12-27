"""Azer, Medium, 25 mm base: a stocky dwarf-like being of living bronze striding across a forge floor of
cracked basalt, a heavy warhammer raised over its right shoulder and a round bronze shield on its left
arm. Its hair and beard are a mane of flames, its body is smooth, plated metal with riveted seams, and
it wears only a short kilt of bronze scales and a wide belt.

Body on the human kit with the Dwarf proportions (`dwarf.DWARF`: short, broad, a large head) and the
dwarven face (`dwarf.dwarf_face_ops`: heavy brow, bulbous nose, broad cheekbones). Metal: plate seams cut
round the chest, upper arms and thighs with rivets along them. Fire: the Flameskull's licking flames
(`flameskull.lick`) as a mane streaming up and back off the scalp and a forked beard of flames. Kilt: a
skirt of overlapping scale rows below the wide belt (`dwarf.wide_belt`). Warhammer: a long haft with a
squared, flanged head and a back spike. Shield: the Human Fighter's round shield (`human_fighter.shield`).

Base (rocky): a forge floor of cracked basalt slabs with glowing seams (raised rims), an anvil and a
scatter of hammered ingots.

Engraved HP 39 (SRD 5.1 Azer).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Azer", "diam": 25.0, "size": "M", "height": 22.0, "color": (176, 120, 64)}
TAGS = {"category": "monster", "race": "azer", "creature_type": "elemental", "role": "warrior",
        "weapons": ["warhammer"], "gear": ["shield", "belt", "anvil"], "armor": "scale",
        "features": ["bronze body", "flaming hair", "flaming beard", "riveted seams"], "pose": "striding, hammer raised"}
INFO = {}


def build():
    return rustmodel.build("azer", INFO)  # dnd-models/src/models/azer.rs


def measure_height(m):
    """Top of the head above the base top (flames excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/azer.py",
#  "items": [
#   {"id": "detail:azer", "name": "Azer", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/azer.jpg", "hp": 39, "armor_class": 15, "challenge": 2.0, "stat_block": "Azer (SRD 5.1)", "engraved": "HP 39",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning", "fire"],
#     "environment": ["caves", "plane-of-fire"],
#     "features": ["bronze body", "flaming beard", "flaming hair", "riveted seams"],
#     "gear": ["anvil", "belt", "shield"],
#     "immunity": ["fire", "poison"],
#     "pose": ["striding, hammer raised"],
#     "race": ["azer"],
#     "role": ["warrior"],
#     "weapons": ["warhammer"]}}
#  ]}
# ///
