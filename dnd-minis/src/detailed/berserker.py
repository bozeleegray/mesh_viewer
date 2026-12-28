"""Berserker (#1047), Medium, 25 mm base: a northern bear-warrior gone over into the rage.

- Pose: storming over a beaten foe's shield, the left foot stamping it into the mud; the greataxe swung back and up in the
  right fist, the left hand thrown out, open, daring the next one. He is roaring. He has not noticed the two arrows.
- Bear pelt: the bear's upper jaw juts over his brow, its fangs hang above his eyes, the forepaws lie over his
  shoulders with the claws on his chest, and the hide streams out behind him.
- Bare torso with a long scar across it, a forked, braided beard, arm rings, leather bracers, a fur kilt on a broad belt
  with a ring buckle, a drinking horn at the hip, cloth leg wraps and low boots.
- Greataxe: a broad bearded blade, a spike behind the eye, a bound grip.
- Base: heath with stones, the round shield split to the boss, a dropped helmet, a broken spear.

FDM: thicker hide, haft, fingers and beard; the plain lock fur; no teeth in the man's mouth.

SRD 5.2 (CC-BY-4.0) gives the size, hit points and weapon. The sculpt is an original design. Limbs are the swept sections of
the Ghoul, the face is the human kit's, the fur is the Bugbear's, the arrows and stones are the Knight's.

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. Heights are above the base top.
"""
from detailkit import rustmodel

META = {"name": "Berserker", "diam": 25.0, "size": "M", "height": 23.6, "color": (158, 126, 104)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "berserker",
        "weapons": ["greataxe"], "gear": ["bear pelt", "arm rings", "bracers", "ring belt", "drinking horn", "leg wraps", "split shield",
        "broken spear", "helmet"], "armor": "hide",
        "features": ["bear-head hood", "braided beard", "open mouth", "scars", "muscular", "arrow wounds"],
        "pose": "storming over a fallen shield, greataxe swung back, left hand thrown out, roaring"}
INFO = {}


def build():
    return rustmodel.build("berserker", INFO)  # dnd-models/src/models/berserker.rs


def measure_height(m):
    """Ears of the bear's head above the base top (the axe rises beside it)."""
    return INFO["ears"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/berserker.py",
#  "items": [
#   {"id": "detail:berserker", "name": "Berserker", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.6, "preview": "dnd-minis/previews/detail/berserker.jpg", "hp": 67, "armor_class": 13, "challenge": 2.0, "stat_block": "Berserker (SRD 5.1)", "engraved": "HP 67",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "damage": ["slashing"],
#     "environment": ["arctic", "forest", "mountain"],
#     "features": ["arrow wounds", "bear-head hood", "braided beard", "muscular", "open mouth", "scars"],
#     "gear": ["arm rings", "bear pelt", "bracers", "broken spear", "drinking horn", "helmet", "leg wraps", "ring belt", "split shield"],
#     "pose": ["storming over a fallen shield, greataxe swung back, left hand thrown out, roaring"],
#     "race": ["human"],
#     "role": ["berserker"],
#     "weapons": ["greataxe"]}}
#  ]}
# ///
