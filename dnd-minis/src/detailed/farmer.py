"""Farmer (#39), Medium, 25 mm base: a farmer at rest after the day's work, leaning on a pitchfork planted
in front of his right foot, both hands stacked on the haft, weight on his right leg and the left knee
bent, a stalk of straw in the corner of his mouth.

Head: a sun-creased face (crow's feet, a furrowed brow, a big nose, stubble-free jaw with sideburns),
shaggy hair below a wide straw hat. The hat is coiled from braided straw: concentric braid rows round
the crown and across the brim, a twisted cord band, a
brim that droops unevenly and a frayed edge with notches and loose straws sticking out. Body: a rough
collarless shirt open at the neck with a lacing, its sleeves rolled up above the elbows (thick rolled
cuffs, bare forearms); suspenders from button tabs on the trouser waistband over the shoulders, crossing
in an X on the back; loose trousers with folds, two stitched patches (left knee, right thigh) and a rag
in the back pocket; work boots. Pitchfork: an ash haft with grain grooves, a wooden fork head (a
crosspiece with three slightly curved, tapering tines) fixed to the haft with twine binding (wrapped
turns and crossed diagonals). Earth base with a few tufts of straw.

Realism pass: the naturalistic aged head of the bandit kit (open eyes under lids, crow's feet,
nasolabial folds, ears) keeping the sun-creased brow, cheeks and sideburns, with a weathered nose,
stubble on the jaw and upper lip and a thinner straw stalk held in the corner of the mouth. A
neckerchief knotted at the throat with two tails; a forked twig pinned through the hat band; a placket
of three buttons down the shirt front below the lacing; slanted front pocket openings and a seam down
the outside of each trouser leg; boot laces with crossed rows and a tied bow. Base: a wooden bucket (staves, two hoops, a rope handle) and two turnips
with leaf tufts beside the straw wisps. FDM leaves the stubble, the placket buttons, the trouser seams
and the boot laces off (they fall below 1 mm) and thickens the kerchief tails, twig and turnip leaves.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math
import numpy as np

from detailkit import rustmodel
from detailkit.sdf import Func

META = {"name": "Farmer", "diam": 25.0, "size": "M", "height": 31.0, "color": (138, 126, 104)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "farmer", "weapons": [],
        "gear": ["pitchfork", "suspenders", "straw", "neckerchief", "bucket"], "armor": "none",
        "features": ["straw hat", "boots", "stubble", "patches"],
        "pose": "leaning"}
INFO = {}

# used by other figures


class Frustum(Func):
    """Upright truncated cone from c (radius r0) up to c + h (radius r1), flat ends, edges rounded by rr."""

    def __init__(self, c, h, r0, r1, rr=0.1):
        self.c, self.h, self.r0, self.r1, self.rr = np.asarray(c, float), float(h), float(r0), float(r1), float(rr)
        e = max(r0, r1) + 0.5
        super().__init__(self._d, self.c - np.array([e, e, 0.5]), self.c + np.array([e, e, h + 0.5]))

    def _d(self, X, Y, Z):
        dz = Z - self.c[2]
        r = np.sqrt((X - self.c[0]) ** 2 + (Y - self.c[1]) ** 2)
        sl = (self.r1 - self.r0) / self.h
        q0 = (r - (self.r0 + sl * np.clip(dz, 0, self.h))) / math.sqrt(1 + sl * sl) + self.rr
        q1 = np.abs(dz - self.h / 2) - self.h / 2 + self.rr
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - self.rr


def build():
    return rustmodel.build("farmer", INFO)  # dnd-models/src/models/farmer.rs


def measure_height(m):
    """Crown of the skull above the base top (the straw hat rises about 2 mm above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/farmer.py",
#  "items": [
#   {"id": "detail:farmer", "name": "Farmer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/farmer.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["boots", "patches", "straw hat", "stubble"],
#     "gear": ["bucket", "neckerchief", "pitchfork", "straw", "suspenders"],
#     "pose": ["leaning"],
#     "race": ["human"],
#     "role": ["farmer"]}}
#  ]}
# ///
