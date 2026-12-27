"""Phase Spider, Large, 50 mm base: a giant, long-legged spider stepping out of the Ethereal Plane through
a shimmering rift in the air above a cavern floor, its front half solid and lunging with dripping fangs
bared, its abdomen and hind legs passing into the rift and gone, its shell cracking and breaking up into
shards and wisps where it crosses.

Body: a cephalothorax and a long, tapering abdomen, hairy and patterned with the Giant Spider's heart mark
and chevrons (`giant_spider._abdomen_relief`, `_abdomen_hair`). Eight legs are posed by forward kinematics
(`giant_spider._limb_points`) and built as the Giant Spider's podomeres (`_limb_ops`, pinched at the hinges,
with a pile of hair) with rows of spines (`_spines`), the front legs raised to strike. Head: glassy rimmed
eye lenses, hairy chelicerae, long curved fangs dripping venom, two pedipalps. Rift: a filled, shimmering
membrane of energy (a `Func` disc) with rippling rings, a ragged, flickering rim and crackling arcs. The
body past its plane is gone. Cracks break up the abdomen as it nears the rift, and shards and wisps of the
body stream into it.

Base (rocky): a cavern floor with rocks and stalagmites, web sheets (`membrane_ops`) slung between the rocks
and strung with radial and spiral threads, and a cocooned victim.

Engraved HP 32 (SRD 5.1 Phase Spider).

Conventions: millimetres, Z up, the spider faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Phase Spider", "diam": 50.0, "size": "L", "height": 30.0, "color": (90, 80, 110)}
TAGS = {"category": "monster", "race": "phase spider", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite"], "gear": [], "armor": "none",
        "features": ["eight legs", "fangs", "ethereal rift", "many eyes"], "pose": "lunging out of a rift"}
INFO = {}


def build():
    return rustmodel.build("phase_spider", INFO)  # dnd-models/src/models/phase_spider.rs


def measure_height(m):
    """Top of the cephalothorax above the base top (legs and rift excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/phase_spider.py",
#  "items": [
#   {"id": "detail:phase_spider", "name": "Phase Spider", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/phase_spider.jpg", "hp": 32, "armor_class": 13, "challenge": 3.0, "stat_block": "Phase Spider (SRD 5.1)", "engraved": "HP 32",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["astral-plane", "caves", "ethereal-plane", "feywild", "forest", "grassland", "hills", "mountain", "ruins", "shadowfell", "underdark", "urban"],
#     "features": ["eight legs", "ethereal rift", "fangs", "many eyes"],
#     "pose": ["lunging out of a rift"],
#     "race": ["phase spider"],
#     "role": ["ambusher"],
#     "weapons": ["bite"]}}
#  ]}
# ///
