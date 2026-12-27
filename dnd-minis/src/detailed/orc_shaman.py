"""Orc Shaman, Medium, 25 mm base: a scarred, heavy-set orc spirit-caller standing among standing stones,
a totem staff topped with a tusked boar skull and hanging fetishes planted beside it, the other hand raised
with a lick of spirit-fire, a headdress of horns and bone over its brow and a wolf-pelt mantle on its
shoulders.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `boot_ops`), broad and heavy.
Head: the Orc Warrior's head (`orc_warrior.head_ops`: heavy brow, massive jaw, broad flat nose, deep-set
eyes, lower tusks, long ears) under a headdress: a band of bone beads with two curved horns and a fan of
bone spikes. Gear: a wolf-pelt mantle (a hide over the shoulders with the wolf's head on one shoulder),
a necklace of tusks and finger bones, a hide kilt with a belt and pouches, fur leg wraps. Staff: a gnarled
shaft wound with cord, topped with a boar skull (`parts.skull_ops` with tusks), hanging feathers and bone
charms. Fire: the Imp's licking flame (`imp._flame_ops`) on the raised palm.

Base (rocky): two small standing stones carved with spirals, a ring of pebbles and a smoking brazier.

Generic orc spellcaster (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Orc Shaman", "diam": 25.0, "size": "M", "height": 24.0, "color": (104, 124, 82)}
TAGS = {"category": "monster", "race": "orc", "creature_type": "humanoid", "role": "caster",
        "weapons": ["totem staff", "spirit-fire"], "gear": ["wolf pelt", "bone headdress", "necklace", "pouches"], "armor": "hide",
        "features": ["tusks", "pointed ears", "horns headdress", "flames"], "pose": "standing, hand raised with fire"}
INFO = {}


def build():
    return rustmodel.build("orc_shaman", INFO)  # dnd-models/src/models/orc_shaman.rs


def measure_height(m):
    """Top of the head above the base top (headdress and staff excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/orc_shaman.py",
#  "items": [
#   {"id": "detail:orc_shaman", "name": "Orc Shaman", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/orc_shaman.jpg", "hp_note": "Orc caster", "engraved": "Orc caster",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "environment": ["arctic", "forest", "grassland", "hills", "mountain", "swamp", "underdark"],
#     "features": ["flames", "horns headdress", "pointed ears", "tusks"],
#     "gear": ["bone headdress", "necklace", "pouches", "wolf pelt"],
#     "origin": ["britannic"],
#     "pose": ["standing, hand raised with fire"],
#     "race": ["orc"],
#     "role": ["caster"],
#     "weapons": ["spirit-fire", "totem staff"]}}
#  ]}
# ///
