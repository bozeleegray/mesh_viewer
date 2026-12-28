"""Drow Tutor (#1842), Medium NPC, 25 mm base: a tutor of the Sorcerers' Academy burning a failed exam.

He holds the paper up by its top edge between two fingers, the other fingers fanned, and feeds its corner to a black flame in
his other palm. He does not watch it burn: chin up, one brow raised, he looks down his nose at the student.

Clothes: a floor-length robe (`Robe`, an elliptical profile swept up a gently bent centre line) that opens over a pleated
under-robe, trimmed edges, a sash, wide bell sleeves, a tall flaring collar. Monocle on a cord, hair slicked back into a
narrow braid down the back, wand through the sash, a spell book hanging from a chain.

Base: academy floor with an engraved spell circle, a stack of books carrying a skull inkwell, earlier exams as paper balls.

Village NPC; the SRD has no drow tutor, so the base carries the Mage stand-in (HP 40).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Drow Tutor", "diam": 25.0, "size": "M", "height": 26.4, "color": (112, 98, 146)}
TAGS = {"category": "npc", "race": "drow", "creature_type": "humanoid", "role": "tutor",
        "weapons": ["wand"], "gear": ["exam paper", "monocle", "spell book", "book chain", "skull inkwell", "quill", "books"], "armor": "none",
        "features": ["black flame", "high collar", "narrow braid", "pointed ears", "bell sleeves", "spell circle", "crumpled papers"],
        "pose": "burning a failed exam over a flame in his palm, chin up, looking down at the student"}
INFO = {}


def build():
    return rustmodel.build("drow_tutor", INFO)  # dnd-models/src/models/drow_tutor.rs


def measure_height(m):
    """Top of the hair above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/drow_tutor.py",
#  "items": [
#   {"id": "detail:drow_tutor", "name": "Drow Tutor", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 26.4, "preview": "dnd-minis/previews/detail/drow_tutor.jpg", "hp": 40, "armor_class": 12, "challenge": 6.0, "stat_block": "Mage (SRD 5.1)", "engraved": "HP 40 (Mage)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["underdark", "urban"],
#     "features": ["bell sleeves", "black flame", "crumpled papers", "high collar", "narrow braid", "pointed ears", "spell circle"],
#     "gear": ["book chain", "books", "exam paper", "monocle", "quill", "skull inkwell", "spell book"],
#     "pose": ["burning a failed exam over a flame in his palm, chin up, looking down at the student"],
#     "race": ["drow"],
#     "role": ["tutor"],
#     "weapons": ["wand"]}}
#  ]}
# ///
