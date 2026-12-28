"""Bandit (daggers) (#56), Medium, 25 mm base: a masked bandit in a low knife-fighter's crouch, left
foot forward, a dagger raised in the right hand and a second dagger held reversed, low, in the left.

Deep hood with a ragged peak and the face visible inside it; a cloth mask over the nose and lower face
with draping folds. Leather jerkin with a laced front, stitched seams and a split skirt; a belt with a
buckle and three belt pouches (flaps, buttons); a bandolier from the right shoulder to the left hip
carrying three sheathed throwing knives; laced leather bracers; trousers; turned-down boots.

Conventions: millimetres, Z up, the bandit faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import rustmodel
from detailkit import config
from detailkit.sdf import Cone, Ellipsoid
from detailed.canine import _n
from detailed.human import Diff, Union

META = {"name": "Bandit (daggers)", "diam": 25.0, "size": "M", "height": 31.0, "color": (150, 136, 118)}
TAGS = {"category": "monster", "race": "human", "creature_type": "humanoid", "role": "bandit",
        "weapons": ["dagger", "throwing knife"], "gear": ["bandolier", "belt pouches", "belt"], "armor": "leather",
        "features": ["hood", "mask", "boots"], "pose": "crouching"}
INFO = {}


def hood_ops(J):
    """Cloth hood: two panels sewn along a centre-back seam, sitting close over the skull and sagging
    behind it into a soft, drooping peak; a rolled hem round the face opening; a cowl that drapes over
    the shoulders and dips to a point on the chest and the back; folds radiating from the opening and
    hanging from the peak."""
    s, R = J["hs"], J["Rh"]
    P = lambda q: J["head"] + R @ (np.asarray(q, float) * s)
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    up_w = np.array([0, 0, 1.0])
    Rc, sc = J["Rc"], J["s"]
    fw = R @ np.array([0, -1.0, 0])
    fw = _n(fw - up_w * (fw @ up_w))  # facing direction, horizontal
    hc = J["head"]
    # slack cloth gathers into a soft point that falls back over the crown and lies down the back of the
    # hood under its own weight, rather than standing off the skull as a stub
    peak_mid = hc - fw * 2.45 * s + up_w * 0.45 * s
    peak_tip = hc - fw * 2.75 * s - up_w * 1.25 * s
    outer = Union([E((0, 0.45, 0.15), (2.3, 2.4, 2.3)),  # loose over the skull, rounder and shallower (not an egg)
                   Cone(hc - fw * 1.2 * s + up_w * 1.2 * s, peak_mid, 1.3 * s, 0.75 * s),  # gathered cloth behind the crown
                   Cone(peak_mid, peak_tip, 0.75 * s, config.fdm_pick(0.34, 0.5) * s),  # the point, draped down the back
                   Cone(hc - fw * 0.55 * s + up_w * 0.2 * s, J["neck"] - fw * 0.35 * s - up_w * 1.2 * sc, 2.2 * s, 2.42 * sc),  # sides fall to the shoulders (no egg-shaped column)
                   Ellipsoid(J["neck"] + Rc @ (np.array([0, 0.35, 0.2]) * sc), np.array([3.35, 2.75, 1.25]) * sc, Rc)],  # cowl on the shoulders
                  k=0.9 * s)
    opening = Union([E((0, -2.4, -0.62), (1.6, 1.9, 1.95)),
                     Cone(P((0, -2.7, -1.6)), P((0, -3.4, -4.2)), 1.3 * s, 1.7 * s)], k=0.4 * s)  # open at the throat
    ops = [("add", Diff(outer, opening, 0.18 * s), 0.3)]
    det = []
    # rolled hem round the face opening
    # the rim lies where the opening ellipsoid meets the outer shell: sample it by bisection along y
    rim = []
    for a in np.radians(np.arange(-100, 101, 10)):
        x, z = 1.5 * math.sin(a), -0.62 + 1.85 * math.cos(a)
        lo_, hi_ = -4.0, 2.0
        for _ in range(30):  # find y where the opening surface is
            m = 0.5 * (lo_ + hi_)
            v = (x / 1.6) ** 2 + ((m + 2.4) / 1.9) ** 2 + ((z + 0.62) / 1.95) ** 2 - 1.0
            if v < 0:
                lo_ = m
            else:
                hi_ = m
        rim.append(P((x * 1.02, lo_ + 0.05, z)))
    for a, b in zip(rim[:-1], rim[1:]):
        det.append(("add", Cone(a, b, config.fdm_pick(config.r_feature(0.14 * s), 0.6)), 0.1 * s))
    # centre-back seam over the crown to the peak
    seam = [P((0, 0.45 + 2.38 * math.sin(t), 0.15 + 2.28 * math.cos(t))) for t in np.linspace(0.1, 0.75, 6)] + [hc - fw * 1.6 * s + up_w * 1.85 * s, peak_mid - fw * 0.7 * s, peak_tip - fw * 0.28 * s]
    for a, b in zip(seam[:-1], seam[1:]):
        det.append(("add", Cone(a, b, config.r_feature(0.13 * s)), 0.06 * s))
    # hanging folds round the cowl
    for k, ang in enumerate(range(-150, 181, 30)):
        ar = math.radians(ang)
        d = Rc @ np.array([math.sin(ar), -math.cos(ar), 0.0])
        c0 = J["neck"] + Rc @ (np.array([0, 0.35, 0.2]) * sc)
        ridge = k % 2
        p0 = c0 + d * (2.55 if ridge else 2.3) * sc + Rc @ np.array([0, 0, 0.35 if ridge else 0.9]) * sc  # ridges start on the cowl, not as knobs on the hood
        p1 = c0 + d * 3.2 * sc - Rc @ np.array([0, 0, 0.6]) * sc
        det.append(("add" if ridge else "sub", Cone(p0, p1, 0.06 * s if ridge else 0.08 * s, 0.13 * s if ridge else 0.15 * s), 0.12 * s))
    # folds sagging from the peak
    # (projected onto the skull shell so they run along the cloth instead of tunnelling into it)
    def shell(w, out=0.03):
        q = R.T @ (np.asarray(w, float) - hc) / s - np.array([0, 0.45, 0.15])
        q = q / np.linalg.norm(q / np.array([2.3, 2.4, 2.3]))
        return P(q * (1 + out / 2.4) + np.array([0, 0.45, 0.15]))
    side = np.cross(fw, up_w)
    for sx in ((-1, 1) if not config.FDM else ()):  # resin only: narrow grooves measure as thin walls at FDM size
        a = [shell(hc + up_w * 1.9 * s - fw * 0.4 * s + side * sx * 0.9 * s), shell(hc + up_w * 1.2 * s - fw * 1.6 * s + side * sx * 1.1 * s),
             peak_mid + side * sx * 0.6 * s + up_w * 0.2 * s]
        for p0, p1 in zip(a[:-1], a[1:]):
            det.append(("sub", Cone(p0, p1, 0.1 * s, 0.07 * s), 0.06 * s))
        b = [shell(hc - fw * 0.9 * s + side * sx * 2.2 * s + up_w * 0.4 * s), shell(hc - fw * 1.4 * s + side * sx * 2.2 * s - up_w * 0.9 * s)]
        det.append(("sub", Cone(b[0], b[1], 0.11 * s, 0.08 * s), 0.08 * s))
    return ops, det


def hood_folds(f, J):
    """Soft folds radiating back from the face opening over the crown and down the sides. Traced on the
    built hood surface (outermost crossing), so each groove has an even shallow depth along its length
    instead of tunnelling in and out of the cloth. Resin only: they would thin the hood below the FDM
    minimum beside the opening."""
    if config.FDM:
        return
    s, R = J["hs"], J["Rh"]
    C = J["head"] + R @ (np.array([0, 0.45, 0.15]) * s)
    for a in (-72, -46, -20, 8, 34, 60):
        ar = math.radians(a)
        pts = []
        for u in np.linspace(0.28, 1.0, 5):
            dl = np.array([math.sin(ar) * 0.95, -0.6 + 1.25 * u, math.cos(ar) * 0.95])
            q = f.surface_point(C, R @ dl, t_max=5.0 * s)
            if q is not None:
                pts.append(q + R @ _n(dl) * 0.03)
        for i, (p0, p1) in enumerate(zip(pts[:-1], pts[1:])):
            r = (0.12 - 0.02 * i) * s
            f.sub(Cone(p0, p1, r, max(r - 0.02 * s, 0.05 * s)), k=0.1 * s)


def build():
    return rustmodel.build("bandit_dagger", INFO)  # dnd-models/src/models/bandit_dagger.rs


def measure_height(m):
    """Crown of the skull above the base top (the hood peak rises about 1 mm above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bandit_dagger.py",
#  "items": [
#   {"id": "detail:bandit_dagger", "name": "Bandit (daggers)", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "hp": 11, "armor_class": 12, "challenge": 0.125, "stat_block": "Bandit (SRD 5.1)", "engraved": "HP 11 (Bandit)",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "laboratory", "mountain", "ruins", "sewer", "swamp", "urban"],
#     "features": ["boots", "hood", "mask"],
#     "gear": ["bandolier", "belt", "belt pouches"],
#     "pose": ["crouching"],
#     "race": ["human"],
#     "role": ["bandit"],
#     "weapons": ["dagger", "throwing knife"]}}
#  ]}
# ///
