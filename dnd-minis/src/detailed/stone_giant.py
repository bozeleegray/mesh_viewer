"""Stone Giant, Huge, on the 50 mm Large base (#1162): a gaunt, grey recluse of the deep mountains, braced in a wide
stance with a boulder heaved over his head, about to bring it down on whoever walked into his gallery.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), tall, long-limbed and lean.
- Head: bald and long, a shelf of a brow over deep-set eyes, flat broken nose, hollow cheeks, a slab of a chin and
  teeth bared with the effort.
- Body: bare, with the muscles cut as planes; the skin is split by shallow fissures like weathered rock (resin and
  FDM), and rings are carved round the upper arms and shins.
- Boulder: a faceted, cracked block, the fingers laid over its real surface (rays from its centre).
- Dress: a kilt of hide lappets, a twisted rope belt with a stone toggle, a necklace of drilled pebbles, bare feet.

Base (cave rock): a standing stone he has carved with spirals and chevrons, stalagmites, a balanced cairn, the
broken pieces of his first throw, and a round shield and helmet for scale.

FDM: thicker thongs, hems and shield; the finest carving left out.

Name, size and hit points from SRD 5.2 (CC-BY-4.0); original sculpt.

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise2, Noise3, OpList, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus, bare_foot_ops
from detailed.frost_giant import _hull
from detailed.ghoul import _flap
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops, two_bone
from detailed.undead import Tube, spline

META = {"name": "Stone Giant", "diam": 50.0, "size": "L", "height": 45.0, "color": (178, 174, 165)}
TAGS = {"category": "monster", "race": "stone giant", "creature_type": "giant", "role": "boulder thrower",
        "weapons": ["boulder"], "gear": ["hide kilt", "rope belt", "pebble necklace"], "armor": "none",
        "features": ["bald head", "fissured skin", "carved standing stone", "stalagmites", "cairn", "broken shield", "helmet"],
        "pose": "wide stance, boulder raised over his head in both hands"}
HEAD_TOP = None
UP = np.array([0, 0, 1.0])


def _rock(c, rad, rng, n=16, ext=None, flat=None):
    """Faceted boulder: random tangent planes of an ellipsoid with radii rad; flat: (normal, distance) extra cuts."""
    c, rad = np.asarray(c, float), np.asarray(rad, float)
    ns, ds = [], []
    for i in range(n):  # Fibonacci directions with jitter, so that the facets stay even
        z = 1 - 2 * (i + 0.5) / n
        a = 2.39996 * i
        d = _n(np.array([math.sqrt(1 - z * z) * math.cos(a), math.sqrt(1 - z * z) * math.sin(a), z]) + rng.normal(size=3) * 0.16)
        ns.append(d)
        ds.append(float(np.linalg.norm(d * rad)) * rng.uniform(0.86, 1.0))
    for nn, dd in flat or ():
        ns.append(nn)
        ds.append(dd)
    return _hull(c, ns, ds, float(rad.max()) * 1.5 if ext is None else ext)


def build(seed=1162):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, fdm = config.fdm_pick, config.FDM
    h = config.vox(0.165)
    Z = lambda z: H + z  # noqa: E731
    G = H + 0.15
    rng = np.random.default_rng(seed)
    nz = Noise3(1.0, seed)
    f = Field((-R - 0.5, -R - 0.5, H - 0.7), (R + 0.5, R + 0.5, Z(66.0)), h)
    crag = lambda X, Y, Zz: 0.17 * nz(X * 0.7, Y * 0.7, Zz * 0.7) + 0.06 * nz(X * 2.2, Y * 2.2, Zz * 2.2)  # noqa: E731

    # ---- the boulder first: the hands are fitted to its surface
    Bc = np.array([0.4, -0.6, Z(54.6)])
    f.add(Displace(_rock(Bc, (9.2, 7.4, 6.6), rng, 20), crag, 0.25))
    for q in range(3):  # cracks running over it
        a0 = rng.uniform(0, 6.28)
        u = _n(rng.normal(size=3))
        v = _n(np.cross(u, (0.3, 0.2, 1.0)))
        pts = []
        for t in np.linspace(0, 1.7, 9):
            d = u * math.cos(a0 + t) + v * math.sin(a0 + t) + 0.13 * rng.normal(size=3)
            p = f.surface_point(Bc, d, t_max=14)
            if p is not None:
                pts.append(p)
        f.sub(Tube(pts, np.interp(np.linspace(0, 1, len(pts)), [0, 0.5, 1], [0.12, 0.34, 0.12]).tolist()), k=0.08)
    grip = {}
    for sx in (-1, 1):
        d0 = _n(np.array([sx * 0.86, -0.06, -0.5]))
        p = f.surface_point(Bc, d0, t_max=14)
        grip[sx] = (d0, p, [])
        for j in range(4):  # finger paths: up over the side of the stone, fanned front to back
            yy = (-0.33 + 0.2 * j)
            path = []
            for t in (0.12, 0.3, 0.48, 0.66 - 0.05 * abs(j - 1.4)):
                q = f.surface_point(Bc, d0 + np.array([0, yy * (0.8 + 0.5 * t), 1.25 * t]), t_max=14)
                path.append(q + _n(q - Bc) * 0.42)
            grip[sx][2].append(path)
        path = []
        for t in (0.0, 0.5, 1.0):  # thumb: forward under the front
            q = f.surface_point(Bc, d0 + np.array([-sx * 0.22 * t, -0.3 - 0.34 * t, 0.02 + 0.05 * t]), t_max=14)
            path.append(q + _n(q - Bc) * 0.42)
        grip[sx][2].append(path)

    pose = dict(scale=1.5, pelvis=(0.0, 1.6, Z(22.0)), pelvis_rot=(3, 0, -8), chest_rot=(-7, 0, 6),
                head_rot=(14, 0, 4), head_scale=1.06, span_mul=1.12, arm_mul=1.17, leg_mul=1.04, torso_mul=1.03,
                ankle={-1: (-9.2, 6.6, Z(2.5)), 1: (8.0, -6.4, Z(2.5))},
                knee_pole={-1: (-0.55, -1.0, 0.0), 1: (0.45, -1.0, 0.2)}, toe={-1: (-0.6, -1, 0), 1: (0.3, -1, 0)},
                hand={sx: grip[sx][1] + grip[sx][0] * 1.0 for sx in (-1, 1)},
                elbow_pole={-1: (-1.0, -0.35, 0.0), 1: (1.0, -0.35, 0.0)})
    J = solve_pose(pose)
    s, hs, Rc, Rp, Rh = J["s"], J["hs"], J["Rc"], J["Rp"], J["Rh"]
    for sx in (-1, 1):  # the shoulders ride up and in with the raised arms
        sh = J[("sh", sx)] + Rc @ (np.array([-sx * 0.1, 0.0, 0.75]) * s)
        el, hand = two_bone(sh, pose["hand"][sx], 5.4 * s * 1.13, 5.4 * s * 1.13, np.array(pose["elbow_pole"][sx]))
        J.update({("sh", sx): sh, ("elbow", sx): el, ("wrist", sx): el + (hand - el) * (4.6 / 5.4), ("hand", sx): hand})
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    P = lambda q: J["head"] + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r, M=None: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh if M is None else Rh @ M)  # noqa: E731
    Ec = lambda q, r, M=None: Ellipsoid(Pc(q), np.asarray(r, float) * s, Rc if M is None else Rc @ M)  # noqa: E731

    # ---- body, in its own field so that relief and blends never touch the boulder
    b = Field(f.lo, f.lo + f.h * (np.array(f.d.shape) - 1), h)
    b.d = np.full(f.d.shape, 1.0e3, np.float32)
    o = OpList()
    o.ops += torso_ops(J, belly=0.1, chest_mul=1.16)
    for sx in (-1, 1):
        o.ops += leg_ops(J, sx, trouser=1.1)
    for sx in (-1, 1):
        o.add(Ec((sx * 1.55, -1.75, 1.15), (1.6, 0.85, 1.15), rot_matrix(0, sx * 14, 0)), 0.35)  # pectorals
        o.add(Ec((sx * 2.75, 0.35, 0.3), (1.2, 1.6, 2.7), rot_matrix(0, sx * 12, 0)), 0.45)  # lats
        o.add(Ec((sx * 1.9, 1.75, 1.35), (1.35, 0.7, 1.4), rot_matrix(0, -sx * 18, 0)), 0.35)  # shoulder blades
        o.add(Tube([Pc((sx * 0.6, 1.95, 1.8)), Pc((sx * 0.62, 2.05, -0.6)), Pp((sx * 0.7, 1.9, 2.8)), Pp((sx * 0.8, 1.9, 0.8))], [0.85, 0.95, 0.9, 0.7]), 0.35)
        o.add(Cone(Pc((sx * 0.35, -1.6, 2.65)), J[("sh", sx)] + Rc @ np.array([-sx * 0.8, -1.2, -0.4]), 0.36 * s, 0.42 * s), 0.4)  # collar bones
        for i, (z, w) in enumerate(((-1.0, 0.72), (-2.0, 0.7), (-3.0, 0.66))):  # stomach
            o.add(Ec((sx * 0.72, -1.95 + 0.17 * i, z - 0.15), (w, 0.55, 0.52)), 0.2)
        for i in range(4):  # ribs and serratus
            o.add(Tube([Pc((sx * (2.75 - 0.12 * i), -0.5, -0.2 - 0.75 * i)), Pc((sx * (2.3 - 0.14 * i), -1.5, -0.65 - 0.75 * i))], [0.42, 0.3]), 0.25)
        o.add(Ellipsoid(Pp((sx * 2.3, -0.7, 1.9)), np.array([0.7, 1.1, 1.2]) * s, Rp), 0.4)
        # neck cords
        o.add(Cone(P((sx * 1.35, 0.1, -1.6)), Pc((sx * 0.35, -1.45, 2.7)), 0.5, 0.45), 0.3)
    for sx in (-1, 1):
        o.ops += arm_ops(J, sx, sleeve=1.16, bare_forearm=False)
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(el - sh)
        fr = _n(np.cross(np.cross(ax, _n(wr - el)), ax))
        M = np.stack([np.cross(fr, ax), fr, ax], 1)
        ln = float(np.linalg.norm(el - sh))
        o.add(Ellipsoid(sh + ax * ln * 0.54 + fr * 0.75, (1.55, 1.45, 2.8), M), 0.2)  # biceps
        for w in (-0.6, 0.6):
            o.add(Ellipsoid(sh + ax * ln * 0.5 - fr * 0.85 + M[:, 0] * w, (1.2, 1.2, 2.9), M), 0.2)
        for w in (-1.0, 0.0, 1.0):  # deltoid in three heads
            o.add(Ellipsoid(sh + ax * 1.0 + M[:, 0] * w * 0.9 - fr * 0.15 * (1 - abs(w)), (1.15, 1.9, 2.7), M), 0.18)
        o.add(Sphere(el - fr * 0.45, 1.0), 0.3)
        fa = _n(wr - el)
        Mf = np.stack([_n(np.cross(fr, fa)), _n(fr - fa * (fr @ fa)), fa], 1)
        for w in (-0.7, 0.7):
            o.add(Ellipsoid(el + fa * 2.7 + Mf[:, 0] * w, (1.15, 1.5, 2.7), Mf), 0.22)
        # legs: quadriceps, kneecap, shin
        hp, kn, an = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
        t_ = _n(kn - hp)
        kf = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
        kf = _n(kf - t_ * (kf @ t_))
        Mt = np.stack([np.cross(kf, t_), kf, t_], 1)
        tl = float(np.linalg.norm(kn - hp))
        for w in (-1, 1):
            o.add(Ellipsoid(kn - t_ * 3.0 + Mt[:, 0] * w * 0.95 + kf * 0.65, (0.95, 0.95, 2.3), Mt), 0.25)
        o.add(Ellipsoid(hp + t_ * tl * 0.55 + kf * 1.25, (1.0, 0.9, 3.4), Mt), 0.25)
        o.add(Ellipsoid(kn + kf * 1.05, (0.95, 0.6, 1.1), Mt), 0.2)
        c_ = _n(an - kn)
        kf = _n(kf - c_ * (kf @ c_))
        Ms = np.stack([np.cross(kf, c_), kf, c_], 1)
        for w in (-0.6, 0.6):
            o.add(Ellipsoid(kn + c_ * 3.4 - kf * 0.75 + Ms[:, 0] * w, (0.95, 1.05, 2.8), Ms), 0.22)
        o.add(Cone(kn + c_ * 1.2 + kf * 0.85, an + kf * 0.55, 0.55, 0.45), 0.3)
        bf, bd = bare_foot_ops(an, J[("toe", sx)], G - 0.1, s=1.28 * s)
        o.ops += bf + bd
    b.apply_ops(o.ops)

    # ---- hands: palm, then fingers along the stone
    ho = OpList()
    for sx in (-1, 1):
        d0, p, paths = grip[sx]
        c = p + d0 * 0.75
        wr = J[("wrist", sx)]
        ho.add(Cone(wr, c - UP * 0.2, 1.05, 1.0), 0.4)
        ho.add(Ellipsoid(c + UP * 0.35, (0.8, 1.75, 1.6), np.stack([d0, np.cross(_n(np.cross(d0, (0, 1.0, 0))), d0), _n(np.cross(d0, (0, 1.0, 0)))], 1)), 0.35)
        for j, path in enumerate(paths):
            base = c + np.array([0, (-1.15 + 0.78 * j) if j < 4 else -1.1, 0.8 if j < 4 else -0.3])
            r_ = 0.6 if j < 4 else 0.68
            ho.add(Tube(spline([base] + path, 3), np.linspace(r_ + 0.05, r_ - 0.08, 3 * len(path) + 1).tolist()), 0.12)
            if j < 4:
                ho.add(Sphere(path[1], r_ + 0.08), 0.08)  # knuckle
    b.apply_ops(ho.ops)

    # ---- fissured skin: shallow grooves along the borders of 3D cells, broken up by noise
    idx = np.nonzero(np.abs(b.d) < 0.8)
    W = b.lo + b.h * np.stack(idx, 1)
    cell = 4.3
    g = np.stack(np.meshgrid(*[np.arange(a_, b_, cell) for a_, b_ in ((-26, 27), (-26, 27), (H - 4, H + 66))], indexing="ij"), -1).reshape(-1, 3)
    g = g + rng.uniform(-0.45, 0.45, g.shape) * cell
    Wq = W + 0.5 * np.stack([nz(W[:, 0] * 0.7 + 9 * i, W[:, 1] * 0.7, W[:, 2] * 0.7) for i in range(3)], 1)
    dd, _ = cKDTree(g).query(Wq, k=2, workers=-1)
    gap = dd[:, 1] - dd[:, 0]
    keep = np.clip((nz(W[:, 0] * 0.28, W[:, 1] * 0.28, W[:, 2] * 0.28) + 0.18) / 0.25, 0, 1)
    keep *= np.clip((np.linalg.norm(W - J["head"], axis=1) - 5.4) / 1.5, 0, 1)  # face kept clear
    keep *= np.clip((W[:, 2] - Z(3.4)) / 1.0, 0, 1) * np.clip((Z(47.0) - W[:, 2]) / 1.0, 0, 1)
    groove = np.clip(1 - gap / fp(0.42, 0.6), 0, 1)
    rough = 0.05 * nz(W[:, 0] * 1.3, W[:, 1] * 1.3, W[:, 2] * 1.3)
    b.d[idx] = (b.d[idx] + 0.3 * groove * keep + rough).astype(np.float32)
    for sx in (-1, 1):  # carved rings round the upper arms and shins
        for a_, e_, ts, r_ in ((J[("sh", sx)], J[("elbow", sx)], (0.66, 0.76), 0.2), (J[("knee", sx)], J[("ankle", sx)], (0.5, 0.6), 0.2)):
            ax = _n(e_ - a_)
            e1 = _n(np.cross(ax, (0.2, 1.0, 0.1)))
            e2 = np.cross(ax, e1)
            for t in ts:
                pts = [b.surface_point(a_ + (e_ - a_) * t, e1 * math.cos(q) + e2 * math.sin(q), t_max=3.2) for q in np.linspace(0, 2 * math.pi, 25)]
                pts = [p_ for p_ in pts if p_ is not None]
                b.sub(Tube(pts, [r_] * len(pts)), k=0.08)
    f.d = np.minimum(f.d, b.d)

    # ---- head: long, bald, heavy-browed
    f.apply_ops([("add", E((0, 0.25, 0.35), (1.8, 2.2, 2.35)), 0.3), ("add", E((0, -0.75, -1.35), (1.5, 1.4, 1.75)), 0.6),
                 ("add", E((0, -1.75, 0.62), (1.62, 0.6, 0.42)), 0.25), ("add", Box(P((0, -1.75, -2.75)), np.array([0.92, 0.6, 0.62]) * hs, 0.4 * hs, Rh), 0.35)])
    for sx in (-1, 1):
        f.add(E((sx * 1.18, -1.5, -0.5), (0.55, 0.6, 0.34), rot_matrix(0, sx * 18, 0)), k=0.4)  # cheekbones
        f.sub(E((sx * 1.42, -1.35, -1.55), (0.42, 0.7, 0.62)), k=0.35)  # hollow cheeks
        f.add(E((sx * 1.2, -0.45, -2.1), (0.36, 0.85, 0.5)), k=0.5)  # jaw angle
        f.sub(E((sx * 0.74, -2.28, 0.05), (0.5, 0.5, 0.33)), k=0.12)
        f.add(Sphere(P((sx * 0.72, -1.8, 0.0)), 0.34 * hs), k=0.03)
        f.add(E((sx * 0.72, -2.0, -0.28), (0.46, 0.2, 0.12)), k=0.07)
        f.add(Tube(spline([P((sx * 0.22, -2.25, 0.52)), P((sx * 0.85, -2.22, 0.76)), P((sx * 1.5, -1.68, 0.8))], 4), np.linspace(0.48, 0.34, 9).tolist()), k=0.3)
        f.add(E((sx * 1.95, 0.3, -0.35), (0.34, 0.62, 0.95), rot_matrix(-12, 0, -sx * 20)), k=0.12)  # ears
        f.sub(Sphere(P((sx * 2.3, 0.12, -0.3)), 0.32 * hs), k=0.08)
        f.add(Tube(spline([P((sx * 0.5, -2.32, -0.72)), P((sx * 0.98, -2.05, -1.2)), P((sx * 1.1, -1.75, -1.95))], 3), [0.22] * 7), k=0.3)  # folds from the nose
    f.add(Cone(P((0, -2.0, 0.35)), P((0.06, -2.62, -0.62)), 0.34 * hs, 0.46 * hs), k=0.15)
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 0.46, -2.28, -0.72)), 0.32 * hs), k=0.1)
    f.sub(E((0, -2.3, -1.62), (0.82, 0.55, 0.36)), k=0.08)  # bared teeth in an open grimace
    f.add(E((0, -1.75, -1.62), (0.78, 0.42, 0.5)), k=0.03)
    if not fdm:
        for i in range(-2, 3):
            f.sub(Cone(P((0.27 * i, -2.2, -1.25)), P((0.27 * i, -2.2, -2.0)), 0.09), k=0.03)
        f.sub(Cone(P((-0.75, -2.2, -1.62)), P((0.75, -2.2, -1.62)), 0.1), k=0.03)
    f.add(Tube([P((-0.85, -1.95, -1.5)), P((-0.4, -2.2, -1.22)), P((0.4, -2.2, -1.22)), P((0.85, -1.95, -1.5))], [0.28] * 4), k=0.08)
    f.add(Tube([P((-0.85, -1.95, -1.75)), P((-0.4, -2.18, -2.06)), P((0.4, -2.18, -2.06)), P((0.85, -1.95, -1.75))], [0.32] * 4), k=0.08)
    for z in (1.15, 1.55):  # furrows in the forehead
        f.sub(Tube([P((x, -math.sqrt(max(0.1, 1 - (x / 1.8) ** 2 - ((z - 0.35) / 2.35) ** 2)) * 2.2 + 0.2, z + 0.1 * abs(x))) for x in np.linspace(-0.9, 0.9, 7)], [0.13] * 7), k=0.08)
    HEAD_TOP = float(P((0, 0.25, 2.7))[2] - H)

    # ---- kilt: hide lappets under a rope belt
    zb = Pp((0, 0, 0.9))
    for k in range(12):
        a = math.radians(-8 - 180 + 360 * (k + 0.5) / 12)
        d = np.array([math.sin(a), -math.cos(a), 0.0])
        p = f.surface_point(zb, d, t_max=8.0)
        if p is None:
            continue
        side = np.cross(d, UP)
        lean = 0.3
        for sx in (-1, 1):  # follow the slope of the thigh under it
            t_ = J[("knee", sx)] - J[("hip", sx)]
            kd = np.array([t_[0], t_[1], 0.0])
            lean = max(lean, 0.3 + 0.72 * float(np.linalg.norm(kd)) / abs(t_[2]) * max(0.0, float(d @ _n(kd))) ** 1.5)
        f.add(_flap(p - d * 0.35, side, d, 7.4 + rng.uniform(-0.7, 0.9), 1.6, 2.35, fp(1.15, 1.45) * math.hypot(1, lean), 0.25, 1.5, seed + k,
                    lean=lean, jag=fp(0.5, 0.25)), k=0.22)
    bc = Pp((0, 0, 1.0))
    ring = []
    for a in np.linspace(0, 2 * math.pi, 72, endpoint=False):
        d = Rp @ np.array([math.sin(a), -math.cos(a), 0.0])
        ts = np.arange(0, 8.0, h * 0.5)
        v = f.sample(bc + ts[:, None] * d)
        i = np.nonzero((v[:-1] < 0) & (v[1:] >= 0))[0]
        ring.append(bc + d * (min(ts[i[0]], 5.6) if len(i) else 5.0))
    ring = np.array(ring)
    ring = sum(np.roll(ring, k_, 0) for k_ in range(-2, 3)) / 5  # even out the run over the hips
    n_ = len(ring)
    for ph in range(3):  # three-strand rope
        pts = []
        for i in range(n_ + 1):
            q = ring[i % n_]
            out = _n(q - bc)
            w_ = 2 * math.pi * (14 * i / n_ + ph / 3)
            pts.append(q + out * (0.2 + 0.46 * math.cos(w_)) + UP * 0.46 * math.sin(w_))
        f.add(Tube(pts, [0.52] * len(pts)), k=0.04)
    fw = _n(Rp @ np.array([0, -1.0, 0]))
    bp = ring[0] + fw * 0.8
    f.add(Displace(Box(bp, (1.7, 0.95, 1.2), 0.5, Rp), crag, 0.25), k=0.06)  # toggle stone
    f.sub(Torus(bp + fw * 0.95, fw, 0.62, 0.17), k=0.05)
    for sg, ln in ((-1, 5.4), (1, 4.4)):  # rope ends, lying on the kilt
        pts = []
        for t in np.linspace(0, 1, 7):
            q = bp + np.array([sg * (0.7 + 0.5 * t), 3.0, -0.6 - ln * t])
            hit = f.surface_point(q, (0, -1.0, 0), t_max=8.0)
            pts.append((q if hit is None else hit) + np.array([0, -0.1, 0]))
        f.add(Tube(pts, [0.5] * 6 + [0.55]), k=0.06)
        f.add(Sphere(pts[-1], 0.85), k=0.08)

    # ---- pebble necklace, lying on the chest
    for j in range(13):
        u = -1 + 2 * j / 12
        d = Rc @ _n(np.array([1.25 * u, -1.0 + 0.55 * u * u, 0.28 + 0.75 * u * u - 0.55]))
        p = f.surface_point(Pc((0.9 * u, -0.2, 2.3)), d, t_max=7.0)
        if p is None:
            continue
        big = 1.0 - 0.45 * abs(u)
        M = np.stack([_n(np.cross(UP, d)), d, np.cross(d, _n(np.cross(UP, d)))], 1)
        f.add(Ellipsoid(p + d * 0.12, (0.62 + 0.1 * big, 0.6, 0.62 + 0.75 * big * (j % 2 == 0)), M), k=0.05)

    # ---- standing stone at his right rear, carved
    sc = np.array([-14.2, 13.2, Z(0)])
    Ms = rot_matrix(-4, -5, 22)
    ns = [(1, 0, 0.09), (-1, 0, 0.12), (0, 1, 0.08), (0, -1, 0.05), (0.75, 0, 1.0), (-0.45, 0.1, 1.0), (0.1, -0.7, 0.9), (0.9, 0.9, 0.2), (-0.9, 0.9, 0.15)]
    ds = [4.0, 3.7, 2.3, 2.2, 15.6, 17.0, 14.8, 4.5, 4.4]
    f.add(Displace(_hull(sc, [Ms @ np.asarray(n, float) for n in ns], ds, 19.0), crag, 0.25), k=0.1)
    fd = Ms @ np.array([0, -1.0, 0])

    def carve(uv, r_):
        pts = []
        for u_, v_ in uv:
            q = f.surface_point(sc + Ms @ np.array([u_, 0.6, v_]), fd, t_max=4.0)
            if q is not None:
                pts.append(q)
        if len(pts) > 1:
            f.sub(Tube(pts, [r_] * len(pts)), k=0.06)

    for (cu, cv, rm, sg) in ((-0.2, 11.6, 2.1, 1), (0.1, 6.9, 1.8, -1)):
        carve([(cu + sg * rm * t * math.cos(2 * math.pi * 2.1 * t), cv + rm * t * math.sin(2 * math.pi * 2.1 * t)) for t in np.linspace(0.08, 1, 40)], 0.26)
    for v0 in (2.6, 3.7):
        carve([(-2.4 + 0.4 * i, v0 + 0.7 * abs((i % 4) - 2) / 2) for i in range(13)], 0.24)

    # ---- stalagmites, cairn, shards of the first throw
    for (x, y, r_, zt) in ((16.8, 9.2, 2.5, 13.0), (19.6, 5.4, 1.9, 7.6), (13.4, 12.6, 2.0, 8.4), (17.0, 13.0, 1.6, 5.2), (-20.6, 3.6, 1.7, 5.4), (4.0, 19.8, 1.8, 5.0)):
        n_ = 14
        t = np.linspace(0, 1, n_)
        rr_ = r_ * (1 - t) ** 0.8 * (1 + 0.1 * np.sin(t * 17 + x)) + fp(0.45, 0.6)
        lean = rng.uniform(-0.5, 0.5, 2)
        pts = [np.array([x + lean[0] * q, y + lean[1] * q, G - 0.4 + zt * q]) for q in t]
        f.add(Displace(Tube(pts, rr_.tolist(), exact=True), crag, 0.25), k=0.35)
        f.add(Ellipsoid((x, y, G - 0.2), (r_ * 1.7, r_ * 1.6, 0.9)), k=0.8)
    zc = G - 0.2
    for i, (rx, rz) in enumerate(((3.1, 1.35), (2.4, 1.1), (1.8, 0.95), (1.15, 0.8))):
        off = rng.uniform(-0.3, 0.3, 2)
        f.add(Displace(Ellipsoid((-15.6 + off[0], -8.6 + off[1], zc + rz * 0.85), (rx, rx * 0.85, rz), rot_matrix(rng.uniform(-6, 6), rng.uniform(-6, 6), 50 * i)), crag, 0.25), k=0.12)
        zc += rz * 1.62
    for (x, y, r_) in ((15.4, -11.4, 2.9), (18.6, -7.2, 1.7), (4.6, -19.6, 1.5), (-7.5, 17.6, 1.9), (18.8, -1.4, 1.5), (-19.8, -3.4, 1.5), (-8.6, -12.6, 2.0)):
        f.add(Displace(_rock((x, y, G + r_ * 0.35), (r_ * 1.15, r_, r_ * 0.85), rng, 12), crag, 0.25), k=0.12)

    # ---- for scale: a dented helmet and a round shield, half under the shards
    hc = np.array([-0.8, -18.0, G + 1.3])
    Mh = rot_matrix(24, 14, 30)
    f.add(Ellipsoid(hc, (1.95, 2.2, 2.15), Mh), k=0.08)
    f.add(Tube([hc + Mh @ np.array([2.15 * math.sin(a), -2.4 * math.cos(a), -0.35]) for a in np.linspace(0, 2 * math.pi, 25)], [0.42] * 25), k=0.05)
    f.add(Tube([hc + Mh @ np.array([0, -2.25 * math.cos(a), 2.2 * math.sin(a)]) for a in np.linspace(-0.1, math.pi + 0.1, 15)], [0.42] * 15), k=0.06)
    f.sub(Sphere(hc + Mh @ np.array([-1.7, -1.2, 1.6]), 0.9), k=0.25)
    sc2 = np.array([-9.0, -15.2, G + 2.0])
    M2 = rot_matrix(32, -16, 0)
    f.add(Displace(Func(lambda X, Y, Zz: _disc(X, Y, Zz, sc2, M2, 4.0, fp(0.5, 0.62)), sc2 - 5.0, sc2 + 5.0), lambda X, Y, Zz: 0 * X, 0.0))
    sn = M2 @ UP
    f.add(Tube([sc2 + M2 @ np.array([4.0 * math.sin(a), 4.0 * math.cos(a), -0.3]) for a in np.linspace(0, 2 * math.pi, 33)], [0.58] * 33), k=0.05)
    f.add(Ellipsoid(sc2 + sn * 0.35, (1.2, 1.2, 0.95), M2), k=0.06)

    # ---- cave floor: low ledges, thickest under the feet and the stones
    n2 = Noise2(6.0, seed + 5)

    def floor(X, Y, Zz):
        v = n2(X, Y) + 0.7 * np.exp(-((X + 14) ** 2 + (Y - 12) ** 2) / 50) + 0.6 * np.exp(-((X - 16) ** 2 + (Y - 9) ** 2) / 50)
        st = 0.55 * np.clip((v - 0.1) / 0.09, 0, 1) + 0.55 * np.clip((v - 0.6) / 0.09, 0, 1)
        r_ = np.sqrt(X * X + Y * Y)
        return (Zz - (G - 0.35 + st - 2.0 * np.clip((r_ - R_top + 2.6) / 2.2, 0, 1) ** 2)) * 0.6

    f.add(Displace(Func(floor, (-R, -R, H - 0.6), (R, R, H + 2.0)), lambda X, Y, Zz: 0.7 * crag(X, Y, Zz), 0.2), k=0.25)

    # ---- clip to the base
    X, Y, Zg = f.grid()
    low = np.clip((Zg - Z(6.0)) / 6.0, 0, 1)
    rr = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, (H - 0.6) - Zg).astype(np.float32)
    f.d = np.maximum(f.d, rr - (R_top - 0.3) - 0.6 * low).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        keep_ = [p_ for p_ in parts if p_.volume() > 0.5 and p_.bounding_box()[2] < H]
        print("dropped", [(round(p_.volume(), 2), [round(v, 1) for v in p_.bounding_box()]) for p_ in parts if p_ not in keep_])
        m = keep_[0]
        for p_ in keep_[1:]:
            m = m + p_
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m


def _disc(X, Y, Zz, c, M, r, t):
    """Slightly domed round shield board with plank joints."""
    dx, dy, dz = X - c[0], Y - c[1], Zz - c[2]
    a, b, w = (dx * M[0, i] + dy * M[1, i] + dz * M[2, i] for i in range(3))
    rad = np.sqrt(a * a + b * b)
    plank = np.abs(a / 1.5 - np.round(a / 1.5))
    return np.maximum(np.abs(w + 0.02 * rad * rad) - t + 0.24 * np.clip(1.6 - plank / 0.12, 0, 1), rad - r)


def measure_height(m):
    """Top of the head above the base top (the boulder rises higher)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/stone_giant.py",
#  "items": [
#   {"id": "detail:stone_giant", "name": "Stone Giant", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 45.0, "preview": "dnd-minis/previews/detail/stone_giant.jpg", "hp": 126, "armor_class": 17, "challenge": 7.0, "stat_block": "Stone Giant (SRD 5.1)", "engraved": "HP 126",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "damage": ["bludgeoning"],
#     "environment": ["caves", "mountain", "underdark"],
#     "features": ["bald head", "broken shield", "cairn", "carved standing stone", "fissured skin", "helmet", "stalagmites"],
#     "gear": ["hide kilt", "pebble necklace", "rope belt"],
#     "pose": ["wide stance, boulder raised over his head in both hands"],
#     "race": ["stone giant"],
#     "role": ["boulder thrower"],
#     "weapons": ["boulder"]}}
#  ]}
# ///
