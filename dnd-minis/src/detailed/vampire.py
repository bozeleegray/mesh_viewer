"""Vampire, Medium, 25 mm base: an undead noble rising to strike in a crypt, the left arm flung up and
out holding the edge of its great cape so it spreads behind like a wing, the right hand reaching
forward, fingers hooked into long-nailed claws, lips drawn back from the fangs.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `boot_ops`, `head_ops`):
tall and slender. Dress: a coat cut away from the waist front to the sides and falling round the hips to
tails split by a vent at the back (`membrane.membrane_ops` panels with a faced front edge), a waist seam,
turned-back cuffs, a waistcoat with a row of buttons, a jabot of pleated tiers cascading down the chest
under a brooch, close trousers into tall boots. The cape (`membrane.membrane_ops`) hangs from both
shoulders, the left edge carried up and out by the raised fist, billowing behind and pooling on the
floor, with drape folds radiating from the fist over its outer face (placed by probing the field for the
rearmost solid) and a rolled lining edge down both free edges; a high stiff collar flares up behind the
head with a rolled edge. Head: slicked-back hair (`HairCap`, a shell over the cranium cut along a clean
hairline with a widow's peak) with combed strands, pointed ears, a sharp brow, hollow cheeks, a long
straight nose, the mouth open on two long fangs. Clawed right hand (`ghoul._hand`) with long nails and a
signet ring.

Base (flagstone): a crypt floor with a cracked coffin lid lying behind, a toppled goblet and three
candles with wax drips and flames.

Engraved HP 144 (SRD 5.1 Vampire).

Conventions: millimetres, Z up, the vampire faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Vampire", "diam": 25.0, "size": "M", "height": 25.0, "color": (96, 84, 104)}
TAGS = {"category": "monster", "race": "vampire", "creature_type": "undead", "role": "noble",
        "weapons": ["claws", "bite"], "gear": ["cape", "coat", "boots", "brooch", "coffin lid", "goblet"],
        "armor": "none", "features": ["fangs", "high collar", "widow's peak", "pointed ears", "claws"],
        "pose": "cape flung out, claw reaching"}
INFO = {}


def build():
    return rustmodel.build("vampire", INFO)  # dnd-models/src/models/vampire.rs


def measure_height(m):
    """Crown of the head above the base top (collar and raised hand excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/vampire.py",
#  "items": [
#   {"id": "detail:vampire", "name": "Vampire", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/vampire.jpg", "hp": 144, "armor_class": 16, "challenge": 13.0, "stat_block": "Vampire (SRD 5.1)", "engraved": "HP 144",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["bludgeoning", "necrotic", "piercing"],
#     "environment": ["forest", "hills", "mountain", "ruins", "shadowfell", "tomb", "urban"],
#     "features": ["claws", "fangs", "high collar", "pointed ears", "widow's peak"],
#     "gear": ["boots", "brooch", "cape", "coat", "coffin lid", "goblet"],
#     "origin": ["slavic"],
#     "pose": ["cape flung out, claw reaching"],
#     "race": ["vampire"],
#     "resistance": ["bludgeoning", "necrotic", "piercing", "slashing"],
#     "role": ["noble"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
