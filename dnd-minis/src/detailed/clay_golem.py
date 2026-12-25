"""Clay Golem, Large, 50 mm base: a hulking, hand-shaped figure of river clay lumbering forward, both
fists raised together over its head to bring them crashing down, its crude face pressed with deep
thumb-gouged eyes and a slot of a mouth, a sigil tablet pressed into its brow and chest, on a floor of
cracked, drying mud strewn with clay shards.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`) blown up into heavy,
rounded masses: a barrel chest, a short neck sunk between hunched shoulders, thick club arms, and heavy,
slumped legs whose clay bellies out at the thighs and calves, folds at the knees (soft rolls in front,
creases behind) and sags over the ankles in two creased rolls onto broad, toeless feet. Fists: two
clasped fists, each with four curled, jointed fingers of slightly different lengths, creases between
them, a knuckle row and a thumb laid across the top. Surface: lumpy hand-worked clay, deep thumb gouges
with the clay they pushed up, loop-tool drag strokes that follow the surface with the raked grooves of
the tool's tines beside them, zig-zag drying cracks, and slumped, dripping lumps. Face: a heavy brow
ledge, deep thumb-pressed eye sockets, cheek lumps, a pinched nose with nostrils, a deep mouth slot over
a lower-lip ridge. Sigils: a raised, rimmed oval tablet on the brow and a round plate on the chest, each
with a recessed field pressed with incised marks.

Base (rocky): a slab of drying mud broken into polygonal cracks (Voronoi cell edges), a puddle inside a
heaped rim, two of the golem's footprints with the mud squeezed up around them, and lumpy, tilted clay
chunks fallen from it, their corners snapped off and a thumb print on each.

FDM: no tine grooves, finger or ankle creases, or pushed-up lumps; wider, softer strokes, cracks and
incisions.

Engraved HP 133 (SRD 5.1 Clay Golem).

Conventions: millimetres, Z up, the golem faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, Sphere
from detailed.bone_devil import _frame_z
from detailed.canine import _n
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops

META = {"name": "Clay Golem", "diam": 50.0, "size": "L", "height": 50.0, "color": (168, 112, 80)}
TAGS = {"category": "monster", "race": "clay golem", "creature_type": "construct", "role": "brute",
        "weapons": ["fists"], "gear": [], "armor": "none",
        "features": ["clay body", "thumb gouges", "cracks", "sigil tablets", "crude face"], "pose": "double-fist overhead slam"}
HEAD_TOP = None


def _stroke(f, o, tp, d, sd, rng, steps=5, step=0.85, r=0.34, tines=True):
    """A sculptor's loop-tool drag: a shallow channel that follows the surface, with a raked ridge
    pair left by the tool's tines beside it."""
    pts = [tp]
    p = tp
    for _ in range(steps):
        q = p + sd * step + _n(np.cross(d, sd)) * rng.uniform(-0.12, 0.12)
        sp = f.surface_point(o, q - o, t_max=14.0)
        if sp is None:
            break
        pts.append(sp)
        p = sp
    for a, b in zip(pts[:-1], pts[1:]):
        f.sub(Cone(a + d * 0.12, b + d * 0.12, r, r * 0.9), k=config.fdm_pick(0.1, 0.3))
        if tines:
            off = _n(np.cross(d, b - a)) * (r + 0.62)
            for sg in (-1, 1):
                f.sub(Cone(a + off * sg + d * 0.06, b + off * sg + d * 0.06, 0.16, 0.16), k=0.08)


def _crack_field(seeds, w, z_lo):
    """Distance to the edges of the Voronoi cells of 2-D seeds, minus w, cut only above z_lo: a
    network of polygonal mud cracks."""
    S = np.asarray(seeds, float)

    def fn(X, Y, Zz):
        shp = np.broadcast_shapes(X.shape, Y.shape, Zz.shape)
        d = np.sqrt((X[..., None] - S[:, 0]) ** 2 + (Y[..., None] - S[:, 1]) ** 2)
        d.sort(axis=-1)
        e = 0.5 * (d[..., 1] - d[..., 0]) - w
        return np.broadcast_to(np.maximum(e, z_lo - Zz), shp)
    return fn


