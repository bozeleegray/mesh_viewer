"""Troll, Large, 50 mm base: a gaunt, rangy, hunched brute lunging forward, the left claw
reaching low across the ground for its prey, the right arm flung up and back for a raking swipe, head
thrust out on a long neck with the jaws open.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`) scaled to
Large with stretched arms (`arm_mul`) and legs: narrow hips, a hollow belly with ribs showing, a hunched
upper back with a row of spine knobs, sinewy arms down to knees, knobbly elbows and knees. Warty, lumpy
hide (wart bumps scattered over the body). Hands: long-fingered, knuckled, clawed (`ghoul._hand`) scaled
up; feet: splayed three-toed clawed feet.

Head: a long drooping hooked nose, a low heavy brow, small deep-set eyes, an underslung jaw open in a
snarl with jagged fangs up and down and two lower tusks, big ragged ears sweeping back, and a lank mane
of matted hair hanging off the back of the skull and down the neck.

Base (rocky): gnawed bones and a skull, and its own severed hand, already regrowing, crawling off by
itself: a stump with nubs of new flesh.

Detail pass (#759): a cleaner lunge, with the pelvis raised and the rear leg driven back so neither knee
touches the ground; ribs as soft ridges that follow the flank, with intercostal hollows, so they read as skin
over bone; sinew on the long limbs (forearm flexor and extensor bellies with tendons to the wrist, the two
calf heads, the Achilles tendon, quadriceps bellies); warts in clusters of varied size, flattened against
the hide, some pitted, with satellite beads, over a low-noise leathery skin texture; a deeper, wider gape
with a tongue and throat, uneven fangs with long corner canines, and heavier tusks; the mane in clumps of
twisted, tangled locks; the severed hand's wound shows the two forearm bones and strings of new sinew.

Engraved HP 84 (SRD 5.1 Troll).

Conventions: millimetres, Z up, the troll faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailed.canine import _n, _tip
from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid, Sphere

META = {"name": "Troll", "diam": 50.0, "size": "L", "height": 50.0, "color": (104, 128, 92)}
TAGS = {"category": "monster", "race": "troll", "creature_type": "giant", "role": "brute",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["long arms", "long nose", "warty hide", "fangs", "regeneration", "severed hand"],
        "pose": "lunging crouch, claws raised"}
INFO = {}


def _frame(ax, v):
    """Rotation whose z column is ax and y column lies along v (made orthogonal)."""
    z = _n(np.asarray(ax, float))
    y = np.asarray(v, float) - z * np.dot(v, z)
    y = _n(y) if np.linalg.norm(y) > 1e-6 else _n(np.cross(z, (1.0, 0, 0)))
    return np.stack([np.cross(y, z), y, z], 1)


def _foot(ops, an, fwd, s):
    """Splayed three-toed clawed foot."""
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.array([-f[1], f[0], 0.0])
    g = an[2] - 1.5 * s
    ops.append(("add", Ellipsoid(np.array([an[0], an[1], g + 0.75 * s]) + f * 1.1 * s, np.array([1.1, 2.3, 0.75]) * s,
                                 np.stack([sd, f, np.array([0, 0, 1.0])], 1)), 0.6 * s))
    ops.append(("add", Sphere(an - f * 0.6 * s + np.array([0, 0, -0.5 * s]), 0.85 * s), 0.4 * s))  # heel
    for a in (-1, 0, 1):
        d = _n(f + sd * a * 0.45)
        b = np.array([an[0], an[1], g + 0.6 * s]) + f * 2.2 * s + sd * a * 0.7 * s
        k = b + d * 1.4 * s + np.array([0, 0, 0.15 * s])
        t = k + d * 1.0 * s + np.array([0, 0, -0.35 * s])
        ops.append(("add", Cone(b, k, 0.5 * s, 0.4 * s), 0.25 * s))
        ops.append(("add", Sphere(k, 0.42 * s), 0.15 * s))
        ops.append(("add", Cone(k, t, 0.38 * s, 0.3 * s), 0.12 * s))
        ops.append(("add", Cone(t, t + d * 0.9 * s + np.array([0, 0, -0.55 * s]), 0.28 * s, _tip(0.14)), 0.06 * s))  # claw


def build():
    return rustmodel.build("troll", INFO)  # dnd-models/src/models/troll.rs


def measure_height(m):
    """Crown of the head above the base top (the raised arm excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/troll.py",
#  "items": [
#   {"id": "detail:troll", "name": "Troll", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/troll.jpg", "hp": 84, "armor_class": 15, "challenge": 5.0, "stat_block": "Troll (SRD 5.1)", "engraved": "HP 84",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "swamp", "underdark"],
#     "features": ["fangs", "long arms", "long nose", "regeneration", "severed hand", "warty hide"],
#     "origin": ["norse"],
#     "pose": ["lunging crouch, claws raised"],
#     "race": ["troll"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
