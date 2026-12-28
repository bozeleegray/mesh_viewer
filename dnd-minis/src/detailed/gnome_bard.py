"""Gnome Bard (#28), Small, 25 mm base: a cheerful gnome bard playing a lute, the weight on the right
leg, the left heel raised with only the ball of the pointed shoe on the ground, hips cocked, the
shoulders leaning back a little and the head tilted, grinning.

Head: a big rounded nose, round rosy cheeks, a wide upturned smile, a short rounded beard with a curled
moustache, small pointed ears; a soft floppy cap with a band round the brow, the crown slumped to the
right, and a long feather rising from the band on the left side, sweeping back and curling at the tip
(barbs grooved on both faces).

Body: a doublet with a raised placket down the front carrying a row of buttons, quilted panes either side
(seams down the chest), padded wings round the armholes and a peascod point over the belt, a short flared skirt below the belt, puffed upper
sleeves with slashes showing puffs of the shirt beneath, fitted forearms with turned cuffs; a short cape
over the shoulders, fastened at each shoulder; hose and long pointed shoes with curled-up toes.

Lute: a pear-shaped bowl with a flat soundboard, a sound hole with a rosette ring, a bridge, a neck with
a raised fingerboard and fret lines, a pegbox bent sharply back with three tuning pegs on each side, and
four strings as 0.3 mm ridges from the bridge to the nut. The left hand wraps the neck from behind, its
fingers curling over the edge onto the strings; the right hand strums over the sound hole.
Cobblestone base.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailed.canine import _n
from detailed.folk import Torus
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid, Sphere

META = {"name": "Gnome Bard", "diam": 25.0, "size": "S", "height": 19.0, "color": (150, 128, 118)}
TAGS = {"category": "hero", "race": "gnome", "creature_type": "humanoid", "role": "bard", "weapons": [],
        "gear": ["lute"], "armor": "none", "features": ["cap", "beard", "moustache", "pointed ears", "cape"],
        "pose": "playing music"}
INFO = {}


def build():
    return rustmodel.build("gnome_bard", INFO)  # dnd-models/src/models/gnome_bard.rs


# used by other Python models

def shoe_ops(an, fwd, ground, sf, pitch=0.0):
    """Long pointed shoe whose toe curls up. pitch (rad) tips the foot forward about the ball (heel up)."""
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    z = np.array([0, 0, 1.0])
    f3 = _n(f * math.cos(pitch) - z * math.sin(pitch))
    u3 = _n(z * math.cos(pitch) + f * math.sin(pitch))
    sd = np.cross(f3, u3)
    M = np.stack([sd, f3, u3], 1)
    an = np.asarray(an, float)
    rf = config.r_feature
    heel = an - u3 * 0.55 * sf - f3 * 0.15 * sf
    body = [("add", Cone(an + u3 * 0.9 * sf, an, 0.62 * sf, 0.66 * sf), 0.2),  # hose into the shoe
            ("add", Ellipsoid(heel + f3 * 0.95 * sf, np.array([0.72, 1.55, 0.56]) * sf, M), 0.3),
            ("add", Ellipsoid(heel, np.array([0.66, 0.7, 0.62]) * sf, M), 0.25)]
    tb = heel + f3 * 2.2 * sf - u3 * 0.08 * sf
    pts = [tb, tb + f3 * 0.75 * sf + u3 * 0.02 * sf, tb + f3 * 1.35 * sf + u3 * 0.25 * sf,
           tb + f3 * 1.7 * sf + u3 * 0.62 * sf, tb + f3 * 1.75 * sf + u3 * 0.98 * sf]
    rr = [0.55 * sf, 0.42 * sf, rf(0.3 * sf), rf(0.22 * sf), rf(0.16)]
    det = [("add", Cone(pts[i], pts[i + 1], rr[i], rr[i + 1]), 0.12) for i in range(len(pts) - 1)]
    det.append(("add", Sphere(pts[-1], rf(0.2)), 0.05))
    det.append(("add", Torus(an + u3 * 0.25 * sf, u3, 0.66 * sf, rf(0.16)), 0.06))  # shoe top edge
    det.append(("sub", Cone(heel - u3 * 0.38 * sf + f3 * 2.3 * sf, heel - u3 * 0.38 * sf - f3 * 0.5 * sf, 0.06), 0.03))  # sole line
    return body, det, pts[-1]


def measure_height(m):
    """Crown of the skull above the base top (the cap and feather rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gnome_bard.py",
#  "items": [
#   {"id": "detail:gnome_bard", "name": "Gnome Bard", "kind": "hero", "size": "S", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/gnome_bard.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["beard", "cap", "cape", "moustache", "pointed ears"],
#     "gear": ["lute"],
#     "pose": ["playing music"],
#     "race": ["gnome"],
#     "role": ["bard"]}}
#  ]}
# ///
