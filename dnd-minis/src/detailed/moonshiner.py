"""Moonshiner (#1805), Small NPC, 25 mm base: a halfling stealing away on tiptoe at the sound of the law, the jug in the
crook of his left arm, a finger at his lips. Behind him the still drips on, straight into the open mouth of a possum that
lies dead drunk on its back under the spout and hugs its tin cup as he hugs the jug.

Straw hat with a bite out of the brim, overalls with one strap undone, patches, rolled trouser legs, bare hairy feet.
Base: swamp mud, copper pot on its fire, the worm in its barrel, an open sack of corn, cattails.

NPC of the Leaning Tavern (`village:swamp_tavern`); the SRD has no moonshiner, so the base carries the Commoner stand-in
(HP 4).
"""
from detailkit import rustmodel

META = {"name": "Moonshiner", "diam": 25.0, "size": "S", "height": 16.5, "color": (150, 128, 92)}
TAGS = {"category": "npc", "race": "halfling", "creature_type": "humanoid", "role": "moonshiner", "armor": "none",
        "weapons": [], "gear": ["jug", "tin cup", "corn sack", "still"],
        "features": ["straw hat with a bite out of it", "overalls", "bare hairy feet", "drunk possum", "copper still",
                     "cattails"],
        "pose": "tiptoeing away with a jug, a finger at his lips"}


def build():
    return rustmodel.build("moonshiner")  # dnd-models/src/models/moonshiner.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/moonshiner.py",
#  "items": [
#   {"id": "detail:moonshiner", "name": "Moonshiner", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 16.5, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["swamp"],
#     "features": ["bare hairy feet", "cattails", "copper still", "drunk possum", "overalls", "straw hat with a bite out of it"],
#     "gear": ["corn sack", "jug", "still", "tin cup"],
#     "pose": ["tiptoeing away with a jug, a finger at his lips"],
#     "race": ["halfling"],
#     "role": ["moonshiner"]}}
#  ]}
# ///