def build(seed=1133):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    pose = {"scale": 1.75, "pelvis": (0.0, 1.5, Z(16.4)), "pelvis_rot": (6, 0, 0), "chest_rot": (-8, 0, 0),
            "head_rot": (6, 0, 0), "span_mul": 1.2, "head_scale": 0.95, "leg_mul": 0.8, "arm_mul": 1.0, "torso_mul": 0.95,
            "ankle": {-1: (-6.0, -3.5, Z(2.8)), 1: (6.0, 5.0, Z(2.8))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "knee_pole": {-1: (-0.4, -1.0, 0.0), 1: (0.4, -1.0, 0.0)},
            "hand": {-1: (-1.6, -3.0, Z(47.5)), 1: (1.6, -3.0, Z(47.5))},
            "elbow_pole": {-1: (-1.0, -0.2, 0.0), 1: (1.0, -0.2, 0.0)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc = J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=0.8, chest_mul=1.35)
    ops += [("add", Ellipsoid(Pc((0, 0.4, 1.4)), np.array([4.6, 2.8, 2.6]) * s, Rc), 1.0),  # hunched mass
            ("add", Ellipsoid(Pc((0, -0.6, -1.6)), np.array([3.6, 2.6, 2.8]) * s, Rc), 1.0)]  # barrel belly
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.45, bare_forearm=False)
        ops += leg_ops(J, sx, trouser=1.62)
        ops.append(("add", Sphere(J[("sh", sx)] + np.array([0, 0, 0.6]), 2.9), 0.9))
        hp, kn, an, tf = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)], J[("toe", sx)]
        # heavy, slumped clay legs: a sagging calf mass that bellies out and down toward the ankle
        sh_d = _n(an - kn)
        ops += [("add", Ellipsoid(kn + (an - kn) * 0.55 + np.array([sx * 0.3, 0.5, -0.4]), (2.9, 2.9, 3.6), _frame_z(sh_d)), 0.9),
                ("add", Ellipsoid(hp + (kn - hp) * 0.55 + np.array([sx * 0.4, 0.3, -0.5]), (3.6, 3.5, 4.2), _frame_z(_n(kn - hp))), 0.9)]
        # the clay slumps over the ankles in two sagging rolls, then onto broad stumpy feet
        for zz, rr in ((0.4, 3.0), (1.9, 2.85)):
            ops.append(("add", Ellipsoid(an + np.array([0, 0.25, zz]), (rr, rr * 0.95, 1.35)), 0.75))
        fc = np.array([an[0], an[1], Z(1.4)]) + tf * 1.6
        ops += [("add", Cone(an + np.array([0, 0, 1.0]), fc, 2.6, 2.5), 0.8),
                ("add", Ellipsoid(fc + tf * 0.9, (2.7, 2.7, 1.55), _frame_z((0, 0, 1))), 0.6)]  # stumpy toeless feet
    ops.append(("add", Ellipsoid(J["pelvis"] + np.array([0, 0.3, -2.6]), (2.8, 2.6, 2.6)), 0.9))  # clay slumped into the crotch
    # two fists clasped overhead (each fist built below, after the clay noise)
    hc = (J[("hand", -1)] + J[("hand", 1)]) / 2
    fist_c = {sx: hc + np.array([sx * 1.75, 0.0, 0.0]) for sx in (-1, 1)}
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(fist_c[sx] + np.array([sx * 0.25, 0.3, 0]), (2.15, 2.2, 2.3)), 0.6))
        ops.append(("add", Cone(J[("wrist", sx)], fist_c[sx] + np.array([sx * 0.4, 0.4, -1.0]), 1.9, 1.8), 0.6))
    # the head: a lump sunk between the shoulders
    hd = J["head"]
    Rh = J["Rh"]
    P = lambda q: hd + Rh @ (np.asarray(q, float) * s)  # noqa: E731
    ops += [("add", Ellipsoid(P((0, -0.3, -0.2)), np.array([2.3, 2.2, 2.4]) * s, Rh), 0.9),
            ("add", Cone(J["neck"] - np.array([0, 0, 1.5]), P((0, 0, -1.0)), 2.6 * s * 0.8, 2.0 * s * 0.8), 1.0)]
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(56.0)), h)
    f.apply_ops(ops)
    # ---- lumpy hand-worked clay
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.8
    n1, n2 = Noise3(2.4, seed), Noise3(0.8, seed + 1)
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.3 * n1(Xb, Yb, Zb) + 0.06 * n2(Xb, Yb, Zb)).astype(np.float32)
    # ---- fists: curled finger rolls on the front, knuckle row, thumbs across the top
    fr = config.fdm_pick(0.52, 0.6)
    for sx in (-1, 1):
        c = fist_c[sx]
        zs = (1.0, 0.34, -0.32, -0.95)
        lens = (0.2, -0.25, -0.1, 0.35)  # fingers of a slightly different length
        for j, dz in enumerate(zs):
            a = c + np.array([sx * 1.95, -1.3, dz * 1.1])
            m = c + np.array([sx * 0.6, -1.95, dz * 1.05 - 0.05])
            b = c + np.array([-sx * (0.2 + lens[j]), -1.55, dz * 1.0 - 0.2])
            f.add(Cone(a, m, fr, fr), k=0.14)  # a curled finger, bent at the middle joint
            f.add(Cone(m, b, fr, fr * 0.85), k=0.14)
            f.add(Sphere(c + np.array([sx * 2.15, -0.75, dz * 1.1]), 0.68), k=0.18)  # its knuckle
        for dz in ((0.67, 0.01, -0.64) if not config.FDM else ()):  # creases between the fingers
            f.sub(Cone(c + np.array([sx * 2.4, -1.4, dz * 1.08]), c + np.array([sx * 0.6, -2.35, dz * 1.03 - 0.05]), 0.12, 0.12), k=0.04)
            f.sub(Cone(c + np.array([sx * 0.6, -2.35, dz * 1.03 - 0.05]), c + np.array([-sx * 0.1, -1.9, dz - 0.2]), 0.12, 0.1), k=0.04)
        f.add(Cone(c + np.array([sx * 1.7, -0.6, 1.75]), c + np.array([-sx * 0.9, -1.2, 1.45]), 0.6, 0.5), k=0.18)  # thumb across the top
        f.add(Sphere(c + np.array([sx * 1.7, -0.4, 1.7]), 0.62), k=0.15)  # thumb joint
    # ---- face: a heavy brow ledge, deep thumb-pressed sockets, pinched nose, gouged mouth slot
    f.add(Ellipsoid(P((0, -1.95, 0.62)), np.array([1.95, 0.75, 0.55]) * s, Rh), k=0.35)
    for sx in (-1, 1):
        f.sub(Ellipsoid(P((sx * 0.78, -2.3, 0.0)), np.array([0.62, 0.85, 0.55]) * s, Rh), k=0.2)
        f.add(Sphere(P((sx * 0.78, -1.62, -0.02)), 0.42), k=0.1)  # dull eye nubs deep in the sockets
        f.add(Ellipsoid(P((sx * 1.25, -1.8, -0.55)), np.array([0.55, 0.45, 0.45]) * s, Rh), k=0.3)  # cheek lumps
    f.add(Ellipsoid(P((0, -2.25, -0.4)), np.array([0.36, 0.45, 0.6]) * s, Rh), k=0.25)  # pinched nose
    f.sub(Sphere(P((-0.14, -2.6, -0.62)), 0.2), k=0.05)
    f.sub(Sphere(P((0.14, -2.6, -0.62)), 0.2), k=0.05)
    f.add(Ellipsoid(P((0, -2.05, -1.55)), np.array([1.15, 0.5, 0.28]) * s, Rh), k=0.2)  # lower lip ridge
    f.sub(Box(P((0, -2.35, -1.2)), np.array([1.0, 0.7, 0.2]) * s, 0.14, Rh), k=0.1)  # deep mouth slot
    # ---- sigil tablets: brow and chest, rimmed, incised marks
    brow_dir = Rh @ np.array([0, -1.0, 0.35])
    brow = f.surface_point(P((0, 0, 0.95)), brow_dir, t_max=8.0)
    chest_dir = Rc @ np.array([0, -1.0, 0.1])
    chest = f.surface_point(Pc((0, 0, 0.6)), chest_dir, t_max=12.0)
    for c, nrm, rr, ln, th in ((brow, _n(brow_dir), (1.7, 1.05), 0.9, 0.7), (chest, _n(chest_dir), (2.7, 2.7), 1.7, 0.6)):
        if c is None:
            continue
        Fz = _frame_z(nrm)
        f.add(Ellipsoid(c + nrm * 0.15, (rr[0], rr[1], th), Fz), k=0.25)
        top = c + nrm * (th + 0.1)
        f.sub(Ellipsoid(top + nrm * 0.25, (rr[0] * 0.7, rr[1] * 0.7, 0.32), Fz), k=0.15)  # recessed field inside a rim
        top = top - nrm * 0.05
        u, v = Fz[:, 0], Fz[:, 1]
        for j in range(5):
            a = rng.uniform(0, math.pi)
            q = top + u * rng.uniform(-0.45, 0.45) * rr[0] + v * rng.uniform(-0.45, 0.45) * rr[1]
            d = (math.cos(a) * u + math.sin(a) * v) * ln * 0.5
            f.sub(Cone(q - d, q + d, config.fdm_pick(0.24, 0.32), config.fdm_pick(0.24, 0.32)), k=config.fdm_pick(0.04, 0.15))
        for j in range(3):
            q = top + u * rng.uniform(-0.4, 0.4) * rr[0] + v * rng.uniform(-0.4, 0.4) * rr[1]
            f.sub(Sphere(q, 0.3), k=0.04)
    # ---- knee and ankle folds: clay creases where the legs bend
    for sx in (-1, 1):
        hp, kn, an = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
        th_d, sh_d = _n(kn - hp), _n(an - kn)
        bend = _n(th_d - sh_d)  # the side the knee pokes out on
        side = _n(np.cross(th_d, sh_d)) if np.linalg.norm(np.cross(th_d, sh_d)) > 1e-3 else np.array([1.0, 0, 0])
        for j, t in enumerate((-1.3, 0.0, 1.3)):  # creases behind the knee and folds across the front
            o = kn + (sh_d if t > 0 else -th_d) * abs(t) * 0.8
            back = f.surface_point(o, -bend, t_max=10.0)
            if back is not None:
                f.sub(Cone(back - side * 1.6 - bend * 0.15, back + side * 1.6 - bend * 0.15, 0.32, 0.32), k=0.12)
            front = f.surface_point(o, bend + np.array([0, 0, -0.2]), t_max=10.0)
            if front is not None and j != 1:
                f.add(Ellipsoid(front - bend * 0.35, (1.9, 0.8, 0.75), np.stack([side, _n(np.cross(bend, side)), bend], 1)), k=0.5)  # a soft fold of clay
                f.sub(Cone(front - side * 1.4 + sh_d * 0.75, front + side * 1.4 + sh_d * 0.75, 0.24, 0.24), k=0.1)
        for zz in ((Z(3.95), Z(5.5)) if not config.FDM else ()):  # creases between the sagging ankle rolls
            o = np.array([an[0], an[1] + 0.2, zz])
            for a in np.linspace(0, 2 * math.pi, 9)[:-1]:
                dd = np.array([math.cos(a), math.sin(a), 0.0])
                tp = f.surface_point(o, dd, t_max=6.0)
                if tp is not None:
                    tan = np.array([-dd[1], dd[0], 0.0])
                    f.sub(Cone(tp - tan * 0.9 - dd * 0.05, tp + tan * 0.9 - dd * 0.05, 0.22, 0.22), k=0.06)
    # ---- thumb gouges, loop-tool strokes and drying cracks over the body
    pts = [J["chest"], J["pelvis"], J[("knee", -1)], J[("knee", 1)], J[("elbow", -1)], J[("elbow", 1)],
           J[("sh", -1)], J[("sh", 1)], Pc((0, 0, -1.5)), J["head"]]
    for _ in range(64):
        o = pts[rng.integers(len(pts))]
        d = _n(rng.normal(size=3))
        tp = f.surface_point(o, d, t_max=12.0)
        if tp is None:
            continue
        sd = _n(np.cross(d, rng.normal(size=3)))
        u = rng.uniform()
        if u < 0.42:
            Fg = np.stack([np.cross(sd, d), sd, d], 1)
            f.sub(Ellipsoid(tp + d * 0.3, (1.0, 1.75, 0.8), Fg), k=config.fdm_pick(0.18, 0.4))  # thumb gouge
            lp = f.surface_point(o, tp + sd * 1.7 - o, t_max=14.0)
            if lp is not None and not config.FDM:
                f.add(Ellipsoid(lp - d * 0.1, (0.9, 0.5, 0.4), Fg), k=0.25)  # the clay it pushed up
        elif u < 0.74:
            _stroke(f, o, tp, d, sd, rng, steps=int(rng.integers(4, 7)), r=config.fdm_pick(0.34, 0.5), tines=not config.FDM)
        else:
            p0 = tp - sd * 1.8
            for j in range(5):  # a zig-zag drying crack
                p1 = p0 + sd * 0.85 + _n(np.cross(d, sd)) * rng.uniform(-0.45, 0.45)
                f.sub(Cone(p0 + d * 0.15, p1 + d * 0.15, config.fdm_pick(0.27, 0.4), config.fdm_pick(0.2, 0.36)), k=config.fdm_pick(0.03, 0.2))
                p0 = p1
    # slumped, dripping lumps under the arms and down the flanks
    for o, d in ((J[("elbow", -1)], (0, 0, -1)), (J[("elbow", 1)], (0, 0, -1)), (Pc((2.6, -0.8, 0.0)), (0.7, -0.6, -0.3)), (Pc((-2.6, -0.4, -0.6)), (-0.7, -0.5, -0.3))):
        tp = f.surface_point(o, _n(d), t_max=8.0)
        if tp is not None:
            f.add(Ellipsoid(tp + np.array([0, 0, -0.5]), (0.85, 0.85, 1.35)), k=0.4)
            f.add(Sphere(tp + np.array([0, 0, -1.75]), 0.6), k=0.3)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hd, (0, 0, 1), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    # ---- drying mud: a cracked slab of mud, a puddle with a raised rim, footprints, clay chunks
    R_mud = R_top - 1.6
    slab = 0.55
    ground = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(3.2)), config.vox(0.12))
    Xg, Yg, Zg = ground.grid()
    rr_ = np.sqrt(Xg ** 2 + Yg ** 2)
    ground.d = np.broadcast_to(np.maximum(Zg - Z(slab) + 0.25 * np.clip((rr_ - (R_mud - 3.0)) / 3.0, 0, 1) * slab, rr_ - R_mud), ground.d.shape).astype(np.float32)
    pc = np.array([10.5, -12.5, 0.0])
    ground.add(Ellipsoid((pc[0], pc[1], Z(slab - 0.1)), (6.0, 4.5, 0.8)), k=0.6)  # puddle rim heaped up
    ground.sub(Ellipsoid((pc[0], pc[1], Z(slab + 0.95)), (4.4, 3.0, 1.05)), k=0.25)  # the puddle, flat water
    # footprints of the stumpy feet behind it, the mud squeezed up around them
    for (fx, fy, yaw) in ((-6.2, 13.0, 8.0), (6.4, 19.0, -6.0)):
        a = math.radians(yaw)
        Rz = np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1.0]])
        ground.add(Ellipsoid((fx, fy, Z(slab - 0.1)), (3.7, 4.3, 0.6), Rz), k=0.5)
        ground.sub(Ellipsoid((fx, fy, Z(slab + 0.75)), (2.5, 3.0, 0.95), Rz), k=0.2)
        ground.sub(Ellipsoid((fx, fy - 2.4, Z(slab + 0.6)), (1.8, 0.9, 0.7), Rz), k=0.15)  # deeper toe-end push
    # polygonal mud cracks across the slab (not through the puddle water or the prints' floors)
    seeds = []
    while len(seeds) < 34:
        q = rng.uniform(-R_mud, R_mud, 2)
        if np.hypot(*q) < R_mud + 2 and (not seeds or min(np.hypot(*(q - np.asarray(seeds)).T)) > 4.2):
            seeds.append(q)
    cw = config.fdm_pick(0.22, 0.4)
    ground.sub(Func(_crack_field(seeds, cw, Z(slab * 0.25)), (-R_top, -R_top, Z(0.1)), (R_top, R_top, Z(2.0))), k=0.05)
    # broken clay chunks fallen from the golem: angular, tilted, a curled flake or two
    for _ in range(8):
        for _try in range(20):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(11.0, R_mud - 3.0)
            c = np.array([r * math.cos(a), r * math.sin(a)])
            if np.hypot(*(c - pc[:2])) > 7.0 and np.hypot(c[0] + 6.2, c[1] - 13.0) > 5.0 and np.hypot(c[0] - 6.4, c[1] - 19.0) > 5.0:
                break
        yaw = rng.uniform(0, math.pi)
        tilt = math.radians(rng.uniform(10, 28))
        Rz = np.array([[math.cos(yaw), -math.sin(yaw), 0], [math.sin(yaw), math.cos(yaw), 0], [0, 0, 1.0]])
        Rx = np.array([[1, 0, 0], [0, math.cos(tilt), -math.sin(tilt)], [0, math.sin(tilt), math.cos(tilt)]])
        Rr = Rz @ Rx
        sz = np.array([rng.uniform(1.3, 2.3), rng.uniform(1.0, 1.7), rng.uniform(0.45, 0.7)])
        sz[2] = config.fdm_min(sz[2] * 2, 1.1) / 2
        cc = np.array([c[0], c[1], Z(slab + 0.25 + sz[1] * math.sin(tilt) * 0.6)])
        ground.add(Box(cc, sz, 0.4, Rr), k=0.15)
        ground.add(Ellipsoid(cc + Rr @ np.array([sz[0] * 0.3, -sz[1] * 0.2, sz[2] * 0.4]), sz * np.array([0.6, 0.6, 0.9]), Rr), k=0.2)  # lumpy, not a tile
        for j in range(2):  # snapped-off corners: fractured facets
            sg = rng.choice((-1, 1), 2)
            ground.sub(Box(cc + Rr @ np.array([sg[0] * sz[0], sg[1] * sz[1], 0]), np.array([0.9, 0.7, 1.2]), 0.05,
                           Rr @ np.array([[math.cos(0.7), -math.sin(0.7), 0], [math.sin(0.7), math.cos(0.7), 0], [0, 0, 1.0]])), k=0.03)
        f_n = Rr @ np.array([0, 0, 1.0])
        ground.sub(Ellipsoid(cc + f_n * (sz[2] + 0.15), (sz[0] * 0.5, sz[1] * 0.45, 0.25), Rr), k=0.1)  # a thumb print on the chunk
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + ground.to_manifold() + m_fig
    parts = out.decompose()
    return max(parts, key=lambda m: m.volume()) if len(parts) > 1 else out  # drop sealed pin-hole voids


def measure_height(m):
    """Crown of the head above the base top (raised fists excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/clay_golem.py",
#  "items": [
#   {"id": "detail:clay_golem", "name": "Clay Golem", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/clay_golem.jpg", "hp": 133, "armor_class": 14, "challenge": 9.0, "stat_block": "Clay Golem (SRD 5.1)", "engraved": "HP 133",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["bludgeoning"],
#     "environment": ["any"],
#     "features": ["clay body", "cracks", "crude face", "sigil tablets", "thumb gouges"],
#     "immunity": ["acid", "bludgeoning", "piercing", "poison", "psychic", "slashing"],
#     "pose": ["double-fist overhead slam"],
#     "race": ["clay golem"],
#     "role": ["brute"],
#     "weapons": ["fists"]}}
#  ]}
# ///
