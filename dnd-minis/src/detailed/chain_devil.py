"""Chain Devil (Kyton), Medium, 25 mm base: a gaunt devil swathed head to foot in barbed chains,
striding forward through a dungeon with two long hooked chains lashing out from its fists, more chains
writhing round it as if alive.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), lean and bare,
gaunt between the wraps: ribs round the flanks, a sternum, collarbones, vertebrae down the back, sinews
along the limbs. Chains: interlocked oval links (`Link`, a stadium-shaped ring of round wire, each turned
at right angles to the last) laid along paths: spiralling round the arms, legs and torso, crossing the
chest and the back, a band over the crown, one round the back of the skull and a strap over the top,
leaving the face open. Two long lashes swing from the fists and strike the floor, each ending in a
crisp barbed hook (an eye, a shank with a spur, a tapering curve to a point, a back-set barb); a chain
coils on the floor from the left ankle. Small curved barbs are set into the bindings. Face: deep sockets
with bright eyes under a heavy, gaunt brow, hollow cheeks, and a wide grimace with the lips drawn back
off upper and lower teeth and taut tendons at its corners.

Base (flagstone): a dungeon floor with a big iron ring on a staple leaded into a floor stone, a length
of loose chain and an open manacle.

Engraved HP 85 (SRD 5.1 Chain Devil).

Conventions: millimetres, Z up, the devil faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Prim, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.human import arm_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops

META = {"name": "Chain Devil", "diam": 25.0, "size": "M", "height": 25.0, "color": (110, 96, 96)}
TAGS = {"category": "monster", "race": "chain devil", "creature_type": "fiend", "role": "tormentor",
        "weapons": ["chains", "hooks"], "gear": ["chains", "hooks", "iron ring", "manacle"], "armor": "none",
        "features": ["chain-wrapped", "barbed hooks", "lashing chains", "grimace"], "pose": "striding, chains lashing"}
HEAD_TOP = None


def _cubic(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


class Link(Prim):
    """Oval chain link: a stadium-shaped ring (straight sides 2*hl long, round ends of centreline radius r)
    of round wire, its long axis along `ax`, lying in the plane with normal `nrm`."""

    def __init__(self, c, ax, nrm, r, hl, wire):
        self.c = np.asarray(c, float)
        self.x = _n(ax)
        self.z = _n(np.asarray(nrm, float) - self.x * (np.asarray(nrm, float) @ self.x))
        self.y = np.cross(self.z, self.x)
        self.r, self.hl, self.w = float(r), float(hl), float(wire)

    def bbox(self):
        e = self.hl + self.r + self.w + 0.1
        return self.c - e, self.c + e

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        lx = dx * self.x[0] + dy * self.x[1] + dz * self.x[2]
        ly = dx * self.y[0] + dy * self.y[1] + dz * self.y[2]
        lz = dx * self.z[0] + dy * self.z[1] + dz * self.z[2]
        qx = np.maximum(np.abs(lx) - self.hl, 0.0)
        din = np.sqrt(qx * qx + ly * ly) - self.r
        return np.sqrt(din * din + lz * lz) - self.w


def chain(f, pts, size=1.0, k=0.03):
    """Lay interlocked oval links along a polyline, each turned at right angles to the last."""
    wire = config.r_feature(0.2)
    r = (wire + config.fdm_pick(0.22, 0.26)) * size
    hl = config.fdm_pick(0.42, 0.5) * size
    pitch = 2.0 * (hl + r - wire) * 0.92
    P = np.asarray(pts, float)
    seg = np.linalg.norm(np.diff(P, axis=0), axis=1)
    L = np.r_[0, np.cumsum(seg)]
    n = max(2, int(L[-1] / pitch))
    prev = None
    for i in range(n + 1):
        u = L[-1] * i / n
        j = min(np.searchsorted(L, u, side="right") - 1, len(P) - 2)
        t = (u - L[j]) / max(seg[j], 1e-9)
        c = P[j] + (P[j + 1] - P[j]) * t
        tg = _n(P[j + 1] - P[j])
        side = _n(np.cross(tg, (0, 0, 1))) if abs(tg[2]) < 0.95 else np.array([1.0, 0, 0])
        if i % 2:
            side = np.cross(tg, side)
        f.add(Link(c, tg, side, r, hl, wire), k=k)
        prev = c
    return prev


def _spiral(a, b, rad, turns, n=40, phase=0.0):
    a, b = np.asarray(a, float), np.asarray(b, float)
    ax = _n(b - a)
    u = _n(np.cross(ax, (0.3, 0.2, 1.0)))
    v = np.cross(ax, u)
    return [a + (b - a) * t + (u * math.cos(phase + 2 * math.pi * turns * t) + v * math.sin(phase + 2 * math.pi * turns * t)) * rad
            for t in np.linspace(0, 1, n)]


def build(seed=8585):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.105, 0.115))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.98, "pelvis": (0.0, 1.0, Z(13.4)), "pelvis_rot": (6, 0, -8), "chest_rot": (10, 0, -10),
            "head_rot": (-8, 0, 10), "span_mul": 0.95, "head_scale": 1.0,
            "ankle": {-1: (-2.4, 4.0, Z(1.5)), 1: (2.2, -2.6, Z(1.5))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "hand": {-1: (-6.4, -3.0, Z(19.0)), 1: (5.6, -4.6, Z(15.0))},
            "elbow_pole": {-1: (-0.9, 0.5, -0.6), 1: (0.8, 0.5, -0.6)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=-0.6, chest_mul=0.92)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.82, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.85)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        fc = np.array([an[0], an[1], Z(0.55)]) + tf * 1.1
        ops.append(("add", Ellipsoid(fc, np.array([0.8, 1.8, 0.55]), np.stack([np.cross(tf, (0, 0, 1)), tf, np.array([0, 0, 1.0])], 1)), 0.4))
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.9)
    ops += hb
    det = list(hd)
    fists = {}
    for sx in (-1, 1):
        c = J[("hand", sx)]
        ax = _n(np.array([sx * 0.3, -0.4, 1.0]))
        fb, fd = fist_ops(c, ax, _n(c - J[("elbow", sx)]), s=1.0, rh=0.35)
        ops += fb
        det += fd
        fists[sx] = c
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(31.0)), h)
    f.apply_ops(ops)
    for op, p, k in det:
        f.apply(p, op, k)
    hs, Rh = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    # ---- gaunt grimace through a gap in the chains
    f.sub(E((0, -2.25, -1.45), (0.95, 0.38, 0.36)), k=0.08)  # a wide grimace, lips drawn back
    for j in range(8):
        x = -0.63 + 0.18 * j
        f.add(Cone(P((x, -2.0, -1.18)), P((x, -2.12, -1.5)), rf(0.16), rf(0.14)), k=0.02)  # upper teeth
        f.add(Cone(P((x * 0.95, -2.0, -1.78)), P((x * 0.95, -2.12, -1.47)), rf(0.16), rf(0.14)), k=0.02)  # lower teeth
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.62, -2.2, 0.05)), 0.45 * hs), k=0.12)  # deep sockets
        f.add(Sphere(P((sx * 0.62, -1.95, 0.02)), rf(0.32)), k=0.04)  # the eyes, bright in them
        f.add(Cone(P((sx * 1.05, -2.0, 0.6)), P((sx * 0.15, -2.25, 0.4)), rf(0.24), rf(0.22)), k=0.1)  # a heavy, gaunt brow
        f.sub(E((sx * 0.95, -1.75, -0.8), (0.35, 0.35, 0.45)), k=0.12)  # hollow cheeks
        f.add(Cone(P((sx * 0.98, -1.95, -1.1)), P((sx * 0.75, -2.15, -1.7)), rf(0.2), rf(0.2)), k=0.08)  # the grimace's tendons
    # ---- gaunt anatomy between the wraps: ribs, sternum, collarbones, vertebrae, sinew on the limbs
    Rc = J["Rc"]
    for j in range(6):
        for sx in (-1, 1):
            arc = []
            for a in np.linspace(-45, 55, 8):  # round the flank, dropping toward the front
                ar = math.radians(a)
                q = f.surface_point(J["chest"] + Rc @ np.array([0, 0, (1.3 - 0.55 * j - 0.011 * (a + 45)) * s]), _n(Rc @ np.array([sx * math.cos(ar), -math.sin(ar), -0.18])), t_max=8.0)
                if q is not None:
                    arc.append(q)
            for q0, q1 in zip(arc, arc[1:]):
                f.add(Cone(q0, q1, rf(0.3)), k=0.2)
    st = [f.surface_point(J["chest"] + Rc @ np.array([0, 0, z * s]), _n(Rc @ np.array([0, -1.0, 0])), t_max=8.0) for z in np.linspace(-1.6, 1.8, 6)]
    st = [q for q in st if q is not None]
    for q0, q1 in zip(st, st[1:]):
        f.add(Cone(q0, q1, rf(0.32)), k=0.15)  # the sternum
    for sx in (-1, 1):
        f.add(Cone(J["chest"] + Rc @ np.array([0.2 * sx, -1.6, 2.4]) * s, J[("sh", sx)] + np.array([0, -0.6, 0.2]), rf(0.36)), k=0.25)  # collarbone
    for j in range(9):
        q = f.surface_point(J["pelvis"] + (J["chest"] + Rc @ np.array([0, 0, 2.6]) - J["pelvis"]) * (j / 8), _n(Rc @ np.array([0, 1.0, 0])), t_max=8.0)
        if q is not None:
            f.add(Ellipsoid(q - _n(Rc @ np.array([0, 1.0, 0])) * 0.1, (0.42, 0.28, 0.3), Rc), k=0.25)  # vertebrae down the back
    for sx in (-1, 1):  # sinews along the limbs
        for a_, b_ in ((J[("sh", sx)], J[("elbow", sx)]), (J[("elbow", sx)], J[("wrist", sx)]), (J[("hip", sx)], J[("knee", sx)]), (J[("knee", sx)], J[("ankle", sx)])):
            ax_ = _n(b_ - a_)
            u_ = _n(np.cross(ax_, (0.2, 0.3, 1.0)))
            v_ = np.cross(ax_, u_)
            for kk in range(3):
                ang = 2 * math.pi * kk / 3 + 0.4 * sx
                d = u_ * math.cos(ang) + v_ * math.sin(ang)
                q0 = f.surface_point(a_ + (b_ - a_) * 0.18, d, t_max=4.0)
                q1 = f.surface_point(a_ + (b_ - a_) * 0.82, d, t_max=4.0)
                if q0 is not None and q1 is not None:
                    f.add(Cone(q0 - d * 0.08, q1 - d * 0.08, rf(0.3)), k=0.2)
    # ---- chains wound round the body: arms, legs, torso, head
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        chain(f, _spiral(sh, el, 1.0 * s, 1.8, phase=sx), size=0.9)
        chain(f, _spiral(el, wr, 0.8 * s, 2.0, phase=sx + 1), size=0.85)
        hp, kn, an = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
        chain(f, _spiral(hp, kn, 1.55 * s, 1.7, phase=sx), size=0.95)
        chain(f, _spiral(kn, an, 1.05 * s, 2.0, phase=sx + 2), size=0.9)
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    chain(f, _spiral(J["pelvis"] + np.array([0, 0, 0.6]), J["chest"] + J["Rc"] @ np.array([0, 0, 2.2]), 2.95 * s, 2.6))
    chain(f, [Pc((-3.4, -0.6, 2.2)), Pc((0, -2.6, 0.4)), Pc((3.0, -2.2, -2.0)), Pc((2.8, 0.0, -2.6))])  # crossing the chest
    chain(f, [Pc((3.4, -0.6, 2.2)), Pc((0, -2.6, 0.2)), Pc((-3.0, -2.2, -2.2)), Pc((-2.8, 0.0, -2.8))])
    chain(f, [Pc((-3.3, 0.5, 2.3)), Pc((0, 2.3, 0.4)), Pc((2.9, 1.9, -2.1)), Pc((2.8, 0.2, -2.7))])  # and crossing the back
    chain(f, [Pc((3.3, 0.5, 2.3)), Pc((0, 2.3, 0.2)), Pc((-2.9, 1.9, -2.3)), Pc((-2.8, 0.2, -2.9))])
    hc = J["head"]
    # round the head: a band over the crown and one round the back of the skull, the face left open
    for z, a0, a1, rr in ((1.3, -40.0, 220.0, 1.85), (-0.35, -15.0, 195.0, 2.05)):
        pts = [hc + Rh @ (np.array([rr * math.cos(math.radians(a)), (rr + 0.12) * math.sin(math.radians(a)), z]) * hs)
               for a in np.linspace(a0, a1, 22)]
        chain(f, pts, size=0.8)
    chain(f, [hc + Rh @ (np.array([0.0, -1.2 + 3.2 * t, 2.05 - 1.6 * (t - 0.45) ** 2]) * hs) for t in np.linspace(0, 1, 10)], size=0.8)  # over the top
    # ---- the two lashes swinging from the fists, ending in barbed hooks
    for sx, ctrl in ((-1, [fists[-1], fists[-1] + np.array([-2.0, 0.5, 4.0]), np.array([-9.6, -3.0, Z(14.0)]), np.array([-7.6, -7.6, Z(1.4)])]),
                     (1, [fists[1], fists[1] + np.array([2.6, -1.0, -1.0]), np.array([9.0, -6.0, Z(6.0)]), np.array([6.0, -9.0, Z(1.2)])])):
        pts = [_cubic(ctrl, t) for t in np.linspace(0, 1, 40)]
        end = chain(f, pts, size=1.1)
        td = _n(pts[-1] - pts[-3])
        hu = _n(np.cross(td, (0, 0, 1)) + np.array([0, 0, 0.01]))
        f.add(Torus(end + td * 0.6, hu, 0.42, rf(0.22)), k=0.03)  # the eye of the hook
        sh0 = end + td * 0.95
        f.add(Cone(sh0, sh0 + td * 1.5, rf(0.42), rf(0.38)), k=0.05)  # shank
        b0 = sh0 + td * 1.5
        bend = b0 + td * 0.7 + hu * 0.75
        pt = b0 + hu * 1.35 - td * 0.55
        f.apply_ops(bezier_tube_ops(b0, bend, pt, rf(0.38), _tip(0.12), n=9, k=0.04))  # the curve, tapering to a point
        f.add(Cone(pt - _n(pt - bend) * 0.5 + hu * 0.05, pt - _n(pt - bend) * 0.5 + td * 0.55 - hu * 0.15, rf(0.24), _tip(0.1)), k=0.03)  # the barb
        f.add(Cone(sh0 + td * 0.3, sh0 + td * 0.3 - hu * 0.9 + td * 0.35, rf(0.3), _tip(0.1)), k=0.03)  # a spur on the shank
    # ---- a chain coiling on the floor from the left ankle, carrying part of the weight
    an = J[("ankle", 1)]
    pts = [an + np.array([0.6, -0.2, -0.4])] + [np.array([3.6 + 2.2 * math.cos(a), -4.6 + 2.2 * math.sin(a), Z(0.45)]) for a in np.linspace(2.0, 2.0 + 2 * math.pi * 1.2, 30)]
    chain(f, pts)
    # hooks and blades set into the bindings
    for _ in range(14):  # small curved barbs set in the bindings
        o = [J["chest"], J["pelvis"]][rng.integers(2)]
        d = _n(rng.normal(size=3) * np.array([1.0, 0.6, 0.6]))
        tp = f.surface_point(o, d, t_max=8.0)
        if tp is not None and tp[2] > Z(6.0):
            dn = _n(d - np.array([0, 0, 1.0]) * 0.8)
            f.apply_ops(bezier_tube_ops(tp - d * 0.15, tp + d * 0.5, tp + d * 0.45 + dn * 0.45, rf(0.33), _tip(0.1), n=5, k=0.04))
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    # ---- dungeon floor: an iron ring set in it, loose links
    # a big iron ring on a staple leaded into a floor stone, a length of loose chain, an open manacle
    sb = np.array([-6.2, 6.2, Z(0.2)])
    gops = [("add", Box(sb, (1.6, 1.4, 0.45), 0.2, rot_matrix(0, 0, 15)), 0.05),
            ("add", Ellipsoid(sb + np.array([0, 0, 0.5]), (0.75, 0.6, 0.35)), 0.1),  # the lead plug
            ("add", Torus(sb + np.array([0, 0, 0.75]), (1.0, 0.25, 0), 0.6, config.fdm_pick(0.34, 0.5)), 0.05),  # staple
            ("add", Torus(sb + np.array([0.2, -2.0, 0.45]), (0.1, 0.25, 1.0), 2.0, config.fdm_pick(0.45, 0.55)), 0.05)]  # the ring, lying over
    for j in range(7):
        c = np.array([-9.2 + 0.95 * j, -1.0 - 0.5 * j + 0.08 * j * j, Z(0.45)])
        tg = _n(np.array([0.95, -0.5 + 0.16 * j, 0.0]))
        nrm = np.array([0, 0, 1.0]) if j % 2 else _n(np.cross(tg, (0, 0, 1.0)))
        gops.append(("add", Link(c, tg, nrm, 0.62, 0.55, config.fdm_pick(0.34, 0.5)), 0.03))
    mc = np.array([1.5, 8.4, Z(0.55)])
    gops += [("add", Torus(mc, (0.2, 0.1, 1.0), 1.05, config.fdm_pick(0.4, 0.52)), 0.05),  # an open manacle
             ("sub", Box(mc + np.array([0.9, -0.6, 0]), (0.5, 0.5, 0.9), 0.0, rot_matrix(0, 0, 30)), 0.02),
             ("add", Sphere(mc + np.array([-1.05, 0.2, 0.0]), 0.5), 0.1)]  # its hinge
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (lashes excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/chain_devil.py",
#  "items": [
#   {"id": "detail:chain_devil", "name": "Chain Devil", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/chain_devil.jpg", "hp": 85, "armor_class": 16, "challenge": 8.0, "stat_block": "Chain Devil (SRD 5.1)", "engraved": "HP 85",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["slashing"],
#     "environment": ["nine-hells"],
#     "features": ["barbed hooks", "chain-wrapped", "grimace", "lashing chains"],
#     "gear": ["chains", "hooks", "iron ring", "manacle"],
#     "immunity": ["fire", "poison"],
#     "pose": ["striding, chains lashing"],
#     "race": ["chain devil"],
#     "resistance": ["bludgeoning", "cold", "piercing", "slashing"],
#     "role": ["tormentor"],
#     "weapons": ["chains", "hooks"]}}
#  ]}
# ///
