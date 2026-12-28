"""Temple Abbot (#1808), Medium NPC, 25 mm base: an old abbot due to strike the wooden fish, and the cat asleep on it.

He sits on his heels on a round cushion, mallet up, the other hand held upright in greeting with his beads over it, and looks
down at the cat with one long eyebrow raised. He will wait.

Clothes: `Robe` is one distance function of elliptical rows for the torso; the patched stole over his left shoulder is relief on
it, bounded by a slanting plane. The lap is a union of thighs and spread cloth; `sleeve` hangs each wide cuff off the forearm.

Base: temple floorboards with the wooden fish drum on its own cushion, a tripod incense burner with a curl of smoke, the ringed
staff leaning on his shoulder, and what the cat left of the offering.

Townsfolk NPC; the SRD has no temple abbot, so the base carries the Priest stand-in (HP 27).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Temple Abbot", "diam": 25.0, "size": "M", "height": 20.0, "color": (176, 122, 62)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "abbot", "armor": "none",
        "gear": ["mallet", "prayer beads", "ringed staff", "wooden fish drum", "incense burner"],
        "features": ["shaved head", "long eyebrows", "patched stole", "sleeping cat", "round cushion", "incense smoke", "fish bones"],
        "pose": "seated on his heels, mallet lifted, waiting for the cat asleep on his drum to wake"}
INFO = {}


def build():
    return rustmodel.build("temple_abbot", INFO)  # dnd-models/src/models/temple_abbot.rs


def measure_height(m):
    """Crown of the shaved head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/temple_abbot.py",
#  "items": [
#   {"id": "detail:temple_abbot", "name": "Temple Abbot", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/temple_abbot.jpg", "hp": 27, "armor_class": 13, "challenge": 2.0, "stat_block": "Priest (SRD 5.1)", "engraved": "HP 27 (Priest)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["temple", "urban"],
#     "features": ["fish bones", "incense smoke", "long eyebrows", "patched stole", "round cushion", "shaved head", "sleeping cat"],
#     "gear": ["incense burner", "mallet", "prayer beads", "ringed staff", "wooden fish drum"],
#     "pose": ["seated on his heels, mallet lifted, waiting for the cat asleep on his drum to wake"],
#     "race": ["human"],
#     "role": ["abbot"]}}
#  ]}
# ///
