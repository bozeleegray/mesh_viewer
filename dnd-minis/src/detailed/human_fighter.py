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

from detailed.arms import Plate
from detailed.biped import tube
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.goblin_boss import Disc
from detailed.human import Diff, Inter, Plane, Union
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere

META = {"name": "Human Fighter", "diam": 25.0, "size": "M", "height": 31.0, "color": (132, 128, 122)}
TAGS = {"category": "hero", "race": "human", "creature_type": "humanoid", "role": "fighter",
        "weapons": ["arming sword"], "gear": ["round shield", "pouch", "arrows"], "armor": "mixed", "features": ["helm",
        "cloak", "boots", "mail coif", "pauldrons"], "pose": "guard stance"}
INFO = {}


def build():
    return rustmodel.build("human_fighter", INFO)  # dnd-models/src/models/human_fighter.rs


# used by other figures
def coif_prims(J, P):
    """Mail coif: a hood round the head and neck with an oval face opening, flaring into a short cape
    over the shoulders. Returns (coif prim, face-opening prim)."""
    s, R = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    sJ = J["s"]
    Rc = J["Rc"]
    hood = Union([E((0, 0.3, 0.05), (2.32, 2.5, 2.55)),
                  E((0, 0.25, -1.9), (2.05, 2.15, 1.8)),  # round the jaw and throat
                  Cone(J["neck"] + Rc @ np.array([0, 0.1, 0.9]) * sJ, J["neck"] - Rc @ np.array([0, -0.25, 1.15]) * sJ, 1.9 * sJ, 3.0 * sJ),
                  Ellipsoid(J["neck"] - Rc @ np.array([0, -0.3, 1.25]) * sJ, np.array([3.55, 2.45, 0.75]) * sJ, Rc)],  # cape
                 k=0.7 * s)
    opening = E((0, -2.15, -0.75), (1.2, 1.3, 1.6))
    return Diff(hood, opening, 0.12 * s), opening


