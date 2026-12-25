"""Young Remorhaz, Large, 50 mm base: a long, centipede-like arctic burrower bursting up out of the
ice, its front third reared high with its huge mandibled jaws gaping, the rest of its armoured,
segmented body curving away across the ice on many short legs, the fin-like heat plates along its back
raised and flared.

Body: a single spine curve (cubic) laid as an armoured, segmented body tapering to the tail, the reared
front rising out of a broken ice hole. Each segment carries an overlapping dorsal plate (tergite) set
tailward over the next with a thickened trailing lip, a ventral plate (sternite) and a groove at the joint.
Legs: a pair per segment on the grounded part, posed by forward kinematics with their tips solved onto
the ice (`giant_spider._limb_points`) in an alternating gait (one swung forward, the next back, every few
raised mid-stride), with knobbed joints and hooked claws. Back fins: two rows of sharp, flared heat plates,
each a tapering blade with raised ribs fanning up both faces and a sharp point, tallest on the reared section. Head: a
broad, armoured head with a heavy brow plate, two pairs of domed eyes in sockets, huge sickle mandibles
gaping wide with teeth along their inner edges, a wide mouth with two rings of teeth and a ribbed throat,
and antennae sweeping back. Tail: a tapered point with dorsal spines and two cerci.

Base (rocky): cracked sheet ice. The broken hole is ringed with sharp shards heaved up and tilted outward,
meltwater pooled round it with ripples, and steam curling up off the warm body.

Engraved HP 93 (SRD 5.1 Young Remorhaz).

Conventions: millimetres, Z up, the remorhaz faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere, field_from_ops
from detailed.bone_devil import _cubic, _frame_z
from detailed.canine import _n
from detailed.folk import Torus
from detailed.giant_spider import _limb_points
from detailed.parts import bezier_tube_ops

META = {"name": "Young Remorhaz", "diam": 50.0, "size": "L", "height": 40.0, "color": (190, 110, 70)}
TAGS = {"category": "monster", "race": "remorhaz", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite"], "gear": [], "armor": "none",
        "features": ["segmented body", "many legs", "heat fins", "mandibles", "antennae"], "pose": "reared out of the ice, jaws gaping"}
HEAD_TOP = None


def build(seed=1093):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    hole = np.array([-4.0, -4.0])
    # spine: from the tail, curving across the ice, to the reared head out of the hole
    ctrl = [np.array([12.0, -12.0, Z(2.6)]), np.array([22.0, 8.0, Z(3.0)]), np.array([-8.0, 20.0, Z(3.0)]),
            np.array([-12.0, 6.0, Z(3.2)])]
    tail = [_cubic(ctrl, t) for t in np.linspace(0, 1, 26)]
    rear = [_cubic([tail[-1], np.array([-14.0, 0.0, Z(3.5)]), np.array([-6.0, -2.0, Z(14.0)]), np.array([-3.0, -8.0, Z(22.0)])], t)
            for t in np.linspace(0, 1, 16)[1:]]
    body = tail + rear  # tail tip first, head last
    n = len(body)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(36.0)), h)

    def rad(i):
        u = i / (n - 1)
        return 1.2 + 2.6 * u ** 0.7
    segs = []
    for i in range(0, n - 1):
        a, b = body[i], body[i + 1]
        f.add(Cone(a, b, rad(i) * 0.9, rad(i + 1) * 0.9), k=0.4)
    for i in range(1, n - 1, 2):  # armour: an overlapping dorsal plate (tergite) and a ventral plate per segment
        tg = _n(body[i + 1] - body[i - 1])
        sd = _n(np.cross(tg, (0, 0, 1))) if abs(tg[2]) < 0.95 else np.array([1.0, 0, 0])
        up = _n(np.cross(sd, tg))
        if up[2] < 0:
            up, sd = -up, -sd
        r = rad(i)
        seg = np.linalg.norm(body[min(i + 1, n - 1)] - body[i - 1]) * 0.5 + 0.6
        Fp = np.stack([sd, tg, up], 1)
        tgc = body[i] + up * r * 0.3 - tg * seg * 0.15  # shifted tailward so each plate overlaps the next
        f.add(Ellipsoid(tgc, (r * 1.15, seg * 0.95, r * 0.95), Fp), k=0.3)
        f.add(Ellipsoid(tgc - tg * seg * 0.7 + up * r * 0.15, (r * 1.08, 0.62, r * 0.7), Fp), k=0.2)  # its thickened trailing lip
        f.add(Ellipsoid(body[i] - up * r * 0.55, (r * 0.85, seg * 0.8, r * 0.45), Fp), k=0.2)  # ventral plate (sternite)
        f.sub(Torus(body[i] + tg * seg * 0.62, tg, r * 1.1, config.fdm_pick(0.28, 0.36)), k=0.15)  # the joint between segments
        segs.append((i, tg, r))
    # ---- back fins: two rows of sharp, flared, ribbed heat plates, tallest on the reared section
    for i, tg, r in segs:
        if i < 4:
            continue
        sd = _n(np.cross(tg, (0, 0, 1))) if abs(tg[2]) < 0.95 else np.array([1.0, 0, 0])
        up = _n(np.cross(sd, tg))
        if up[2] < 0:
            up, sd = -up, -sd
        reared = max(0.0, (body[i][2] - Z(4.0)) / 16.0)
        ln = 1.4 + 1.6 * (i / (n - 1)) + 1.8 * min(reared, 1.0)
        for sg in (-1, 1):
            b0 = body[i] + up * r * 0.75 + sd * sg * r * 0.45
            d = _n(up + sd * sg * 0.55 - tg * 0.35)
            nn = _n(np.cross(d, tg))
            tip = b0 + d * ln - tg * 0.4
            zz = _n(tip - b0)
            xx = _n(np.cross(nn, zz))
            Mf = np.stack([xx, nn, zz], 1)
            tf = config.fdm_pick(0.5, 0.6)
            f.add(Box(b0 + zz * ln * 0.3, (1.15, tf, ln * 0.32), tf * 0.95, Mf), k=0.15)  # broad lower blade
            f.add(Box(b0 + zz * ln * 0.66, (0.7, tf * 0.9, ln * 0.22), tf * 0.85, Mf), k=0.12)  # narrowing upper blade
            f.add(Cone(b0 + zz * ln * 0.8, tip + zz * 0.3, tf * 0.95, rf(0.32)), k=0.08)  # the sharp point
            for sg2 in (-1, 1):  # raised ribs fanning up each face
                for xo in (-0.55, 0.0, 0.55):
                    f.add(Cone(b0 + xx * xo * 1.3 + nn * sg2 * tf * 0.9, b0 + zz * ln * 0.75 + xx * xo * 0.4 + nn * sg2 * tf * 0.7, 0.24, 0.18), k=0.06)
    # ---- legs on the grounded segments
    ground = H + 0.4
    for i, tg, r in segs:
        if body[i][2] > Z(6.0) or i < 2:
            continue
        sd = _n(np.cross(tg, (0, 0, 1)))
        for sg in (-1, 1):
            hip = body[i] + sd * sg * r * 0.85 + np.array([0, 0, -0.4])
            phase = ((i // 2) + (0 if sg > 0 else 1)) % 2  # alternating gait: one leg swings forward, the next back
            yaw = math.degrees(math.atan2((sd * sg)[1], (sd * sg)[0] * 1.0)) + (18.0 if phase else -14.0) * sg
            lift = phase and (i // 2) % 3 == 0  # every few, a leg raised mid-stride
            pts = _limb_points(hip, 1, yaw, 0.0, [0.8, 1.7, 1.5, 1.3], [26.0 if lift else 20.0, 20.0], ground + (0.9 if lift else 0.0), tar_rel=20.0)
            if max(np.hypot(*p[:2]) for p in pts) > R_top - 1.4:
                continue
            rj = [0.8, 0.7, 0.58, 0.48, 0.42]
            for j in range(len(pts) - 1):
                f.add(Cone(pts[j], pts[j + 1], max(rj[j], rf(0.36)), max(rj[j + 1], rf(0.36))), k=0.06 if j else 0.3)
            for j in range(1, len(pts) - 1):
                f.add(Sphere(pts[j], rj[j] * 1.25), k=0.08)  # knobbed joints
            tipd = _n(pts[-1] - pts[-2])
            f.add(Cone(pts[-1], pts[-1] + _n(tipd + np.array([0, 0, -0.6])) * 0.8, rf(0.38), rf(0.3)), k=0.05)  # hooked claw
    # ---- head: broad armoured head, brow plate, mandibles, gaping toothed mouth, antennae
    hc = body[-1]
    hd = _n(body[-1] - body[-3])
    fwd = _n(hd + np.array([0, -1.0, -0.6]))
    up = _n(np.cross(np.cross(fwd, (0, 0, 1)), fwd))
    if up[2] < 0:
        up = -up
    side = _n(np.cross(fwd, up))
    Fh = np.stack([side, fwd, up], 1)
    P = lambda q: hc + Fh @ np.asarray(q, float)  # noqa: E731
    f.add(Ellipsoid(P((0, 1.4, 0.3)), (3.8, 3.4, 2.8), Fh), k=0.8)
    f.add(Ellipsoid(P((0, 2.4, 1.8)), (3.4, 2.4, 0.9), Fh), k=0.4)  # brow plate
    f.sub(Ellipsoid(P((0, 4.3, -0.5)), (2.8, 2.0, 2.0), Fh), k=0.3)  # a wide gaping mouth
    f.sub(Ellipsoid(P((0, 2.4, -0.5)), (1.6, 2.0, 1.3), Fh), k=0.3)  # the throat beyond it
    for j in range(3):  # ribbed throat
        f.add(Torus(P((0, 2.9 - 0.6 * j, -0.5)), Fh @ np.array([0, 1.0, 0]), 1.45 - 0.15 * j, 0.22), k=0.05)
    for ring, (yy, rr, nt) in enumerate(((3.9, 2.4, 12), (3.2, 1.7, 9))):  # two rings of teeth
        for j in range(nt):
            a = 2 * math.pi * (j + 0.5 * ring) / nt
            q = P((rr * math.cos(a), yy, -0.5 + rr * 0.8 * math.sin(a)))
            f.add(Cone(q, P((rr * 0.6 * math.cos(a), yy + 0.4, -0.5 + rr * 0.5 * math.sin(a))), 0.42, rf(0.3)), k=0.04)
    for sx in (-1, 1):
        for j, (ex, ez, er) in enumerate(((1.9, 1.3, 0.62), (2.5, 0.6, 0.45))):  # two pairs of domed eyes in sockets
            f.sub(Sphere(P((sx * ex, 3.25, ez)), er * 1.3), k=0.1)
            f.add(Sphere(P((sx * ex, 3.05, ez)), er), k=0.05)
        m0 = P((sx * 2.8, 3.2, -0.9))
        m1 = P((sx * 4.4, 6.4, -0.6))
        m2 = P((sx * 3.4, 8.8, -0.7))
        m3 = P((sx * 0.9, 9.4, -0.9))
        f.add(Cone(m0, m1, 1.45, 1.1), k=0.3)  # huge sickle mandibles, gaping wide
        f.add(Cone(m1, m2, 1.1, 0.75), k=0.08)
        f.add(Cone(m2, m3, 0.75, rf(0.36)), k=0.06)
        for t in (0.3, 0.7):  # teeth along the inner edge
            q = m1 + (m2 - m1) * t
            f.add(Cone(q, q + Fh @ np.array([-sx * 1.1, 0.2, 0]), 0.45, rf(0.3)), k=0.04)
        f.apply_ops([(o, p_, kk if j == 0 else 0.03) for j, (o, p_, kk) in enumerate(bezier_tube_ops(
            P((sx * 1.2, 2.4, 2.4)), P((sx * 2.4, 3.2, 4.6)), P((sx * 3.6, 1.6, 5.6)), 0.5, rf(0.38), n=8, k=0.1))])  # antennae sweeping back
    # ---- a tapered tail with spines and two cerci
    t0, t1 = body[0], body[2]
    td = _n(t0 - t1)
    tsd = _n(np.cross(td, (0, 0, 1)))
    f.add(Cone(t0, t0 + td * 3.6 + np.array([0, 0, 0.6]), rad(0) * 0.9, rf(0.35)), k=0.3)
    for j in range(3):
        q = t0 + td * (0.6 + 1.0 * j)
        f.add(Cone(q + np.array([0, 0, 0.6]), q + np.array([0, 0, 1.6 - 0.25 * j]) + td * 0.4, 0.45, rf(0.3)), k=0.06)  # dorsal spines
    for sg in (-1, 1):
        q = t0 + td * 3.0 + np.array([0, 0, 0.4])
        f.add(Cone(q, q + _n(td + tsd * sg * 0.8) * 2.0 + np.array([0, 0, 0.3]), 0.42, rf(0.3)), k=0.06)  # cerci
    # ---- the broken ice hole where the body breaks out
    hc2 = np.array([-11.5, 1.0, Z(0.0)])
    f.add(Torus(hc2 + np.array([0, 0, 0.6]), (0, 0, 1), 5.0, 1.2), k=0.6)
    def pool(X, Y, Zz):  # meltwater pooled round the hole: a flat sheet with a low wall at its edge
        e = np.sqrt(((X - hc2[0]) / 8.0) ** 2 + ((Y - hc2[1]) / 7.2) ** 2) - 1.0
        return np.maximum(e * 7.2, np.maximum(Zz - Z(0.5), (H - 0.6) - Zz))
    f.add(Func(pool, (hc2[0] - 8.0, hc2[1] - 7.2, H - 0.6), (hc2[0] + 8.0, hc2[1] + 7.2, Z(0.5))), k=0.4)
    for R0 in (6.2, 7.0):
        f.add(Torus(hc2 + np.array([0, 0, 0.45]), (0, 0, 1), R0, config.fdm_pick(0.33, 0.45)), k=0.1)  # ripples on it
    for j in range(10):  # broken shards heaved up round the rim, tilted outward, sharp-edged
        a = 2 * math.pi * j / 10 + rng.uniform(-0.15, 0.15)
        q = hc2 + np.array([5.4 * math.cos(a), 5.4 * math.sin(a), 1.0])
        Rr = _frame_z(np.array([math.cos(a) * rng.uniform(0.7, 1.3), math.sin(a) * rng.uniform(0.7, 1.3), 1.0]))
        sz = np.array([rng.uniform(1.2, 2.0), rng.uniform(0.7, 1.1), rng.uniform(0.45, 0.7)])
        f.add(Box(q, sz, 0.15, Rr), k=0.12)
    for j in range(4):  # steam curling up off the warm body where it breaks the ice
        a = 2 * math.pi * j / 4 + 0.7
        q0 = hc2 + np.array([4.2 * math.cos(a), 4.2 * math.sin(a), 1.0])
        for k_ in range(4):
            q = q0 + np.array([0.5 * math.cos(a + k_), 0.5 * math.sin(a + k_), 1.1 * k_])
            f.add(Sphere(q, 0.75 + 0.15 * k_), k=0.45)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=8.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(hc[2] + 3.0 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- ice slabs
    gops = []
    for _ in range(5):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(12.0, 20.0)
        gops.append(("add", Box((r * math.cos(a), r * math.sin(a), Z(0.2)), np.array([2.0, 1.4, 0.5]), 0.2, _frame_z(np.array([rng.normal() * 0.2, rng.normal() * 0.2, 1.0]))), 0.1))
    gf = field_from_ops(gops, config.vox(0.12), pad=0.8)
    Xg, Yg, Zg = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(Zg, gf.d.shape)).astype(np.float32)
    gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + gf.to_manifold() + m_fig


def _rz(deg):
    a = math.radians(deg)
    return np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1.0]])


def measure_height(m):
    """Top of the reared head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/young_remorhaz.py",
#  "items": [
#   {"id": "detail:young_remorhaz", "name": "Young Remorhaz", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.0, "preview": "dnd-minis/previews/detail/young_remorhaz.jpg", "hp": 93, "armor_class": 14, "challenge": 5.0, "stat_block": "Young Remorhaz (Monster Manual 2014)", "engraved": "HP 93",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["fire", "piercing"],
#     "environment": ["arctic", "mountain"],
#     "features": ["antennae", "heat fins", "mandibles", "many legs", "segmented body"],
#     "immunity": ["cold", "fire"],
#     "pose": ["reared out of the ice, jaws gaping"],
#     "race": ["remorhaz"],
#     "role": ["ambusher"],
#     "weapons": ["bite"]}}
#  ]}
# ///
