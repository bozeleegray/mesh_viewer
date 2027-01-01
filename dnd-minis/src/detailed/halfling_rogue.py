"""Halfling Rogue (#24), Small, 25 mm base: a halfling thief creeping forward in a deep crouch, hips pitched
forward, back hunched, head lifted to watch the way ahead, left foot placed in front of the right, a
dagger held reversed (blade back along the forearm) in each hand.

Head: round cheeks, a button nose, narrowed watchful eyes, a sly half-smile that rises on one side,
slightly pointed ears whose tips poke out through the side openings of a pulled-up hood; the hood's
front edge sits at the hairline, so the whole face is clear; a rolled hem round the opening, a short
shoulder cape and a soft point drooping down the back. Short curls at the brow and temples.
Body: a fitted leather jerkin (closure ridge down the front, rows of stitching along the closure and the
shoulder and side seams, a short skirt split at the front and back) over plain shirt sleeves with folds
and laced leather bracers; a belt with a buckle and three pouches; a bandolier of four throwing knives
from the left shoulder to the right hip. Trousers rolled at mid-shin, big bare hairy halfling feet.
Cloak: hanging from the shoulders, open at the front, trailing long behind, a rolled hem, a clasp at
the throat. Earth base (a forest path).

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, nose bridge and nostrils, lips,
jaw, human ears) with halfling features: soft round cheeks, a rounded nose tip, leaf-pointed ear tips and a
half-smile that lifts the left mouth corner into a crease and a dimple. The brow curls, which read as lumps,
are tight ringlets half sunk into a hair mass under the hood's edge. Arms, legs and neck use the bandit kit's
anatomy (deltoids, biceps, triceps, forearm mass, quadriceps, kneecaps, calves, trapezius and neck cords)
instead of tubes with ball knees, and the daggers are held in knuckled gripping hands. The cloak of eleven
fused tubes (an organ-pipe skirt) is one draped shell (`CloakShell`): an elliptical arc of cloth round the
back, open at the front, that leaves the back under the shoulder cape and widens to the hem, its folds
starting as ripples under the yoke and deepening toward a rolled hem that rises toward the front edges.
FDM leaves off the smile crease and dimple.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""

import numpy as np

from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid, Sphere

META = {"name": "Halfling Rogue", "diam": 25.0, "size": "S", "height": 20.0, "color": (130, 122, 112)}
TAGS = {"category": "hero", "race": "halfling", "creature_type": "humanoid", "role": "rogue",
        "weapons": ["dagger", "throwing knife"], "gear": ["bandolier", "belt pouches"], "armor": "leather",
        "features": ["hood", "pointed ears", "short hair", "cloak", "cape", "barefoot"],
        "pose": "crouching"}
INFO = {}


def build():
    return rustmodel.build("halfling_rogue", INFO)  # dnd-models/src/models/halfling_rogue.rs



def face_ops(J, P):
    """Halfling features on the naturalistic head of the bandit kit (realism pass): soft round cheeks, a
    short nose with a rounded tip, a sly half-smile rising on one side, leaf-pointed ear tips."""
    s, R = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    rf = config.r_feature
    ops = [("add", Sphere(P((0, -2.6, -0.74)), 0.31 * s), 0.12)]  # rounded nose tip
    for sx in (-1, 1):
        ops.append(("add", E((sx * 0.98, -1.68, -0.82), (0.55, 0.45, 0.45)), 0.35))  # round cheeks
        ops.append(("add", Cone(P((sx * 1.84, 0.3, 0.2)), P((sx * 2.22, 0.62, 0.95)), 0.24 * s, rf(0.11)), 0.1))  # ear tip
    if not config.FDM:
        # the left mouth corner lifts into a crease: the half-smile
        ops.append(("sub", Cone(P((0.5, -2.26, -1.44)), P((0.72, -2.08, -1.28)), 0.055 * s), 0.03))
        ops.append(("sub", Cone(P((0.8, -2.05, -1.05)), P((0.86, -1.95, -1.4)), 0.05 * s), 0.03))  # dimple
    return ops


def measure_height(m):
    """Crown of the skull above the base top (the hood rises about 0.5 mm above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/halfling_rogue.py",
#  "items": [
#   {"id": "detail:halfling_rogue", "name": "Halfling Rogue", "kind": "hero", "size": "S", "base_mm": 25.0, "height_mm": 20.0, "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["barefoot", "cape", "cloak", "hood", "pointed ears", "short hair"],
#     "gear": ["bandolier", "belt pouches"],
#     "pose": ["crouching"],
#     "race": ["halfling"],
#     "role": ["rogue"],
#     "weapons": ["dagger", "throwing knife"]}}
#  ]}
# ///
