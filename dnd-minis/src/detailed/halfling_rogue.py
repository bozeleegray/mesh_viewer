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

from detailkit import rustmodel

META = {"name": "Halfling Rogue", "diam": 25.0, "size": "S", "height": 20.0, "color": (130, 122, 112)}
TAGS = {"category": "hero", "race": "halfling", "creature_type": "humanoid", "role": "rogue",
        "weapons": ["dagger", "throwing knife"], "gear": ["bandolier", "belt pouches"], "armor": "leather",
        "features": ["hood", "pointed ears", "short hair", "cloak", "cape", "barefoot"],
        "pose": "crouching"}
INFO = {}


def build():
    return rustmodel.build("halfling_rogue", INFO)  # dnd-models/src/models/halfling_rogue.rs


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
