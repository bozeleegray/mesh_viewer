"""Glyph Carver (#1829), Medium NPC, 25 mm base: cheeks full, he blows the dust out of a finished sign, into the face of a lizard.

He kneels on one knee before an upright slab of glyph blocks, hammer stone resting on his thigh, chisel idle over the raised
knee. The dust curls along the stone and up to the iguana sunning itself on top. One block, low on the slab, is still blank.

The body is posed in the frame B (he faces -y in it, turned to the slab), the torso in T, which leans forward from the hips; the
slab, its glyphs, the dust and the iguana are in S, whose -y is the carved face. The signs are invented, not real writing: each is
a list of strokes and dots in a unit square (`GLYPHS`), cut into its block by `glyph`.

Townsfolk NPC; the SRD has no glyph carver, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Glyph Carver", "diam": 25.0, "size": "M", "height": 18.6, "color": (168, 150, 118)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "stone carver", "armor": "none",
        "gear": ["stone chisel", "hammer stone", "paint pot", "brush", "ear spools"],
        "features": ["puffed cheeks", "topknot", "short cape", "loincloth", "glyph slab", "stone dust", "iguana", "broken tablet"],
        "pose": "kneeling, chisel resting, blowing the dust out of a finished sign and into an iguana's face"}
INFO = {}


def build():
    return rustmodel.build("glyph_carver", INFO)  # dnd-models/src/models/glyph_carver.rs


def measure_height(m):
    """Crown of the head, without the topknot, above the base top."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/glyph_carver.py",
#  "items": [
#   {"id": "detail:glyph_carver", "name": "Glyph Carver", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 18.6, "preview": "dnd-minis/previews/detail/glyph_carver.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["jungle", "urban"],
#     "features": ["broken tablet", "glyph slab", "iguana", "loincloth", "puffed cheeks", "short cape", "stone dust", "topknot"],
#     "gear": ["brush", "ear spools", "hammer stone", "paint pot", "stone chisel"],
#     "pose": ["kneeling, chisel resting, blowing the dust out of a finished sign and into an iguana's face"],
#     "race": ["human"],
#     "role": ["stone carver"]}}
#  ]}
# ///