def helm_ops(J, P):
    """Nasal helm: peaked skull in riveted strips, brow band, nasal. Returns ops."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    up = R @ np.array([0, 0, 1.0])
    skull = Union([E((0, 0.25, 0.55), (2.5, 2.7, 2.45)),
                   Cone(P((0, 0.25, 1.6)), P((0, 0.35, 3.35)), 1.85 * s, 0.35 * s)], k=1.0 * s)  # gentle peak
    cut = Plane(P((0, 0, 0.5)), R @ -_n(np.array([0, 0.15, 1.0])))
    ops = [("add", Inter(skull, cut, config.fdm_pick(0.06, 0.25) * s), 0.08)]
    band = [P((2.55 * math.sin(a), 0.25 - 2.75 * math.cos(a), 0.5 + 0.15 * (2.75 * math.cos(a) - 0.25) / 2.75 * 0.0))
            for a in np.linspace(-math.pi, math.pi, 33)]
    band = [p + R @ np.array([0, 0, 0.12]) * s for p in band]
    ops += [("add", Cone(a, b, rf(0.32 * s)), 0.08) for a, b in zip(band[:-1], band[1:])]
    for i in range(0, 32, 4):
        q = band[i]
        ops.append(("add", Sphere(q + _n(q - P((0, 0.25, 0.62))) * 0.3 * s, rf(0.22 * s)), 0.04))
    # four raised strips from the band to the peak, riveted
    for a in (0.0, math.pi / 2, math.pi, -math.pi / 2):
        pts = []
        for t in np.linspace(0.0, 1.0, 8):
            el = t * 1.45
            r = math.cos(el)
            pts.append(P((2.62 * r * math.sin(a), 0.25 - 2.82 * r * math.cos(a), 0.62 + 2.6 * math.sin(el) + 0.25 * t * t)))
        ops += [("add", Cone(a_, b_, rf(0.3 * s), rf(0.26 * s)), 0.1) for a_, b_ in zip(pts[:-1], pts[1:])]
        for i in (1, 3, 5):
            ops.append(("add", Sphere(pts[i] + _n(pts[i] - P((0, 0.25, 0.6))) * 0.22 * s, rf(0.2 * s)), 0.04))
    # nasal: a bar from the band down over the nose bridge, flaring a little at the end
    fwd = R @ np.array([0, -1.0, 0])
    side = R @ np.array([1.0, 0, 0])
    n0 = P((0, -2.6, 0.62))
    n1 = P((0, -2.95, -0.55))
    v = _n(n0 - n1)
    nn = _n(np.cross(side, v))
    poly = [(-0.32 * s, 0.0), (0.32 * s, 0.0), (0.38 * s, -float(np.linalg.norm(n0 - n1))), (-0.38 * s, -float(np.linalg.norm(n0 - n1)))]
    ops.append(("add", Plate(n0, side, v, poly, config.fdm_pick(0.6, 1.05), rr=0.15), 0.1))
    ops.append(("add", Sphere(n0 - v * 0.35 * s + nn * 0.1, rf(0.2 * s)), 0.04))
    return ops


def sphere_mail(f, where, c, R, pitch, amp, band=0.3):
    """Mail rings laid out in rows of latitude round the centre c (frame R, column 2 = up): rows follow the
    meridian arc, so the coif keeps an even ring pitch over the crown, round the face and out across the
    mail cape, where rings laid round a vertical axis smeared into noise on the near-flat cape."""
    idx = np.nonzero(np.abs(f.d) < band)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    keep = where(P)
    idx = tuple(i[keep] for i in idx)
    P = P[keep]
    if len(P) == 0:
        return 0
    q = (P - np.asarray(c, float)) @ R
    r = np.linalg.norm(q, axis=1)
    rh = np.hypot(q[:, 0], q[:, 1])
    phi = np.arctan2(q[:, 2], rh)
    th = np.arctan2(q[:, 0], q[:, 1])  # seam at the front (face opening), where there is no mail
    rowh = 0.82 * pitch
    v = (math.pi / 2 - phi) * np.maximum(r, 1.0)  # arc length down from the crown
    row = np.floor(v / rowh)
    circ = np.maximum(rh, 0.6)
    du = (th * circ / pitch + 0.5 * (row % 2)) % 1.0 - 0.5
    dv = (v / rowh) % 1.0 - 0.5
    rho = np.sqrt((du * pitch) ** 2 + (dv * rowh) ** 2)
    bump = np.exp(-((rho - 0.3 * pitch) / (0.13 * pitch)) ** 2)
    f.d[idx] = (f.d[idx] - amp * bump + 0.5 * amp).astype(np.float32)
    return len(P)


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


def base_props(H):
    """A spent arrow snapped in two on the flagstones in front of the right foot (resting in the
    joints, sunk 0.25 mm into the base so it fuses with it)."""
    f = Field(np.array([-11.0, -11.0, H - 1.0]), np.array([0.0, 0.0, H + 2.0]), config.vox(0.1))
    r = config.fdm_pick(0.36, 0.55)
    z = H + r - 0.25
    a0, a1 = np.array([-8.6, -3.0, z]), np.array([-5.6, -5.8, z])  # front half with the head
    f.add(Cone(a0, a1, r, r), k=0.0)
    d = _n(a1 - a0)
    sd = np.array([-d[1], d[0], 0.0])
    head = [a1 + sd * 0.55 - d * 0.1, a1 + d * 1.4, a1 - sd * 0.55 - d * 0.1]
    for p_, q_ in ((head[0], head[1]), (head[2], head[1]), (head[0], head[2])):
        f.add(Cone(p_, q_, config.fdm_pick(0.22, 0.4)), k=0.15)  # leaf-shaped iron head
    if not config.FDM:
        f.sub(Cone(a0 - d * 0.4, a0 + d * 0.25 + sd * 0.15, 0.2), k=0.05)  # splintered break
    b0, b1 = np.array([-4.3, -7.6, z]), np.array([-7.0, -8.6, z])  # rear half with the fletching
    f.add(Cone(b0, b1, r, r), k=0.0)
    e = _n(b1 - b0)
    se = np.array([-e[1], e[0], 0.0])
    vt = config.fdm_pick(0.35, 0.6)
    f.add(Box((b1 + b0) / 2 + e * 0.6 + np.array([0, 0, r + 0.1]), (0.42, 0.9, vt / 2), 0.12,
              np.stack([se, e, np.array([0, 0, 1.0])], 1)), k=0.08)  # vane lying flat on top
    for sv in (-1, 1):
        f.add(Box((b1 + b0) / 2 + e * 0.6 + se * sv * (r + 0.2), (vt / 2, 0.9, 0.42), 0.12,
                  np.stack([se, e, np.array([0, 0, 1.0])], 1)), k=0.08)
    return f.to_manifold()


def measure_height(m):
    """Crown of the skull above the base top (the helm and the sword rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/human_fighter.py",
#  "items": [
#   {"id": "detail:human_fighter", "name": "Human Fighter", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/human_fighter.jpg", "hp_note": "Player character", "engraved": "Player character",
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
