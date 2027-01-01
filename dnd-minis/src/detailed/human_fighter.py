"""Human Fighter (#20), Medium, 25 mm base: a sword-and-board fighter in an alert guard, turned a little
behind a round shield held forward on the left forearm, the arming sword raised upright beside the right
shoulder, the weight sunk on the back (right) foot, the left foot forward.

Head: a nasal helm (a rounded, slightly peaked skull raised in four riveted strips, a riveted brow band,
a broad nasal bar down over the nose) worn over a mail coif that frames the whole face (cheeks, mouth and
chin bare) and spreads over the shoulders as a short mail cape. Face: a set, alert face (a furrowed brow,
narrowed eyes, a straight nose behind the nasal, a firm mouth, a square jaw). Body: a mail hauberk (ring
relief on the coif, the sleeves and the skirt) under a sleeveless surcoat (its edges stand proud of the
mail; a raised chevron on the chest; the skirt split at the front over the mail and hemmed to the knee);
plate pauldrons of a dome and three lames, each with a rolled, bevelled edge; gauntlets with flared cuffs
and lames over the back of the hand; a sword belt with a buckle, a pouch on the right hip and the empty
scabbard (locket and chape) hanging on the left; poleyns over padded hose, high boots with turned cuffs.
Cloak: hanging behind from both shoulders, tubular folds, a heavy hem, a round clasp on each shoulder.
Sword: an arming sword with a bevelled blade and fuller, a cross-guard, a wrapped grip and a wheel pommel.
Shield: a planked round shield, an iron rim with nails, two notches hacked in the rim, a domed boss on a
riveted flange, enarmes round the forearm behind it. Flagstone base.

Realism pass: the naturalistic head of the bandit kit (open eyes under lids, nostril wings, lips; ears
under the coif) given a stern, square-jawed set: a heavy brow drawn down and in, frown lines, lean cheek
planes, squared jaw angles, a square cleft chin and pressed mouth corners, in place of the jowly blob face.
The coif's mail is laid in rows of latitude round the head (`sphere_mail`), so the rings keep an even
pitch over the crown and out across the mail cape instead of smearing into noise. A padded gambeson fills
the chest into one barrel under the mail, and the surcoat carries a plain raised cross instead of a
chevron. Pauldrons: a flatter cap cut square at its lower edge (a rolled rim over the outside of the arm)
and four lames that cover only the top and outside of the arm, each flaring to a proud lower edge that
overlaps the next, riveted at both ends, in place of the dome and stacked full rings. Cloak: the top no
longer ends in a flat rim with a gap round the neck; a yoke drapes over the shoulders and slopes up to the
coif, closed by a rolled collar that thins out under the pauldrons, with folds fanning from the collar.
An arrow is caught in the shield (splintered entry, nock and vanes), and a spent arrow lies snapped in
two on the flagstones. FDM leaves off the frown lines, mouth corners and chin cleft, the cap rim, the
collar folds and the arrow's splintered break, thickens the arrow shafts (1.1 mm) and vanes, and gives
the shield arrow two vanes.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailed.biped import tube
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.goblin_boss import Disc
from detailed.human import Inter, Plane
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Box, Cone, Sphere

META = {"name": "Human Fighter", "diam": 25.0, "size": "M", "height": 31.0, "color": (132, 128, 122)}
TAGS = {"category": "hero", "race": "human", "creature_type": "humanoid", "role": "fighter",
        "weapons": ["arming sword"], "gear": ["round shield", "pouch", "arrows"], "armor": "mixed", "features": ["helm",
        "cloak", "boots", "mail coif", "pauldrons"], "pose": "guard stance"}
INFO = {}


def build():
    return rustmodel.build("human_fighter", INFO)  # dnd-models/src/models/human_fighter.rs


def shield(f, c, nrm, up_hint, seed):
    """Planked round shield: iron rim with nails, two notches, domed boss on a riveted flange.
    Returns (frame, radius, thickness)."""
    c, nrm = np.asarray(c, float), _n(nrm)
    M = _basis(nrm, up_hint)
    a_, b_ = M[:, 0], M[:, 1]
    Rs, t = 4.7, config.fdm_pick(0.85, 1.2)
    rf = config.r_feature
    f.add(Disc(c, nrm, Rs, t, rr=0.2), k=0.0)
    front = c + nrm * t / 2
    W = lambda x, y, z=0.0: front + a_ * x + b_ * y + nrm * z
    rng = np.random.default_rng(seed)
    if not config.FDM:
        for x in np.arange(-3.6, 3.7, 0.9):  # plank seams, with a little grain between them
            hl = math.sqrt(max(Rs * Rs - x * x, 0.0)) - 0.35
            f.sub(Cone(W(x, -hl, 0.03), W(x, hl, 0.03), 0.07), k=0.03)
            for j in range(2):
                xx = x + 0.3 + 0.3 * j
                hg = math.sqrt(max(Rs * Rs - xx * xx, 0.0)) - 0.6
                y0 = rng.uniform(-hg, 0)
                f.sub(Cone(W(xx, y0, 0.02), W(xx, y0 + rng.uniform(1.0, 2.2), 0.02), 0.04), k=0.02)
    ring = [c + a_ * Rs * math.cos(a) + b_ * Rs * math.sin(a) for a in np.radians(np.arange(0, 361, 8))]
    tube(f, ring, max(t * 0.62, rf(0.4)), k=0.05)  # iron rim, clenched round the edge
    for a in np.radians(np.arange(5, 360, 24)):
        f.add(Sphere(W((Rs - 0.45) * math.cos(a), (Rs - 0.45) * math.sin(a), 0.05), rf(0.19)), k=0.03)
    # boss: a flange ring with rivets and a dome
    f.add(Disc(W(0, 0, 0.05), nrm, 1.75, config.fdm_pick(0.3, 0.6), rr=0.1), k=0.04)
    for a in np.radians((45, 135, 225, 315)):
        f.add(Sphere(W(1.4 * math.cos(a), 1.4 * math.sin(a), 0.2), rf(0.2)), k=0.03)
    f.add(Inter(Sphere(W(0, 0, -0.55), 1.55), Plane(W(0, 0, 0.1), -nrm), 0.05), k=0.08)
    f.add(Torus(W(0, 0, 0.12), nrm, 1.38, rf(0.14)), k=0.04)
    # notches hacked into the rim
    for a in (math.radians(62), math.radians(200)):
        p0 = c + (a_ * math.cos(a) + b_ * math.sin(a)) * (Rs + 0.15)
        f.sub(Box(p0, (0.3, 0.42, t), 0.05, np.stack([_n(np.cross(nrm, a_ * math.cos(a) + b_ * math.sin(a))), a_ * math.cos(a) + b_ * math.sin(a), nrm], 1)), k=0.03)
    return M, Rs, t


def measure_height(m):
    """Crown of the skull above the base top (the helm and the sword rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/human_fighter.py",
#  "items": [
#   {"id": "detail:human_fighter", "name": "Human Fighter", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["boots", "cloak", "helm", "mail coif", "pauldrons"],
#     "gear": ["arrows", "pouch", "round shield"],
#     "pose": ["guard stance"],
#     "race": ["human"],
#     "role": ["fighter"],
#     "weapons": ["arming sword"]}}
#  ]}
# ///
