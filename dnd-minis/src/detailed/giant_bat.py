"""Giant Bat (#70), Medium, 25 mm base: a big carnivorous bat (spectral-bat / flying-fox build) swoops
onto a stalagmite, wings raised in a V, mouth open in a screech.

Realism pass: the wing is a hand. A short, thick humerus runs back and out from the shoulder to the
elbow, the long forearm runs forward and up to the wrist; the clawed thumb sits on the leading edge
at the wrist and digits 2-5 radiate from it, each a long metacarpal and two phalanges with knuckle
swellings, bowed a little toward the underside, digit 2 short along the leading edge, digit 3 to the
wing tip, 4 and 5 spread back. The membrane (propatagium in front of the arm, chiropatagium between
the digits, plagiopatagium from the forearm and fifth digit to the ankle, uropatagium between the
legs with the calcar and a short tail) is a smooth, finely sampled sheet, cupped between the bones,
with a scalloped trailing edge between the finger tips and a slightly thickened rim; fine elastin
stretch lines run across it between the digits and branching veins run out from the body. The membrane
is at least 0.85 mm thick (1.1 mm with --fdm). Compact, deep-chested body with short directional lock
fur, a denser mantle and ruff over the shoulders and nape; a long, pointed muzzle with a lancet nose
leaf over a horseshoe, nostrils, lips, an open mouth with long upper and lower canines, incisors and
cheek teeth; small beady eyes; large rounded ears ribbed across the inside, with a pointed tragus.
Hind legs turned out at the knee, the five-toed hind feet hooking their claws over the stalagmite tip.
The stalagmite rises from a cave-floor base with flowstone tiers, drip flutes and small satellite
stalagmites at its foot.

Conventions: millimetres, Z up, the bat faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Bat", "diam": 25.0, "size": "M", "height": 31.0, "color": (104, 90, 84)}
TAGS = {"category": "monster", "race": "giant bat", "creature_type": "beast", "role": "animal", "weapons": [],
        "gear": ["stalagmite"], "armor": "none", "features": ["open mouth", "fangs", "tail", "wings", "claws", "fur"],
        "pose": "swooping"}
INFO = {}


def build():
    return rustmodel.build("giant_bat", INFO)  # dnd-models/src/models/giant_bat.rs


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_bat.py",
#  "items": [
#   {"id": "detail:giant_bat", "name": "Giant Bat", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "hp": 22, "armor_class": 13, "challenge": 0.25, "stat_block": "Giant Bat (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "forest", "underdark"],
#     "features": ["claws", "fangs", "fur", "open mouth", "tail", "wings"],
#     "gear": ["stalagmite"],
#     "pose": ["swooping"],
#     "race": ["giant bat"],
#     "role": ["animal"]}}
#  ]}
# ///
