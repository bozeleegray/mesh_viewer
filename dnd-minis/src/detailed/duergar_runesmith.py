"""Duergar Runesmith (#1834), Medium NPC, 25 mm base: a gray dwarf burning the last rune into the blade of an axe.

- Pose: bent over the anvil, the left hand steadying the haft, the right leaning on the rune iron; the glow of the
  magma lights the face from below.
- Dress: bald, a rune cut into the scalp, long ears with rings; white beard in three tails shut in iron clasps; apron of
  thick overlapping slabs, riveted, its straps crossed on the bare back; iron-bound cuffs, iron-capped boots.
- Gear: rune iron, bearded axe with two runes finished, tongs through a belt loop, pouch.
- Base: anvil of a broken basalt column with an iron plate let in, a crack of magma with a spare iron heating in it,
  basalt columns with a hammer, a stone trough of quenched blades.

Hit points of the SRD 5.1 Duergar. Belongs to the Magma Forge (`village:ud_lava_forge`).
Conventions: millimetres, Z up above the base top, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Duergar Runesmith", "diam": 25.0, "size": "M", "height": 21.0, "color": (138, 138, 146)}
TAGS = {"category": "npc", "race": "duergar", "creature_type": "humanoid", "role": "smith",
        "weapons": ["axe"], "gear": ["rune iron", "axe", "tongs", "apron", "pouch"], "armor": "none",
        "features": ["bald", "beard in iron clasps", "runes", "basalt anvil", "magma crack", "quenched blades"],
        "pose": "bent over the anvil, pressing a rune iron to an axe blade"}
INFO = {}


def build():
    return rustmodel.build("duergar_runesmith", INFO)  # dnd-models/src/models/duergar_runesmith.rs


def measure_height(m):
    """Top of the scalp above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/duergar_runesmith.py",
#  "items": [
#   {"id": "detail:duergar_runesmith", "name": "Duergar Runesmith", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/duergar_runesmith.jpg", "hp": 26, "armor_class": 16, "challenge": 1.0, "stat_block": "Duergar (SRD 5.1)", "engraved": "HP 26 (Duergar)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["underdark", "urban"],
#     "features": ["bald", "basalt anvil", "beard in iron clasps", "magma crack", "quenched blades", "runes"],
#     "gear": ["apron", "axe", "pouch", "rune iron", "tongs"],
#     "pose": ["bent over the anvil, pressing a rune iron to an axe blade"],
#     "race": ["duergar"],
#     "resistance": ["poison"],
#     "role": ["smith"],
#     "weapons": ["axe"]}}
#  ]}
# ///
