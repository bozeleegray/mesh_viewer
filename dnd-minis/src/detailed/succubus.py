"""Succubus, Medium, 25 mm base: the fiend at the end of the masquerade. She has just taken off the face she wore to it:
the left hand holds the mask, a mild mortal face on a stick, beside her own; the right hand beckons, palm up.

Kept distinct from the Incubus (a nobleman with cane and goblet): a ball gown with a train, wings raised, and the
disguise itself as the prop (the stat block lets the fiend change its shape and charm its victim).

Head: open, slanted eyes under arched brows, high cheekbones, a smile, pointed ears, ridged horns that curve back and up,
and waved hair parted in the middle that falls behind the shoulders.
Gown: a laced bodice with a high standing collar at the back, long sleeves that end in a point, a jeweled girdle, and a
pleated skirt whose train spills down the steps. The left foot steps out from under the hem.
Wings: bat wings raised behind her, each with an arm, a thumb claw and three finger bones, the skin between them hollowed
and scalloped (`membrane.membrane_ops`). Tail: from under the train round her right side, lifting to a spade tip.

Base: two worn round steps on a flagged ballroom floor, with what is left of her last partner: a knight's great helm and
sword, laid down of his own accord, and his empty goblet; rose petals on the steps.

Engraved HP 71 (SRD 5.2 Succubus). The pose, dress and scene are original.

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Succubus", "diam": 25.0, "size": "M", "height": 26.5, "color": (138, 58, 76)}
TAGS = {"category": "monster", "race": "succubus", "creature_type": "fiend", "role": "tempter",
        "weapons": ["claws", "charm"], "gear": ["gown", "mask", "girdle", "helmet", "sword", "goblet"], "armor": "none",
        "features": ["bat wings", "curved horns", "barbed tail", "long hair", "standing collar", "steps", "rose petals"],
        "pose": "standing on a stair, mask lowered in one hand, the other beckoning"}
INFO = {}


def build():
    return rustmodel.build("succubus", INFO)  # dnd-models/src/models/succubus.rs


def measure_height(m):
    """Crown of the head above the base top (horns and wings excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/succubus.py",
#  "items": [
#   {"id": "detail:succubus", "name": "Succubus", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.5, "preview": "dnd-minis/previews/detail/succubus.jpg", "hp": 71, "armor_class": 15, "challenge": 4.0, "stat_block": "Succubus (SRD 5.2)", "engraved": "HP 71",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["psychic"],
#     "environment": ["any"],
#     "features": ["barbed tail", "bat wings", "curved horns", "long hair", "rose petals", "standing collar", "steps"],
#     "gear": ["girdle", "goblet", "gown", "helmet", "mask", "sword"],
#     "pose": ["standing on a stair, mask lowered in one hand, the other beckoning"],
#     "race": ["succubus"],
#     "resistance": ["cold", "fire", "poison", "psychic"],
#     "role": ["tempter"],
#     "weapons": ["charm", "claws"]}}
#  ]}
# ///
