"""Death Dog, Medium, 25 mm base: a gaunt, mangy two-headed hound braced on all four legs over a scatter
of gnawed bones, hackles up, one head raised and barking, the other low and growling.

Body (on the Wolf's realism kit, `wolf.py`): canine legs without joint balls (upper arm, point of the
elbow, forearm with its muscle belly, flat carpus and carpal pad, sloping pastern; thigh mass, gaskin,
Achilles tendon to the point of the hock, metatarsus) on compact oval paws with arched toes, claws and
dewclaws, all four planted in a wide, braced stance. The trunk is starved: a deep keel chest over a
hard tuck-up, a thin loin, the ribs standing out in ridges down both flanks, the hip bones (tuber
coxae) and a row of spine knobs showing through the skin. Short, bristly lock fur, a raised ridge of
hackles from the collar down the spine, mange patches of bare skin on the right flank, left shoulder
and left haunch, three healed claw scars on the left flank, and a thin, bare rat tail hanging low with
a slight hook, tapering to a fine tip, ringed with fine scaly annuli (resin) and furred only at the
root. Lean hamstring and quadriceps masses on the haunches and a shoulder blade over each foreleg tie
the legs into the starved trunk.

Heads: one broad neck rising from the shoulders, ringed by a riveted iron collar with five studs, and
forking just ahead of it into two necks. Each carries the wolf's wedge head (flat forehead, defined
stop, long muzzle with nose leather, comma nostrils and philtrum, snarl wrinkles, upper lip curled off
the canines, almond eyes) at 0.86 scale: the left head raised high and turned out to the left, jaws
wide open in a bark; the right head carried low and turned out to the right, jaws half open in a
growl. Short cupped ears laid back; the right head's right ear torn to a ragged notch.

Base (earth): a gnawed femur and a split shin bone under the dog, a broken rib, pebbles and dry grass
tufts.

Engraved HP 39 (SRD 5.1 Death Dog).

Conventions: millimetres, Z up, the dog faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import config, rustmodel
from detailkit.sdf import Cone, Sphere
from detailed.canine import _n

META = {"name": "Death Dog", "diam": 25.0, "size": "M", "height": 19.0, "color": (150, 128, 108)}
TAGS = {"category": "monster", "race": "death dog", "creature_type": "monstrosity", "role": "monster",
        "weapons": [], "gear": ["iron collar", "bones", "pebbles"], "armor": "none",
        "features": ["two heads", "snarl", "mange", "visible ribs", "scars", "torn ear", "hackles", "claws", "tail"],
        "pose": "braced, both heads snarling"}
INFO = {}


def _bone(ops, a, b, r=0.3):
    """Long bone lying on the ground: a shaft with two knobbed ends."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = _n(b - a)
    sd = _n(np.cross(d, (0, 0, 1.0)))
    rf = config.r_feature
    ops.append(("add", Cone(a, b, rf(r), rf(r * 0.85)), 0.05))
    for p in (a, b):
        for sg in (-1, 1):
            ops.append(("add", Sphere(p + sd * sg * r * 0.7, rf(r * 1.15)), 0.06))


def build():
    return rustmodel.build("death_dog", INFO)  # dnd-models/src/models/death_dog.rs


def measure_height(m):
    """Crown of the higher head above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/death_dog.py",
#  "items": [
#   {"id": "detail:death_dog", "name": "Death Dog", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/death_dog.jpg", "hp": 39, "armor_class": 12, "challenge": 1.0, "stat_block": "Death Dog (SRD 5.1)", "engraved": "HP 39",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["abyss", "desert", "grassland", "nine-hells", "shadowfell"],
#     "features": ["claws", "hackles", "mange", "scars", "snarl", "tail", "torn ear", "two heads", "visible ribs"],
#     "gear": ["bones", "iron collar", "pebbles"],
#     "pose": ["braced, both heads snarling"],
#     "race": ["death dog"],
#     "role": ["monster"]}}
#  ]}
# ///
