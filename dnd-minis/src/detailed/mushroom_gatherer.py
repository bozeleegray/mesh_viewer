"""Mushroom Gatherer (#1766), Small gnome on a 25 mm base, a new NPC: squatting in a ring of toadstools, he sniffs the one he
has just cut and has his doubts.

The answers are all round him. At his feet a mouse is eating a piece of the same mushroom, and a snail has taken his red cap,
patched with round pale spots, for another. One eye shut, the other brow raised, a big nose over the mushroom; beard,
upturned moustache, pointed ears, a patched vest that does not meet over the belly. The hooked mushroom knife is in his left
hand, a wicker basket of ceps hangs from that forearm and stands on the ground. Base: cushions of moss, ten toadstools in a
ring with a gap and a cut stub at the front, his field book open beside it: the toadstool drawn on one page, a question mark
on the other. He belongs to the Mushroom House of the forest village.

Engraved HP 4 (Commoner), the townsfolk stand-in: SRD 5.1 has no mushroom gatherer.

Conventions: millimeters, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Mushroom Gatherer", "diam": 25.0, "size": "S", "height": 22.7, "color": (158, 66, 52)}
TAGS = {"category": "npc", "race": "gnome", "creature_type": "humanoid", "role": "mushroom gatherer", "armor": "none",
        "weapons": ["knife"],
        "gear": ["mushroom knife", "wicker basket", "field book", "pencil"],
        "features": ["pointed cap", "big nose", "beard", "patched vest", "toadstool ring", "snail", "mouse", "moss"],
        "pose": "squatting, sniffing a mushroom"}


def build():
    return rustmodel.build("mushroom_gatherer")  # dnd-models/src/models/mushroom_gatherer.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mushroom_gatherer.py",
#  "items": [
#   {"id": "detail:mushroom_gatherer", "name": "Mushroom Gatherer", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 22.7, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest"],
#     "features": ["beard", "big nose", "moss", "mouse", "patched vest", "pointed cap", "snail", "toadstool ring"],
#     "gear": ["field book", "mushroom knife", "pencil", "wicker basket"],
#     "pose": ["squatting, sniffing a mushroom"],
#     "race": ["gnome"],
#     "role": ["mushroom gatherer"],
#     "theme": ["mushroom"],
#     "weapons": ["knife"]}}
#  ]}
# ///
