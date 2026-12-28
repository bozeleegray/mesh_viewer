"""Tomb Robber (#1756), Small NPC, 25 mm base: a goblin woman on tiptoe at an altar plinth, lifting a cat idol off its
plate with her left hand while the right lowers a bag of sand into its place, tongue between her teeth.

She is modelled facing -Y with the plinth dead ahead, and the finished figure is turned `TURN` degrees about the middle
of the base, so that the front view shows her, the idol and the bag side by side.

Head: a long-nosed goblin face with wide eyes, brows raised, under an oversized pith cap tipped back off the brow, with a
band, seams, a stitched patch and a dart from an earlier trap still stuck in it. A braid hangs down her back.

Clothes: loose shirt with rolled sleeves, an open leather vest, baggy breeches tied at the knee, cloth wraps round the shins.
Gear: rope wound round the body from the right shoulder to the left hip, tool belt with buckle, pouch and grapnel,
a pry bar pushed through the belt behind.

Base (temple floor): worn flagstones under drifted sand, a carved plinth with a relief on each side, a raised
pressure plate just short of her toes, a half-buried skull, a lit torch stood in a broken jar.

Townsfolk NPC; the SRD has no tomb robber, so the base carries the Bandit stand-in (HP 11).

Conventions: millimetres, Z up, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Tomb Robber", "diam": 25.0, "size": "S", "height": 19.7, "color": (150, 122, 84)}
TAGS = {"category": "npc", "race": "goblin", "creature_type": "humanoid", "role": "tomb robber",
        "weapons": ["pry bar"], "gear": ["cat idol", "sandbag", "rope", "grapnel", "torch", "belt", "pouch"], "armor": "leather",
        "features": ["goblin woman", "pith cap", "pointed ears", "braid", "tongue out", "carved plinth", "pressure plate", "skull"],
        "pose": "on tiptoe, swapping an idol for a bag of sand"}
INFO = {}


def build():
    return rustmodel.build("tomb_robber", INFO)  # dnd-models/src/models/tomb_robber.rs


def measure_height(m):
    """Top of the cap above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tomb_robber.py",
#  "items": [
#   {"id": "detail:tomb_robber", "name": "Tomb Robber", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 19.7, "preview": "dnd-minis/previews/detail/tomb_robber.jpg", "hp": 11, "armor_class": 12, "challenge": 0.125, "stat_block": "Bandit (SRD 5.1)", "engraved": "HP 11 (Bandit)",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["desert", "temple", "urban"],
#     "features": ["braid", "carved plinth", "goblin woman", "pith cap", "pointed ears", "pressure plate", "skull", "tongue out"],
#     "gear": ["belt", "cat idol", "grapnel", "pouch", "rope", "sandbag", "torch"],
#     "pose": ["on tiptoe, swapping an idol for a bag of sand"],
#     "race": ["goblin"],
#     "role": ["tomb robber"],
#     "weapons": ["pry bar"]}}
#  ]}
# ///
