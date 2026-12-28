"""Giant Weasel (new monster), Medium, 25 mm base: a long, sinuous weasel caught mid-bound across a
woodland floor, back arched, head raised and jaws open, beside a bird's nest it has knocked down.

Body: one seamless form swept along a Catmull-Rom spline with a changing section (as the Giant
Badger, Giant Lizard and Crocodile): a small flat wedge head with a pointed muzzle, a long neck, a
long tube of a body arched in the middle, narrow hips and a long, full tail. Head (realism pass):
beady eyes with a highlight bump, round ears set low and wide, a nose pad, whisker pads with
whiskers as fine raised strands along the muzzle (resin), the mouth open on small canines. Coat
(realism pass): short, sleek directional lock fur (`canine.fur_pass`) following the body, fluffier
on the tail and finer on its dark tip; the pale belly and throat bib meet the back at a colour-break
line, a shallow step rather than a raised band.

Legs (realism pass): very short, in a bound: the forelegs reaching forward to land, the left one
further ahead, and the hind legs stretched back pushing off with the heels raised; small clawed
feet.

Base (earth, a woodland floor, realism pass): a bird's nest knocked onto its side with a whole egg
and a broken shell spilled from it, fallen leaves, grass tufts, mushrooms, a twig and pebbles.

Engraved HP 9 (SRD 5.1 Giant Weasel).

Conventions: millimetres, Z up, the weasel faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Weasel", "diam": 25.0, "size": "M", "height": 12.0, "color": (150, 118, 88)}
TAGS = {"category": "monster", "race": "giant weasel", "creature_type": "beast", "role": "hunter",
        "weapons": ["bite"], "gear": ["egg", "nest", "leaves"], "armor": "none",
        "features": ["sleek fur", "whiskers", "long tail", "pale belly"], "pose": "bounding, head raised"}
INFO = {}


def build():
    return rustmodel.build("giant_weasel", INFO)  # dnd-models/src/models/giant_weasel.rs


def measure_height(m):
    """Top of the arched back above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_weasel.py",
#  "items": [
#   {"id": "detail:giant_weasel", "name": "Giant Weasel", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 12.0, "hp": 9, "armor_class": 13, "challenge": 0.125, "stat_block": "Giant Weasel (SRD 5.1)", "engraved": "HP 9",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["feywild", "forest", "grassland", "hills"],
#     "features": ["long tail", "pale belly", "sleek fur", "whiskers"],
#     "gear": ["egg", "leaves", "nest"],
#     "pose": ["bounding, head raised"],
#     "race": ["giant weasel"],
#     "role": ["hunter"],
#     "weapons": ["bite"]}}
#  ]}
# ///
