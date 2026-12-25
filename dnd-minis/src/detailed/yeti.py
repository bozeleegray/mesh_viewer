"""Yeti, Large, 50 mm base: a hulking, shaggy beast of the high glaciers, rearing up on a snowdrift to roar,
one long arm flung up with its claws spread and the other dragging low, its whole body hung with long,
matted, frost-clotted white fur, on a wind-scoured snowfield with ice rocks and a half-buried shield.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), built ape-like: a massive
chest and shoulders, a short neck, a hunched back, very long arms, short heavy legs and broad flat feet.
Fur: long, layered locks combed down the body over a shaggy noise-textured coat. Each lock is cast
from inside a limb or the torso, follows the surface down and with the wind (re-projected onto the coat
so it lies in it), and is laid as a chain of soft, flat ellipsoids tapering to its tip; some tips carry
a clot of frost. The locks are densest on the back, shoulders, forearms and legs. Face: a bare, flat,
ape-like face with a heavy brow, deep-set small eyes, a broad flat nose and a wide roaring gape with big
fangs, incisors and a grooved tongue. Hands: broad, heavy paws (`_paw`): a thick palm, four short stout
fingers and a thumb, with thick hooked claws. Icicles hang from the fur of the elbows, forearm and chin.
Feet: broad, with stubby clawed toes.

Base (rocky): a snowfield, a snow sheet whose drifts are carved by the wind into sastrugi (sharp ridges
with scooped lee faces), a line of the yeti's footprints, a scoured ice patch with cracks, ice rocks, a
half-buried round shield (iron rim, boss, crossed bands, plank seams) and scattered bones.

Engraved HP 51 (SRD 5.1 Yeti).

Conventions: millimetres, Z up, the yeti faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise2, Noise3, Sphere
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops, bone_ops

META = {"name": "Yeti", "diam": 50.0, "size": "L", "height": 50.0, "color": (230, 232, 236)}
TAGS = {"category": "monster", "race": "yeti", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["claws", "chilling gaze"], "gear": [], "armor": "none",
        "features": ["shaggy fur", "fangs", "claws", "roaring"], "pose": "rearing roar, arm raised"}
HEAD_TOP = None


def _paw(f, wr, fwd, palm, s, spread, curl, rf):
    """A broad, heavy paw: a thick palm pad, four short stout fingers and a thumb, thick hooked claws."""
    fwd = _n(fwd)
    pn = _n(np.asarray(palm, float) - fwd * (np.asarray(palm, float) @ fwd))
    sd = np.cross(pn, fwd)
    c = wr + fwd * 1.3 * s
    M = np.stack([sd, pn, fwd], 1)
    f.add(Ellipsoid(c, np.array([1.35, 0.85, 1.25]) * s, M), k=0.5)
    claws = []
    for j, x in enumerate((-0.95, -0.32, 0.32, 0.95)):
        a = math.radians(spread * x)
        d = _n(fwd * math.cos(a) + sd * math.sin(a))
        k0 = c + sd * x * s + fwd * 0.9 * s
        cu = math.radians(curl)
        k1 = k0 + (d * math.cos(cu * 0.5) + pn * math.sin(cu * 0.5)) * 0.9 * s
        k2 = k1 + (d * math.cos(cu) + pn * math.sin(cu)) * 0.7 * s
        f.add(Cone(k0, k1, 0.48 * s, 0.42 * s), k=0.15)
        f.add(Cone(k1, k2, 0.42 * s, 0.38 * s), k=0.1)
        cd = _n(d * math.cos(cu * 1.4) + pn * math.sin(cu * 1.4))
        claws.append((k2, cd))
    t0 = c - sd * 1.1 * s + fwd * 0.1 * s
    t1 = t0 - sd * 0.5 * s + fwd * 0.8 * s + pn * 0.4 * s
    f.add(Cone(t0, t1, 0.5 * s, 0.4 * s), k=0.15)
    claws.append((t1, _n(fwd + pn * 0.6)))
    for q, cd in claws:  # thick hooked claws
        m = q + cd * 0.7 * s
        f.add(Cone(q, m, 0.34 * s, 0.26 * s), k=0.05)
        f.add(Cone(m, m + _n(cd + pn * 0.9) * 0.55 * s, 0.26 * s, rf(0.3)), k=0.04)


def build(seed=1051):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.6, "pelvis": (0.0, 2.0, Z(16.0)), "pelvis_rot": (6, 0, -6), "chest_rot": (14, 0, -12),
            "head_rot": (-30, 0, 10), "span_mul": 1.25, "head_scale": 1.0, "leg_mul": 0.8, "arm_mul": 1.3,
            "ankle": {-1: (-5.0, -3.0, Z(2.6)), 1: (5.0, 5.0, Z(2.6))},
            "toe": {-1: (-0.25, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.4, -1.0, 0.0), 1: (0.4, -1.0, 0.0)},
            "hand": {-1: (-13.0, -6.0, Z(44.0)), 1: (13.0, -7.0, Z(9.0))},
            "elbow_pole": {-1: (-1.0, 0.4, -0.4), 1: (1.0, 0.6, 0.0)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc = J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=0.4, chest_mul=1.4)
    ops += [("add", Ellipsoid(Pc((0, 0.9, 1.4)), np.array([4.6, 2.6, 2.6]) * s, Rc), 1.0),  # hunched shoulders
            ("add", Ellipsoid(Pc((0, -0.6, -1.0)), np.array([3.6, 2.6, 3.0]) * s, Rc), 1.0)]  # deep chest and belly
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.4, bare_forearm=False)
        ops += leg_ops(J, sx, trouser=1.45)
        ops.append(("add", Sphere(J[("sh", sx)] + np.array([0, 0.3, 0.4]), 2.8), 0.9))
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        sd = np.cross(tf, (0, 0, 1))
        fc = np.array([an[0], an[1], Z(1.0)]) + tf * 1.8
        ops += [("add", Cone(an + np.array([0, 0, 0.8]), fc, 2.2, 1.9), 0.6),
                ("add", Ellipsoid(fc + tf * 0.9, (2.4, 1.3, 2.8), np.stack([sd, np.array([0, 0, 1.0]), tf], 1)), 0.6)]
        for a in (-1.2, -0.4, 0.4, 1.2):  # stubby clawed toes
            q = fc + tf * 3.3 + sd * a * 1.2
            ops += [("add", Sphere(q + np.array([0, 0, -0.2]), 0.75), 0.3),
                    ("add", Cone(q + tf * 0.4, q + tf * 1.4 + np.array([0, 0, -0.6]), 0.45, rf(0.3)), 0.06)]
    # head: low and heavy, a bare flat face
    Rh = J["Rh"]
    hc = J["head"]
    P = lambda q: hc + Rh @ (np.asarray(q, float) * s)  # noqa: E731
    ops += [("add", Ellipsoid(P((0, 0.4, 0.3)), np.array([2.2, 2.2, 2.1]) * s, Rh), 0.8),
            ("add", Ellipsoid(P((0, -1.4, -0.7)), np.array([1.9, 1.3, 1.4]) * s, Rh), 0.6),  # broad muzzle
            ("add", Ellipsoid(P((0, -1.0, -2.55)), np.array([1.6, 1.3, 0.8]) * s, Rh), 0.5),  # jaw dropped wide open
            ("add", Cone(J["neck"] - np.array([0, 0, 1.0]), P((0, 0.4, -0.8)), 2.4 * s * 0.8, 1.8 * s * 0.8), 1.0)]
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(56.0)), h)
    f.apply_ops(ops)
    # ---- shaggy coat
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.8
    n1, n2 = Noise3(1.2, seed), Noise3(0.5, seed + 1)
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] - 0.16 * np.abs(n1(Xb, Yb, Zb)) + 0.05 * n2(Xb, Yb, Zb)).astype(np.float32)
    # ---- long, layered, combed fur strands lying along the body, frost clumps at many tips
    wind = np.array([0.15, 0.6, 0.0])
    sr0, st = config.fdm_pick(0.6, 0.65), config.fdm_pick(0.5, 0.6)  # strand half-width, half-thickness
    anchors = [(J["chest"], 60, 9.0), (J["pelvis"], 32, 8.0), (J["head"] + J["Rh"] @ np.array([0, 1.2, 0.6]) * J["s"], 18, 6.0),
               (Pc((0, 1.5, 0.5)), 40, 9.0)]
    for sx in (-1, 1):
        anchors += [((J[("sh", sx)] + J[("elbow", sx)]) / 2, 20, 5.0), ((J[("elbow", sx)] + J[("wrist", sx)]) / 2, 20, 5.0),
                    ((J[("hip", sx)] + J[("knee", sx)]) / 2, 24, 5.0), ((J[("knee", sx)] + J[("ankle", sx)]) / 2, 18, 4.0),
                    (J[("sh", sx)], 12, 5.0)]
    tips = []
    for o, n, tm in anchors:
        for _ in range(n):
            d = _n(rng.normal(size=3) * np.array([1.0, 1.0, 0.6]))
            tp = f.surface_point(o, d, t_max=tm)
            if tp is None or tp[2] < Z(3.0):
                continue
            ln = rng.uniform(3.0, 5.6)
            fall = np.array([0, 0, -1.0]) + wind + rng.normal(size=3) * 0.15
            fall = fall - d * (fall @ d)
            if np.linalg.norm(fall) < 0.4:  # on top of a surface: no way down, skip
                continue
            fall = _n(fall)  # along the surface, downward
            if fall[2] > -0.25:
                continue
            m0 = f.surface_point(o, tp + fall * ln * 0.5 - o, t_max=tm + 4)
            if m0 is None:
                continue
            e0 = f.surface_point(o, m0 + fall * ln * 0.5 - o, t_max=tm + 6)
            end = m0 + fall * ln * 0.5
            if e0 is not None and np.linalg.norm(e0 - end) < 1.2:
                end = e0 + d * 0.25  # the tip lies on the coat below
            if end[2] < Z(1.0):
                continue
            p0, p1, p2 = tp + d * 0.05, m0 + d * 0.2, end
            q = [(1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t * t * p2 for t in np.linspace(0, 1, 6)]
            for i in range(5):  # a soft, flat, combed lock lying along the coat, tapering to its tip
                a0, a1 = q[i], q[i + 1]
                zz = _n(a1 - a0)
                yy = _n(d - zz * (d @ zz))
                w = sr0 * 1.5 * (1 - 0.12 * i)
                f.add(Ellipsoid((a0 + a1) / 2, (w, st, np.linalg.norm(a1 - a0) * 0.75 + 0.1), np.stack([np.cross(yy, zz), yy, zz], 1)), k=0.22)
            tips.append((end, fall))
    for end, fall in tips[::5]:  # frost clotted on some strand tips
        f.add(Ellipsoid(end - fall * 0.2, (0.6, 0.45, 0.8), _fz(fall)), k=0.2)
    for sx in (-1, 1):
        wr, el = J[("wrist", sx)], J[("elbow", sx)]
        _paw(f, wr, J[("hand", sx)] - el, np.array([0.3, -1.0, 0.2]) if sx < 0 else np.array([-1.0, 0.0, -0.3]),
             s * 1.15, 30.0 if sx < 0 else 18.0, 25.0 if sx < 0 else 30.0, rf)
    # ---- face: heavy brow, small deep eyes, flat nose, a wide roaring gape with big fangs and a tongue
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, Rh)  # noqa: E731
    f.add(E((0, -2.2, 0.55), (1.7, 0.5, 0.42)), k=0.3)  # heavy brow
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.66, -2.55, 0.0)), 0.6), k=0.12)  # deep-set eyes
        f.add(Sphere(P((sx * 0.66, -2.2, 0.0)), rf(0.38)), k=0.04)
        f.sub(Sphere(P((sx * 0.35, -3.0, -0.72)), 0.32), k=0.05)  # nostrils
    f.add(E((0, -2.75, -0.6), (0.75, 0.42, 0.4)), k=0.2)  # broad flat nose
    f.sub(E((0, -2.55, -1.8), (1.4, 1.2, 0.9)), k=0.15)  # wide gaping mouth
    f.add(E((0, -2.0, -2.4), (0.8, 1.0, 0.3)), k=0.15)  # the tongue on the mouth floor
    f.sub(Cone(P((0, -2.7, -2.2)), P((0, -1.4, -2.2)), 0.1, 0.1), k=0.04)  # its groove
    fr_ = config.fdm_pick(0.5, 0.6)
    for sx in (-1, 1):
        f.add(Cone(P((sx * 0.9, -2.75, -1.1)), P((sx * 0.85, -2.85, -1.85)), rf(fr_), rf(0.3)), k=0.05)  # upper fangs
        f.add(Cone(P((sx * 0.8, -2.65, -2.65)), P((sx * 0.76, -2.8, -2.0)), rf(fr_ * 0.9), rf(0.3)), k=0.05)  # lower fangs
        for j in range(2):
            x = sx * (0.38 - 0.2 * j)
            f.add(Cone(P((x, -2.85, -1.1)), P((x, -2.9, -1.4)), rf(0.32), rf(0.3)), k=0.03)  # incisors
    # ---- icicles hanging from the fur of the arms and chin
    for o, n_ in ((J[("elbow", -1)], 4), (J[("elbow", 1)], 4), ((J[("elbow", 1)] + J[("wrist", 1)]) / 2, 3), (P((0, -1.0, -3.0)), 3)):
        for _ in range(n_):
            dv = _n(np.array([rng.normal() * 0.4, rng.normal() * 0.4, -1.0]))
            tp = f.surface_point(o, dv, t_max=6.0)
            if tp is not None and tp[2] > Z(5.0):
                ln = rng.uniform(1.2, 2.2)
                f.add(Cone(tp + np.array([0, 0, 0.3]), tp - np.array([0, 0, ln]), config.fdm_pick(0.45, 0.55), rf(0.3)), k=0.08)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- snowfield: a snow sheet with drifts carved into sastrugi, footprints, an ice patch with cracks,
    # ice rocks, a half-buried shield and bones
    ground = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(7.0)), config.vox(0.12))
    Xg, Yg, Zg = ground.grid()
    rr_ = np.sqrt(Xg ** 2 + Yg ** 2)
    nz = Noise2(2.2, seed + 3)
    snow = 0.15 * nz(np.broadcast_to(Xg, rr_.shape), np.broadcast_to(Yg, rr_.shape))
    ground.d = np.broadcast_to(np.maximum(Zg - Z(0.55) - snow, rr_ - (R_top - 1.0)), ground.d.shape).astype(np.float32)
    wd = _n(np.array([0.35, 1.0, 0.0]))  # the wind
    wsd = np.array([-wd[1], wd[0], 0.0])
    Mw = np.stack([wsd, wd, np.array([0, 0, 1.0])], 1)
    for c, r in (((-12.0, -10.0), 4.0), ((12.0, 10.0), 4.6), ((-14.0, 8.0), 3.4), ((6.0, -16.0), 3.0)):
        cc = np.array([c[0], c[1], Z(-0.4)])
        ground.add(Ellipsoid(cc, (r * 0.8, r * 1.5, 1.9), Mw), k=0.8)  # drift, long along the wind
        for j in range(3):  # sastrugi: sharp wind-carved ridges with a scooped lee face
            q = cc + wsd * (j - 1) * r * 0.45 + wd * r * 0.2 * j + np.array([0, 0, 1.4 - 0.2 * j])
            ground.add(Ellipsoid(q, (0.55, r * 0.9, 0.9), Mw), k=0.4)
            ground.sub(Ellipsoid(q + wd * r * 0.55 + wsd * 0.6 + np.array([0, 0, 0.6]), (0.7, r * 0.55, 0.9), Mw), k=0.25)
    for fx, fy, yaw in ((-4.5, 10.5, -10.0), (5.5, 16.5, 5.0), (-3.0, 20.0, -5.0)):  # its footprints behind it
        a = math.radians(yaw)
        Rz = np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1.0]])
        ground.add(Ellipsoid((fx, fy, Z(0.5)), (2.6, 3.6, 0.5), Rz), k=0.4)  # snow pushed up round it
        ground.sub(Ellipsoid((fx, fy + 0.4, Z(1.05)), (1.9, 2.6, 0.75), Rz), k=0.2)
        for x in (-1.1, -0.37, 0.37, 1.1):
            ground.sub(Sphere(np.array([fx, fy, Z(0.95)]) + Rz @ np.array([x, -2.5, 0]), 0.6), k=0.15)  # toe dents
    ic = np.array([-3.0, -14.0])
    ground.sub(Ellipsoid((ic[0], ic[1], Z(0.8)), (6.0, 3.6, 0.55)), k=0.5)  # a scoured patch of bare ice
    cw = config.fdm_pick(0.22, 0.42)
    for _ in range(6):  # cracks in the ice
        a = rng.uniform(0, 2 * math.pi)
        p0 = ic + rng.normal(size=2) * 0.8
        for j in range(4):
            a += rng.uniform(-0.5, 0.5)
            p1 = p0 + np.array([math.cos(a) * 1.4, math.sin(a) * 0.9])
            ground.sub(Cone(np.r_[p0, Z(0.15)], np.r_[p1, Z(0.15)], cw, cw * 0.8), k=0.03)
            p0 = p1
    for c in ((16.0, -6.0), (-6.0, 16.0)):
        ground.add(Ellipsoid((c[0], c[1], Z(0.6)), (2.6, 2.0, 2.2)), k=0.3)
        ground.add(Ellipsoid((c[0] + 1.6, c[1] + 0.8, Z(0.2)), (1.5, 1.2, 1.4)), k=0.2)
    sc_ = np.array([-17.0, -2.0, Z(1.0)])
    Rsh = _tilt_x(55)
    nsh = Rsh @ np.array([0, 0, 1.0])
    ground.add(Ellipsoid(sc_, (3.3, 3.3, 0.55), Rsh), k=0.1)  # a round shield, tilted into the snow
    ground.add(Torus(sc_ + nsh * 0.35, nsh, 3.05, 0.42), k=0.08)  # iron rim
    ground.add(Sphere(sc_ + nsh * 0.5, 0.95), k=0.15)  # boss
    for ang in (0.0, math.pi / 2):  # crossed iron bands
        dv = Rsh @ np.array([math.cos(ang), math.sin(ang), 0])
        ground.add(Cone(sc_ + nsh * 0.5 - dv * 2.9, sc_ + nsh * 0.5 + dv * 2.9, 0.3, 0.3), k=0.06)
    for x in (-1.6, -0.6, 0.6, 1.6):  # plank seams
        dv = Rsh @ np.array([0, 1.0, 0])
        q = sc_ + Rsh @ np.array([x, 0, 0.55])
        ground.sub(Cone(q - dv * 2.6, q + dv * 2.6, 0.12, 0.12), k=0.03)
    for op, p_, k_ in bone_ops(np.array([3.0, 15.0, Z(0.6)]), np.array([9.0, 17.0, Z(0.6)]), r=0.7, knob=1.1):
        ground.apply(p_, op, k_)
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def _fz(z):
    z = _n(z)
    x = _n(np.cross((0.3, 0.1, 1.0) if abs(z[2]) < 0.9 else (1.0, 0, 0), z))
    return np.stack([x, np.cross(z, x), z], 1)


def _tilt_x(deg):
    a = math.radians(deg)
    return np.array([[1.0, 0, 0], [0, math.cos(a), -math.sin(a)], [0, math.sin(a), math.cos(a)]])


def measure_height(m):
    """Crown of the head above the base top (raised arm excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yeti.py",
#  "items": [
#   {"id": "detail:yeti", "name": "Yeti", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/yeti.jpg", "hp": 51, "armor_class": 12, "challenge": 3.0, "stat_block": "Yeti (Monster Manual 2014)", "engraved": "HP 51",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["cold", "slashing"],
#     "environment": ["arctic", "mountain"],
#     "features": ["claws", "fangs", "roaring", "shaggy fur"],
#     "immunity": ["cold"],
#     "pose": ["rearing roar, arm raised"],
#     "race": ["yeti"],
#     "role": ["brute"],
#     "weapons": ["chilling gaze", "claws"]}}
#  ]}
# ///
