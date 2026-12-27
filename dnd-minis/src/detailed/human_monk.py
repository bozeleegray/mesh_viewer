"""Human Monk (#30), Medium, 25 mm base: a martial-arts monk in a deep horse stance (feet wide, toes
turned out, knees bent out over the toes, hips low, back upright), the right fist driven straight
forward at chest height (palm down) and the left fist chambered at the hip (palm up, elbow back).

Head: bald, with ears; a focused expression (brows drawn down and together, a crease between them,
a set mouth), the chin a little down, eyes on the punch.

Body: a wrapped gi jacket whose crossed lapels (a raised collar band, left over right) run from behind
the neck down across the chest to the opposite hip; the jacket skirt below the sash, closed with an
overlap edge; sleeves ending just below the elbow in a hemmed, open cuff, with long folds and a slight sag. A wide sash round the waist
tied in a knot at the left front with two hanging ends. Loose trousers bloused at mid-shin. Forearms
and shins wrapped in bandage turns. Bare feet with five toes and nail dents. Flagstone base.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""

import numpy as np

from detailkit import config, rustmodel
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.biped import lerp
from detailed.canine import _basis, _n
from detailed.folk import Torus

META = {"name": "Human Monk", "diam": 25.0, "size": "M", "height": 31.0, "color": (136, 126, 112)}
TAGS = {"category": "hero", "race": "human", "creature_type": "humanoid", "role": "monk",
        "weapons": [], "gear": ["sash", "bandage wraps"], "armor": "none", "features": ["bald", "gi", "barefoot"], "pose": "horse stance"}
INFO = {}


def fist(c, fw, bk, thumb, s=1.0):
    """Closed fist at c: knuckles toward fw (the punching face), back of the hand toward bk, thumb on the
    `thumb` side (handedness is set by the caller). Returns (body, detail) ops."""
    fw = _n(fw)
    bk = _n(np.asarray(bk, float) - fw * (np.asarray(bk, float) @ fw))
    ax = np.asarray(thumb, float)
    ax = _n(ax - fw * (ax @ fw) - bk * (ax @ bk))
    c = np.asarray(c, float)
    rf = config.r_feature
    body = [("add", Ellipsoid(c + bk * 0.1 * s, np.array([1.0, 0.82, 0.98]) * s, np.stack([fw, bk, ax], 1)), 0.25 * s),
            ("add", Ellipsoid(c - fw * 0.55 * s, np.array([0.7, 0.62, 0.85]) * s, np.stack([fw, bk, ax], 1)), 0.3 * s)]
    det = []
    for i in range(4):
        z = (-0.66 + 0.44 * i) * s
        r_k = rf((0.29 - 0.02 * i) * s)
        det.append(("add", Sphere(c + ax * z + bk * 0.5 * s + fw * 0.78 * s, r_k), 0.1 * s))  # knuckles
        det.append(("add", Cone(c + ax * z + fw * 0.95 * s + bk * 0.25 * s, c + ax * z + fw * 0.7 * s - bk * 0.65 * s,
                                rf(0.27 * s), rf(0.25 * s)), 0.1 * s))  # first finger joints, curled under
        det.append(("add", Cone(c + ax * z + fw * 0.7 * s - bk * 0.65 * s, c + ax * z + fw * 0.15 * s - bk * 0.72 * s,
                                rf(0.24 * s)), 0.1 * s))  # finger tips tucked into the palm
    for i in range(3):  # grooves between the fingers
        z = (-0.44 + 0.44 * i) * s
        det.append(("sub", Cone(c + ax * z + fw * 1.12 * s + bk * 0.45 * s, c + ax * z + fw * 0.95 * s - bk * 0.75 * s, 0.06 * s), 0.04 * s))
    # thumb: from the base of the palm across the front of the first two fingers
    det.append(("add", Cone(c - ax * 0.15 * s - fw * 0.5 * s - bk * 0.45 * s + ax * 1.05 * s,
                            c + ax * 0.75 * s + fw * 0.4 * s - bk * 0.55 * s, rf(0.33 * s), rf(0.27 * s)), 0.12 * s))
    det.append(("add", Cone(c + ax * 0.75 * s + fw * 0.4 * s - bk * 0.55 * s, c + ax * 0.05 * s + fw * 0.95 * s - bk * 0.62 * s,
                            rf(0.27 * s), rf(0.24 * s)), 0.1 * s))
    return body, det


def lapel_path(f, J, pts_local):
    """Surface points of the chest along rays from the chest centre toward local chest-frame targets."""
    s, Rc = J["s"], J["Rc"]
    o = J["chest"] + Rc @ (np.array([0, 0.25, 0.4]) * s)
    out = []
    for q in pts_local:
        d = _n(Rc @ np.asarray(q, float))
        p = f.surface_point(o, d, t_max=8.0)
        if p is not None:
            out.append(p)
    return out


def wraps(f, a, b, r0, r1, n, rr, slant=0.22, side=(0, 0, 1)):
    """Bandage turns round a limb from a to b: n slanted rings of tube radius rr whose radius runs from
    r0 to r1."""
    ax = _n(np.asarray(b, float) - np.asarray(a, float))
    M = _basis(ax, side)
    for i in range(n):
        t = (i + 0.5) / n
        c = lerp(a, b, t)
        tilt = slant * (1 if i % 2 == 0 else 0.6)
        nax = _n(ax + M[:, 0] * tilt)
        f.add(Torus(c, nax, r0 + (r1 - r0) * t + 0.02, rr), k=0.06)


def build():
    return rustmodel.build("human_monk", INFO)  # dnd-models/src/models/human_monk.rs


def measure_height(m):
    """Crown of the bald head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/human_monk.py",
#  "items": [
#   {"id": "detail:human_monk", "name": "Human Monk", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/human_monk.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["bald", "barefoot", "gi"],
#     "gear": ["bandage wraps", "sash"],
#     "pose": ["horse stance"],
#     "race": ["human"],
#     "role": ["monk"]}}
#  ]}
# ///
