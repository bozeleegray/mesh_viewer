"""Skald (#1774), Medium NPC, 25 mm base: the last verse in the mead hall. She has climbed from the bench onto the table, one
boot among the plates, the harp propped on her hip, and flings out the arm with the drinking horn. The mead goes on ahead of
the story, and a mouse that came for the crumbs has forgotten to eat.

Human woman, mouth wide open in the song, brows raised, three strokes of paint on each cheek; a plait laid round her head
and two long ones, one over her breast, one thrown back by the turn of her head. Woolen cloak with wolf fur round the
shoulders and down both edges, apron dress with two oval brooches and strings of beads, corded belt, boots. Small harp with
a bowed pillar that ends in a raven's head; horn with a metal rim and tip. Base: end of a hall table on its trestles, a
bench, a plate with a joint of meat, a tipped mug whose beer runs over the edge, a gnawed bone and rushes on the planks.

Townsfolk NPC of the Mead Hall (`village:mtn_mead_hall`); the SRD has no skald, so the base carries the Commoner stand-in
(HP 4).
"""
from detailkit import rustmodel

META = {"name": "Skald", "diam": 25.0, "size": "M", "height": 42.0, "color": (146, 112, 84)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "skald", "armor": "none", "weapons": [],
        "gear": ["harp", "drinking horn", "wolf-trimmed cloak", "oval brooches", "beads"],
        "features": ["long plaits", "painted cheeks", "open mouth", "splashing mead", "raven's head on the harp",
                     "mouse with a crumb", "table and bench", "tipped mug"],
        "pose": "one boot on the table, harp on the hip, drinking horn flung out"}


def build():
    return rustmodel.build("skald")  # dnd-models/src/models/skald.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/skald.py",
#  "items": [
#   {"id": "detail:skald", "name": "Skald", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 42.0, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["mountain"],
#     "features": ["long plaits", "mouse with a crumb", "open mouth", "painted cheeks", "raven's head on the harp", "splashing mead", "table and bench", "tipped mug"],
#     "gear": ["beads", "drinking horn", "harp", "oval brooches", "wolf-trimmed cloak"],
#     "pose": ["one boot on the table, harp on the hip, drinking horn flung out"],
#     "race": ["human"],
#     "role": ["skald"]}}
#  ]}
# ///
