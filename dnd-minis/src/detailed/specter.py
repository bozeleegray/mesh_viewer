"""Specter, Medium, 25 mm base: the hate-filled ghost of a murdered soul rising out of a cracked tomb slab,
its gaunt, hollow-eyed body ending at the waist in a twisting plume of mist, both clawed hands reaching
out to grasp, its hair and the rags of its burial shroud streaming back as though in a cold wind, its mouth
open in a soundless scream.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`), emaciated, with no legs:
below the ribs the body narrows into a spiral plume of mist down into the crack in the slab. The plume's
surface is churned by noise and spiral ripples that fade out up into the body. Spiralling bands of vapour
wrap it, and layered wisps (flat `ribbon_ops`) curl off it, swept up and back. Hands: long, open, grasping
claws (`ghoul._hand`). Face: a skull-like cast, with deep orbits under a sharp brow ridge, jutting
cheekbones over hollow cheeks, a nasal cavity for a nose, a long stretched scream with a dropped chin, and
a few teeth. Hair: swept flat over the skull and streaming back in fine, hard-jointed strands, some
splitting into curling wisps. Shroud: flowing ribbons of burial cloth (`ribbon_ops`, smooth sheets of even
thickness from `membrane.membrane_ops` between their two edges, rippling and twisting, each with an
unevenly torn end) stream back from the shoulders and arms, and rags trail from the waist down into the
mist.

Base (flagstone): a crypt floor with a cracked, upheaved tomb slab. Jagged teeth line both broken edges of
a deep dark fissure. A carved border and rows of rune-like inscription are cut into the larger half. There
is rubble, and a toppled funerary urn on a lathe profile (`urn_ops`) with a band round its foot, spilling a
fan of ashes and a few bone fragments.

Engraved HP 22 (SRD 5.1 Specter).

Conventions: millimetres, Z up, the specter faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Specter", "diam": 25.0, "size": "M", "height": 25.0, "color": (190, 200, 210)}
TAGS = {"category": "monster", "race": "specter", "creature_type": "undead", "role": "haunter",
        "weapons": ["life drain"], "gear": [], "armor": "none",
        "features": ["incorporeal", "mist tail", "hollow eyes", "floating hair", "shroud"], "pose": "rising from a tomb, reaching"}
INFO = {}


def build():
    return rustmodel.build("specter", INFO)  # dnd-models/src/models/specter.rs


def measure_height(m):
    """Crown of the head above the base top (floating hair excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/specter.py",
#  "items": [
#   {"id": "detail:specter", "name": "Specter", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/specter.jpg", "hp": 22, "armor_class": 12, "challenge": 1.0, "stat_block": "Specter (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic"],
#     "environment": ["ruins", "shadowfell", "tomb", "underdark", "urban"],
#     "features": ["floating hair", "hollow eyes", "incorporeal", "mist tail", "shroud"],
#     "immunity": ["necrotic", "poison"],
#     "pose": ["rising from a tomb, reaching"],
#     "race": ["specter"],
#     "resistance": ["acid", "bludgeoning", "cold", "fire", "lightning", "piercing", "slashing", "thunder"],
#     "role": ["haunter"],
#     "weapons": ["life drain"]}}
#  ]}
# ///
