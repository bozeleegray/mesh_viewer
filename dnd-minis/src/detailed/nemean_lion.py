"""Nemean Lion, Large, 50 mm base: the invulnerable lion of Greek myth whose golden hide no weapon could
pierce. It stands on the rocks over its den and roars, among the weapons that failed on it.

Detail pass: a lion of its own, no longer the Lion (`lion.py`) with world-aligned scale rings over its coat, in
front of an arch of balls.
- Pose: forepaws up on a higher block, chest out, head raised and turned to its left in a full roar.
- Body: shoulder blades, triceps and forearms, a deep rib cage over a tucked belly, thighs, hocks and tendons, under
  a short coat of layered locks.
- Mane: a mass of long, pointed locks in rings from the cheeks to the shoulders and down the chest, each its own
  curved lock, swept back; tufts at the elbows and a brush on the lashing tail.
- Head: the Lion's snarling face (`lion.head_ops`), jaws wide.

Base (rocky): fractured limestone blocks with the mouth of the den under them, a skull and bones inside; a spear
splintered into three with its head crumpled, a sword bent nearly double, snapped arrows, and a bronze shield torn
through by three claws.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import config, rustmodel
from detailed.canine import _n
from detailed.undead import Tube, spline

META = {"name": "Nemean Lion", "diam": 50.0, "size": "L", "height": 30.0, "color": (196, 160, 70)}
TAGS = {"category": "monster", "race": "nemean lion", "creature_type": "monstrosity", "role": "predator",
        "weapons": ["bite", "claws"], "gear": ["broken weapons"], "armor": "none",
        "features": ["impenetrable hide", "mane", "roar", "den", "broken weapons"], "pose": "roaring on the rocks"}
INFO = {}


def _limb(pts, rs, n=5):
    Q = np.array(spline(pts, n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def _lock(p, d, bend, ln, r, tip=None):
    """A pointed lock of hair from p along d, its end carried by `bend`."""
    p, d, bend = np.asarray(p, float), _n(d), np.asarray(bend, float)
    tip = config.fdm_pick(0.38, 0.56) if tip is None else tip
    return _limb([p - d * 0.5, p + d * ln * 0.35 + bend * 0.1, p + d * ln * 0.72 + bend * 0.5, p + d * ln + bend], [r, r * 1.05, r * 0.75, tip], 3)


def build():
    return rustmodel.build("nemean_lion", INFO)  # dnd-models/src/models/nemean_lion.rs


def measure_height(m):
    """Top of the shoulders above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nemean_lion.py",
#  "items": [
#   {"id": "detail:nemean_lion", "name": "Nemean Lion", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/nemean_lion.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves"],
#     "features": ["broken weapons", "den", "impenetrable hide", "mane", "roar"],
#     "gear": ["broken weapons"],
#     "origin": ["greek"],
#     "pose": ["roaring on the rocks"],
#     "race": ["nemean lion"],
#     "role": ["predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
