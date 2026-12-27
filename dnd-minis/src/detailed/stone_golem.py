"""Stone Golem, Large, 50 mm base: a towering construct of carved, fitted stone blocks striding forward
through a ruined temple, the right fist raised high to smash down, the left arm swinging forward, its
blank mask-like face cut with glowing rune slots.

Body: every part is a bevelled block (`TBox`, a `Box` whose cross-section tapers along its length) laid
along the human kit's joints (`human.solve_pose`, scaled to Large) in a low, wide stance: a massive,
hunched chest block broad at the top with a raised upper back, a waist block, a hip block, upper arms and
thighs narrowing to the joints, forearms and shins widening to the fists and feet, ball joints showing
between them, flared pauldron blocks, broad slab feet. Fists: finger grooves (two broad ones on FDM), a
knuckle ledge, a finger root line and a thumb folded across. Head: a small square helm-like block sunk
low between the shoulders, a heavy brow ledge over two deep eye slots, a straight nose ridge, no mouth, a
helm rim and a notched crest ridge with front volutes. Carving: six deep rune glyphs across the chest
(`GLYPHS`, cut as square-section strokes), a raised rune band round the belt block carved front and sides,
runes down the forearms, block seams across the chest, wandering cracks, chips knocked out of the block
edges, strata lines and a mason's chisel texture, moss clumps in the crevices round the joints.

Base (flagstone): the temple floor with a large toppled, fluted column (flat-ended `Cyl`, a moulded base
and a jagged break), a standing broken drum, a fallen capital and rubble.

Engraved HP 178 (SRD 5.1 Stone Golem).

Conventions: millimetres, Z up, the golem faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Stone Golem", "diam": 50.0, "size": "L", "height": 50.0, "color": (150, 146, 136)}
TAGS = {"category": "monster", "race": "stone golem", "creature_type": "construct", "role": "brute",
        "weapons": ["slam"], "gear": [], "armor": "none",
        "features": ["stone blocks", "runes", "eye slots", "pauldrons"], "pose": "striding, fist raised"}
INFO = {}


def build():
    return rustmodel.build("stone_golem", INFO)  # dnd-models/src/models/stone_golem.rs


def measure_height(m):
    """Top of the head block above the base top (raised fist excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/stone_golem.py",
#  "items": [
#   {"id": "detail:stone_golem", "name": "Stone Golem", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "hp": 178, "armor_class": 17, "challenge": 10.0, "stat_block": "Stone Golem (SRD 5.1)", "engraved": "HP 178",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["bludgeoning"],
#     "environment": ["any"],
#     "features": ["eye slots", "pauldrons", "runes", "stone blocks"],
#     "immunity": ["bludgeoning", "piercing", "poison", "psychic", "slashing"],
#     "pose": ["striding, fist raised"],
#     "race": ["stone golem"],
#     "role": ["brute"],
#     "weapons": ["slam"]}}
#  ]}
# ///
