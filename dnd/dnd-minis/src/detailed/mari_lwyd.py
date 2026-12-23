"""Mari Lwyd, Medium, 25 mm base: the "grey mare" of the Welsh midwinter wassailing custom, a horse's
skull on a pole carried by a hidden bearer under a white sheet, going door to door at night to trade
insults in verse. Here it is the uncanny monster of the tale: a tall sheeted shape with a bleached horse
skull for a head, glass-bauble eyes in its sockets, a snapping lower jaw, cloth ears, ribbons and
rosettes streaming down the sheet, a holly sprig and a strap of bells.

Built directly as one signed-distance field: a draped sheet (cone and shoulders with irregular
two-segment folds sagging in swags from the shoulders, and a hem blown out by the wind) rising into the
neck; an equine skull with a small cranium behind wide orbits, a long, deep, flat-topped face tapering
to a narrow muzzle, facial crests, a flat nasal bone and nostril notches, bauble eyes in rimmed
sockets, upper and lower tooth rows and an open mandible of two flat rami meeting at the chin; cloth
ears, a bell strap, flat twisting ribbon strips with rosettes, a holly sprig, and the bearer's boots
under the hem. In FDM the notches are left out and the teeth, rims, strap, ears and ribbons are thicker.

Base (rocky): the swapped-in 25 mm ground with a little snow.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.membrane import membrane_ops, polyline
from detailed.undead import Tube

META = {"name": "Mari Lwyd", "diam": 25.0, "size": "M", "height": 22.0, "color": (210, 206, 196)}
TAGS = {"category": "monster", "race": "mari lwyd", "creature_type": "undead", "role": "night visitor",
        "weapons": ["bite"], "gear": ["sheet", "ribbons", "bells", "holly"], "armor": "none",
        "features": ["horse skull", "bauble eyes", "sheet", "ribbons", "snapping jaw"],
        "pose": "looming, jaw open"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=2053):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 25.0), config.vox(0.078))
    rf = config.r_feature
    nz = Noise3(0.8, seed)
    cloth = lambda X, Y, Z: 0.12 * nz(X, Y, Z)
    rng = np.random.default_rng(seed)
    # ---- the sheet
    f.add(Displace(Cone(np.array([0.0, 1.5, H + 0.4]), np.array([0.0, 0.8, H + 14.0]), 4.8, 3.0), cloth, 0.15), k=0.0)
    f.add(Displace(Ellipsoid(np.array([0.0, 0.8, H + 14.2]), (3.9, 2.9, 2.4)), cloth, 0.15), k=1.0)  # bearer's shoulders
    f.add(Cone(np.array([0.0, 0.4, H + 15.5]), np.array([0.0, -0.8, H + 19.5]), 2.4, 1.7), k=0.8)  # neck
    wind = np.array([1.0, 0.35, 0.0])  # the hem blown out and round by a midwinter wind
    for j in range(16):  # irregular folds: varying in depth and width, sagging from the shoulders, wind-blown at the hem
        a = 2 * math.pi * j / 16 + rng.uniform(-0.18, 0.18)
        d = np.array([math.cos(a), math.sin(a) * 0.95, 0])
        top = np.array([0.0, 0.8, H + 13.4]) + d * 3.1
        lee = max(0.0, d @ _n(wind))  # the folds on the lee side swing out further
        bot = np.array([0.0, 1.5, H + 0.25 + rng.uniform(0, 0.9)]) + d * (5.0 + rng.uniform(-0.2, 0.5)) + wind * (0.6 + 0.9 * lee)
        mid = (top + bot) / 2 + d * rng.uniform(0.1, 0.5) + wind * 0.3
        r0, r1 = rng.uniform(0.3, 0.55), rng.uniform(0.55, 0.95)
        for q0, q1, ra, rb in ((top, mid, r0, (r0 + r1) / 2), (mid, bot, (r0 + r1) / 2, r1)):
            f.add(Cone(q0, q1, ra, rb), k=0.6)
    for sx in (-1, 1):  # the sheet sagging in swags between the shoulders and the neck
        f.add(Ellipsoid(np.array([sx * 2.2, -1.2, H + 12.4]), (1.6, 0.9, 1.1)), k=0.9)
    f.add(Displace(Cone(np.array([0.0, 1.5, H + 0.3]) + wind * 0.8, np.array([0.0, 1.2, H + 3.0]) + wind * 0.4, 5.4, 4.6), cloth, 0.15), k=0.8)  # blown-out hem
    for sx in (-1, 1):  # bearer's boots under the hem
        b = np.array([sx * 1.4, -3.6, H + 0.55])
        f.add(Ellipsoid(b, (0.9, 1.4, 0.6)), k=0.3)
    # ---- the horse skull
    # a horse's skull: a small cranium behind wide orbits, then a very long, deep, flat-topped face tapering
    # to a narrow muzzle; facial crests along the cheeks and nostril notches cut in at the sides
    cr = np.array([0.0, -1.2, H + 20.7])
    f.add(Ellipsoid(cr, (1.6, 1.9, 1.5), rot_matrix(-15, 0, 0)), k=0.6)
    mz0, mz1 = np.array([0.0, -2.8, H + 20.3]), np.array([0.0, -8.4, H + 18.6])
    Rm = rot_matrix(math.degrees(math.atan2(mz0[2] - mz1[2], mz0[1] - mz1[1])), 0, 0)
    for t, w, hh in ((0.0, 1.55, 1.55), (0.3, 1.3, 1.35), (0.6, 0.95, 1.0), (0.85, 0.72, 0.78), (1.0, 0.8, 0.7)):
        q = mz0 + (mz1 - mz0) * t + np.array([0, 0, -0.35 * hh])
        f.add(Ellipsoid(q, (w, 1.2, hh)), k=0.5)  # deep at the cheeks, narrowing to the muzzle
    f.add(Box((mz0 + mz1) / 2 + np.array([0, 0, 0.62]), np.array([0.7, np.linalg.norm(mz1 - mz0) / 2, 0.3]), 0.25, Rm), k=0.4)  # flat nasal bone
    f.add(Ellipsoid(mz1 + np.array([0, -0.4, -0.5]), (0.85, 0.6, 0.6)), k=0.3)  # the incisive end, a little flared
    for sx in (-1, 1):
        f.add(Cone(cr + np.array([sx * 1.35, -1.6, -0.45]), mz0 + (mz1 - mz0) * 0.45 + np.array([sx * 1.1, 0, -0.8]), 0.32, 0.28), k=0.2)  # facial crest
        if not config.FDM:  # the notches are too fine to survive an FDM nozzle
            f.sub(Ellipsoid(mz0 + (mz1 - mz0) * 0.82 + np.array([sx * 0.75, 0, 0.0]), (0.35, 1.1, 0.45), Rm), k=0.08)  # nostril notch
            f.sub(Ellipsoid(mz1 + np.array([sx * 0.3, -0.75, -0.25]), (0.2, 0.3, 0.28)), k=0.05)
    for sx in (-1, 1):
        o = cr + np.array([sx * 1.5, -1.4, 0.4])
        f.sub(Sphere(o, 0.62), k=0.1)  # orbit
        f.add(Sphere(o + np.array([-sx * 0.15, 0, 0]), 0.52), k=0.03)  # glass bauble eye
        f.add(Torus(o + np.array([sx * 0.1, 0, 0.0]), _n((sx, -0.3, 0.2)), 0.7, config.fdm_pick(0.26, 0.52)), k=0.08)  # orbit rim
    # lower jaw, dropped open
    # the mandible, dropped open: two flat rami, deep and rounded at the angle under the eye, running
    # forward to meet in a narrow chin carrying the lower incisors; open between them, not a tongue
    j0, j1 = np.array([0.0, -2.0, H + 18.6]), np.array([0.0, -8.0, H + 16.6])
    tj = config.fdm_pick(0.34, 0.6)
    for sx in (-1, 1):
        a_ = j0 + np.array([sx * 1.05, 0.3, 0.0])
        b_ = j1 + np.array([sx * 0.42, 0.3, 0.2])
        zz = _n(b_ - a_)
        f.add(Box((a_ + b_) / 2, np.array([tj, np.linalg.norm(b_ - a_) / 2, 0.42]), tj * 0.9, rot_matrix(math.degrees(math.atan2(-zz[2], -zz[1])), 0, sx * 5)), k=0.15)  # ramus body
        f.add(Ellipsoid(a_ + np.array([0, 0.6, 0.35]), (tj * 1.2, 1.1, 1.2)), k=0.3)  # the deep, rounded angle
        f.add(Cone(a_ + np.array([0, 0.9, 0.6]), cr + np.array([sx * 1.2, 0.2, -1.1]), tj * 1.1, tj * 1.1), k=0.2)  # up to the hinge
    f.add(Ellipsoid(j1 + np.array([0, config.fdm_pick(-0.2, 0.3), 0.25]), (config.fdm_pick(0.6, 0.8), config.fdm_pick(0.65, 1.3), config.fdm_pick(0.4, 0.6))), k=0.25)  # the chin, joining the rami
    for t in np.linspace(0.15, 0.95, 6):
        for sx in (-1, 1):
            q = mz0 + (mz1 - mz0) * t + np.array([sx * 0.6 * (1 - 0.35 * t), 0, -1.35 + 0.55 * t])
            f.add(Box(q, np.array([config.fdm_pick(0.2, 0.3), config.fdm_pick(0.26, 0.32), config.fdm_pick(0.32, 0.42)]), 0.06), k=0.02)  # upper teeth
            q = j0 + (j1 - j0) * t + np.array([sx * (1.0 - 0.55 * t), 0.3, 0.45])
            f.add(Box(q, np.array([config.fdm_pick(0.2, 0.3), config.fdm_pick(0.26, 0.32), config.fdm_pick(0.3, 0.42)]), 0.06), k=0.02)  # lower teeth
    HEAD_TOP = float(cr[2] + 1.7 - H)
    # cloth ears
    for sx in (-1, 1):
        e = cr + np.array([sx * 1.0, 0.6, 1.3])
        f.add(Cone(e, e + np.array([sx * 0.5, 0.6, 2.0]), 0.7, config.fdm_pick(0.42, 0.55)), k=0.2)
    # strap of bells round the muzzle
    sc = mz0 + (mz1 - mz0) * 0.25
    f.add(Torus(sc, _n(mz1 - mz0), 1.3, config.fdm_pick(0.28, 0.52)), k=0.08)
    for a in (-60, -30, 0, 30, 60):
        d = rot_matrix(0, a, 0) @ np.array([0, 0, -1.0])
        f.add(Sphere(sc + d * 1.55, 0.42), k=0.05)  # bell
    # ribbons with rosettes streaming down the sheet
    for (x0, a, ln) in ((-1.2, -0.6, 9.0), (0.0, 0.0, 11.0), (1.2, 0.6, 8.0), (-0.6, -1.2, 7.0), (0.7, 1.1, 10.0)):
        top = cr + np.array([x0, 1.2, 0.8])
        pts = [top]
        for i in range(1, 7):
            t = i / 6
            z = top[2] - ln * t
            if z > H + 15.5:
                yy = 0.4 + 2.4 * (1 - (z - H - 15.5) / 5.0) * 0.6 + 1.2
            elif z > H + 12.5:
                yy = 0.8 + 2.9
            else:
                yy = 1.5 - 0.05 + (4.8 + (3.0 - 4.8) * (z - H) / 13.6) * 0.95
            pts.append(np.array([x0 + a * 2.0 * t + math.sin(i * 1.7 + x0) * 0.3, yy, z]))
        A_, B_ = [], []
        for i, q in enumerate(pts):  # a flat strip of ribbon, twisting a little as it falls
            zz = _n(pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)])
            nrm = _n(np.array([0, 1.0, 0]) - zz * zz[1])
            xx = _n(np.cross(zz, nrm))
            tw = 0.5 * math.sin(i * 1.1 + x0)
            xr = xx * math.cos(tw) + nrm * math.sin(tw)
            A_.append(q - xr * 0.42)
            B_.append(q + xr * 0.42)
        f.apply_ops(membrane_ops(polyline(A_), polyline(B_), config.fdm_pick(0.62, 1.2), nu=28, nv=1, hint=(0, 1.0, 0), k=0.04))
        f.add(Torus(top + np.array([0, 0.2, 0]), np.array([0, 1.0, 0.3]), 0.5, 0.28), k=0.08)  # rosette
        f.add(Sphere(top + np.array([0, 0.25, 0]), 0.35), k=0.05)
    # holly sprig on the brow
    hb = cr + np.array([0.6, -0.6, 1.5])
    for a in (-40, 30, 100):
        d = rot_matrix(0, 0, a) @ np.array([1.0, 0, 0])
        f.add(_FlatEllipse(hb + d * 0.8, d, _n(np.cross((0, 0, 1.0), d)), np.array([0, 0, 1.0]), 0.9, 0.45, config.fdm_pick(0.28, 0.45)), k=0.08)
    for (dx, dy) in ((0, 0), (0.4, 0.3), (-0.3, 0.35)):
        f.add(Sphere(hb + np.array([dx, dy, 0.35]), 0.32), k=0.03)  # berries
    # a little snow on the ground
    for j in range(7):
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(6.5, 10.5)
        f.add(Displace(Ellipsoid(np.array([math.cos(a) * r, math.sin(a) * r, H]), (1.8, 1.4, 0.55)), cloth, 0.15), k=0.4)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.4)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Crown of the skull above the base top (ears excluded)."""
    return HEAD_TOP
