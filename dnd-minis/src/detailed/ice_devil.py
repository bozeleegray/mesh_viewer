"""Ice Devil (Gelugon), Large, 50 mm base: a towering, insect-like devil of the frozen Hells, striding
over cracked ice with a long spear of jagged ice levelled in both claws, its bulbous, mandibled head
thrust forward, carapace plates down its back, a long spiked tail curling behind it and ice crystals
jutting from the floor.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), drawn tall and lean with
an insect's segmentation: a ridged thorax, a segmented, pinched abdomen, armoured carapace plates down
the back, layered angular chitin plates cascading over each shoulder (keeled, with pointed rear corners),
and telescoping chitin sections down every limb (`carapace`): each section flares toward its far end, so
a lipped joint shows where the next begins, with a keel down the forearms, thighs and shins, knee-cap
plates, spiked elbows and knees, clawed three-fingered hands (`ghoul._hand`) and two-toed, taloned feet.
Head: a bulbous insect skull with compound eyes domed with facets, two pairs of long, jointed mandibles
with inner teeth and hooked tips, a fanged mouth, and spines sweeping back over the skull. Spear: a
faceted hexagonal ice shaft (`HexCrystal`) with frost-spike growths jutting from it, a jagged crystal
head and a crystal butt. Tail: long and curling, of telescoping lipped plates ringed with spikes, ending
in a venom bulb and a long crystal stinger with barbs.

Base (rocky): a sheet of frosted ice cracked in jagged lines from three impact points, with five big
clusters of hexagonal ice crystals and frost lumps.

Engraved HP 180 (SRD 5.1 Ice Devil).

Conventions: millimetres, Z up, the devil faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise2, OpList, Prim, Sphere
from detailed.bone_devil import _cubic, _frame_z, _tube
from detailed.canine import _n
from detailed.ghoul import _hand
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops

META = {"name": "Ice Devil", "diam": 50.0, "size": "L", "height": 50.0, "color": (170, 196, 214)}
TAGS = {"category": "monster", "race": "ice devil", "creature_type": "fiend", "role": "commander",
        "weapons": ["ice spear", "claws", "tail", "bite"], "gear": ["ice spear"], "armor": "none",
        "features": ["insect head", "mandibles", "compound eyes", "carapace", "spiked tail", "ice crystals"],
        "pose": "striding, spear levelled"}
HEAD_TOP = None


class HexCrystal(Prim):
    """Hexagonal ice prism from `base` along d, length ln, across-flats radius r, tapering over its last
    `tip` fraction to a point of radius r_tip (tip=0: a flat-ended prism, used for the spear shaft)."""

    def __init__(self, base, d, ln, r, tip=0.3, r_tip=0.3, spin=0.0):
        self.b, self.d, self.ln, self.r, self.tip, self.rt = np.asarray(base, float), _n(d), float(ln), float(r), float(tip), float(r_tip)
        u = _n(np.cross(self.d, (0.3, 0.2, 1.0) if abs(self.d[2]) < 0.9 else (1.0, 0, 0)))
        v = np.cross(self.d, u)
        c, s_ = math.cos(spin), math.sin(spin)
        self.u, self.v = c * u + s_ * v, -s_ * u + c * v

    def bbox(self):
        e = self.r * 1.2
        a, b = self.b, self.b + self.d * self.ln
        return np.minimum(a, b) - e, np.maximum(a, b) + e

    def __call__(self, X, Y, Z):
        px, py, pz = X - self.b[0], Y - self.b[1], Z - self.b[2]
        z = px * self.d[0] + py * self.d[1] + pz * self.d[2]
        x = px * self.u[0] + py * self.u[1] + pz * self.u[2]
        y = px * self.v[0] + py * self.v[1] + pz * self.v[2]
        hexd = np.maximum(np.abs(x), np.maximum(np.abs(0.5 * x + 0.866 * y), np.abs(0.5 * x - 0.866 * y)))
        if self.tip > 0:
            z0 = self.ln * (1 - self.tip)
            rr = np.where(z < z0, self.r, self.r + (self.rt - self.r) * np.clip((z - z0) / (self.ln - z0), 0, 1))
            side = (hexd - rr) * 0.85
        else:
            side = hexd - self.r
        return np.maximum(side, np.maximum(-z, z - self.ln))


def crystal(ops, base, d, ln, r, k=0.1, rng=None):
    """Ice crystal: a hexagonal prism ending in a faceted point."""
    rf = config.r_feature
    spin = 0.0 if rng is None else rng.uniform(0, math.pi)
    ops.append(("add", HexCrystal(base, d, ln, r, tip=0.35, r_tip=rf(0.3), spin=spin), k))


def _limb_r(f, a, b):
    """Radius of a limb at the middle of segment a-b, from the field."""
    mid = (a + b) / 2
    d = _n(b - a)
    perp = _n(np.cross(d, (0.3, 0.7, 0.2)))
    rs = []
    for v in (perp, -perp, np.cross(d, perp), -np.cross(d, perp)):
        tp = f.surface_point(mid, v, t_max=6.0)
        if tp is not None:
            rs.append(np.linalg.norm(tp - mid))
    return float(np.median(rs)) if rs else 1.0


def carapace(f, a, b, n, keel=None):
    """Telescoping chitin sections from a to b: each section flares toward its far end, so a lipped
    joint shows where the next, narrower one starts; an optional ridge keel along side `keel`."""
    r = _limb_r(f, a, b)
    rf = config.r_feature
    for i in range(n):
        p0 = a + (b - a) * (i / n + 0.02)
        p1 = a + (b - a) * ((i + 1) / n - 0.03)
        f.add(Cone(p0, p1, r * 0.98, r * 1.2), k=0.05)
        if keel is not None:
            q0, q1 = p0 + keel * r * 1.0, p1 + keel * r * 1.15
            f.add(Cone(q0, q1, rf(0.3), rf(0.38)), k=0.08)


def build(seed=1180):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    # the spear: levelled forward and slightly down, held low at the hip and forward
    butt = np.array([9.0, 12.0, Z(22.0)])
    sp_tip = np.array([-4.5, -13.0, Z(18.5)])
    ax = _n(sp_tip - butt)
    g0, g1 = butt + (sp_tip - butt) * 0.3, butt + (sp_tip - butt) * 0.56
    pose = {"scale": 1.62, "pelvis": (0.0, 3.0, Z(20.0)), "pelvis_rot": (10, 0, 12), "chest_rot": (20, 0, 14),
            "head_rot": (-26, 0, -14), "span_mul": 0.95, "head_scale": 0.95, "leg_mul": 1.05, "torso_mul": 1.05,
            "ankle": {-1: (-4.4, -5.0, Z(2.8)), 1: (5.0, 10.0, Z(2.8))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.35, -1.0, 0.0)},
            "knee_pole": {-1: (-0.3, -1.0, 0.0), 1: (0.4, -1.0, 0.0)},
            "hand": {-1: tuple(g1), 1: tuple(g0)},
            "elbow_pole": {-1: (-1.0, 0.0, -0.8), 1: (1.0, 0.6, -0.6)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=-0.9, chest_mul=1.0)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.85, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.88)
        an, tf = J[("ankle", sx)], J[("toe", sx)]
        sd = np.cross(tf, (0, 0, 1))
        ball = np.array([an[0], an[1], Z(1.0)]) + tf * 2.6
        ops += [("add", Cone(an, ball, 1.1, 0.95), 0.3), ("add", Cone(an, an - tf * 2.0 + np.array([0, 0, -1.6]), 0.9, 0.55), 0.2)]  # heel spur
        for a in (-1, 1):  # two taloned toes
            d = _n(tf + sd * a * 0.35)
            ops += [("add", Cone(ball, ball + d * 2.2 + np.array([0, 0, -0.2]), 0.8, 0.6), 0.15),
                    ("add", Cone(ball + d * 2.2 + np.array([0, 0, -0.2]), ball + d * 3.6 + np.array([0, 0, -0.9]), 0.55, rf(0.32)), 0.06)]
    # segmented, pinched abdomen
    for j in range(4):
        q = Pp((0, 0.1, 2.6 - 0.9 * j))
        ops.append(("add", Ellipsoid(q, np.array([2.4 - 0.15 * j, 1.9, 0.6]) * s, Rp), 0.25))
    hops = OpList()
    for sx in (-1, 1):
        wr = J[("wrist", sx)]
        _hand(hops, wr, _n(J[("hand", sx)] - J[("elbow", sx)]), np.array([sx * -0.6, 0.0, 0.8]), s=s * 1.0, spread=20.0, curl=60.0, talon=1.0)
    # ---- spear of ice
    rsp = config.r_haft(0.75)
    Lsp = float(np.linalg.norm(sp_tip - butt))
    ops.append(("add", HexCrystal(butt, ax, Lsp, rsp * 1.05, tip=0.0, spin=0.4), 0.0))  # faceted ice shaft
    side = _n(np.cross(ax, (0, 0, 1)))
    up = np.cross(side, ax)
    for t in (0.12, 0.2, 0.43, 0.68, 0.8):  # frost-spike growths jutting from the shaft, clear of the grips
        q = butt + (sp_tip - butt) * t
        for kk in range(int(rng.integers(2, 4))):
            a = rng.uniform(0, 2 * math.pi)
            dv = _n(side * math.cos(a) + up * math.sin(a) + ax * rng.uniform(0.3, 0.8))
            crystal(ops, q - dv * 0.3, dv, rng.uniform(1.6, 2.6), config.fdm_pick(0.42, 0.55), k=0.1, rng=rng)
    crystal(ops, sp_tip - ax * 0.6, ax, 7.5, 1.5, k=0.2, rng=rng)  # main head
    for d, ln in ((ax + side * 0.6, 4.0), (ax - side * 0.6, 3.6), (ax + up * 0.6, 3.2), (ax - up * 0.5, 2.8)):
        crystal(ops, sp_tip, d, ln, 1.0, k=0.15)
    for d in (-ax + side * 0.5, -ax - side * 0.4 + up * 0.4, -ax - up * 0.5):
        crystal(ops, butt, d, 1.8, 0.7, k=0.15)
    # ---- the tail: long, banded, curling behind, ringed with spikes
    tc = [Pp((0, 2.4, -1.0)), np.array([3.0, 16.0, Z(10.0)]), np.array([16.0, 14.0, Z(3.0)]), np.array([18.0, 0.0, Z(6.0)])]
    tpts = [_cubic(tc, t) for t in np.linspace(0, 1, 32)]
    _tube(ops, tpts, 2.0, 0.8, k=0.3)
    for i in range(2, 30, 2):
        tg = _n(tpts[i + 1] - tpts[i - 1])
        r = 2.0 - 1.2 * i / 31
        nxt = tpts[min(i + 2, 31)]
        ops.append(("add", Cone(tpts[i] - tg * 0.2, nxt - tg * 0.15, r * 1.12, r * 1.32), 0.05))  # telescoping tail plate, lipped at each joint
        if i % 4 == 0:
            for d in (np.array([0, 0, 1.0]), _n(np.cross(tg, (0, 0, 1))), -_n(np.cross(tg, (0, 0, 1)))):
                q = tpts[i] + d * r * 1.2
                ops.append(("add", Cone(q, q + _n(d - tg * 0.7) * (1.2 + 0.9 * r), 0.5 + 0.15 * r, rf(0.3)), 0.06))
    end, td = tpts[-1], _n(tpts[-1] - tpts[-3])
    ops.append(("add", Ellipsoid(end + td * 0.4, (1.15, 1.15, 1.4), _frame_z(td)), 0.2))  # venom bulb
    crystal(ops, end + td * 0.6, td + np.array([0, 0, 0.25]), 5.2, 0.95, k=0.15)  # the crystal stinger
    sd_t = _n(np.cross(td, (0, 0, 1)))
    for sg in (-1, 1):  # barbs at its root
        q = end + td * 1.6 + sd_t * sg * 0.7
        ops.append(("add", Cone(q, q + _n(sd_t * sg - td * 0.7) * 1.6, 0.45, rf(0.3)), 0.06))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(50.0)), h)
    f.apply_ops(ops)
    for op, p, k in hops.ops:
        f.apply(p, op, k)
    # ---- the insect head: bulbous ridged skull, compound eyes, two pairs of mandibles, spines
    Rh = J["Rh"]
    hc = J["head"]
    P = lambda q: hc + Rh @ (np.asarray(q, float) * s)  # noqa: E731
    f.add(Ellipsoid(P((0, 0.4, 0.4)), np.array([1.9, 2.4, 2.0]) * s, Rh), k=0.3)  # bulbous skull
    f.add(Ellipsoid(P((0, -1.5, -0.6)), np.array([1.25, 1.3, 1.1]) * s, Rh), k=0.5)  # face
    f.add(Cone(P((0, -0.4, -1.4)), J["neck"], 1.0 * s, 1.2 * s), k=0.4)
    for j in range(4):  # ridges over the skull
        f.add(Ellipsoid(P((0, -0.9 + 0.9 * j, 2.15 - 0.15 * j * j)), np.array([0.3, 0.5, 0.3]) * s, Rh), k=0.15)
    for sx in (-1, 1):
        ec = P((sx * 1.15, -1.55, 0.1))
        f.add(Ellipsoid(ec, np.array([0.7, 0.6, 0.75]) * s, Rh), k=0.15)  # compound eye
        fr_ = config.fdm_pick(0.3, 0.42)
        for ring, nn in ((0.0, 1), (0.45, 6), (0.85, 10)):  # domed facets over the eye
            for a in range(nn):
                th = 2 * math.pi * (a + 0.5 * (ring > 0.5)) / nn
                dv = _n(Rh @ np.array([sx * ring * math.cos(th) * 0.9, -1.0, ring * math.sin(th)]))
                tp = f.surface_point(ec, dv, t_max=3.0)
                if tp is not None:
                    f.add(Sphere(tp - dv * 0.12, fr_), k=0.05)
        for lvl, z0 in ((0, -1.1), (1, -1.75)):  # mandibles: long, jointed and hooked, curving inward
            a = P((sx * 0.75, -2.0, z0))
            b = P((sx * 1.35, -3.6 - 0.2 * lvl, z0 - 0.35))
            c = P((sx * 1.05, -4.5 - 0.3 * lvl, z0 - 0.55))
            d = P((sx * 0.3, -4.75 - 0.3 * lvl, z0 - 0.45))  # the hook, turning in
            f.add(Cone(a, b, 0.62, 0.5), k=0.12)
            f.add(Sphere(b, 0.55), k=0.08)  # joint
            f.add(Cone(b, c, 0.5, 0.38), k=0.08)
            f.add(Cone(c, d, 0.38, rf(0.3)), k=0.06)
            f.add(Cone((b + c) / 2, (b + c) / 2 + Rh @ np.array([-sx * 0.6, -0.1, 0.0]) * s, 0.3, rf(0.3)), k=0.04)  # inner tooth
        sp = [P((sx * 0.5, -0.9, 1.6)), P((sx * 0.9, -0.2, 3.3)), P((sx * 1.3, 1.6, 3.9)), P((sx * 1.5, 3.0, 3.2))]
        for q0, q1, r0, r1 in zip(sp[:-1], sp[1:], (0.5, 0.42, 0.36), (0.42, 0.36, 0.3)):  # spines sweeping back
            f.add(Cone(q0, q1, rf(r0), rf(r1)), k=0.08)
    f.sub(Ellipsoid(P((0, -2.6, -1.5)), np.array([0.6, 0.4, 0.35]) * s, Rh), k=0.1)  # mouth
    for j in range(5):
        x = -0.4 + 0.2 * j
        f.add(Cone(P((x, -2.45, -1.2)), P((x, -2.55, -1.55)), rf(0.3), rf(0.27)), k=0.03)
    # ---- carapace plates: thorax ridge, back, shoulders, banded limbs, spiked elbows and knees
    for j in range(6):
        q = J["chest"] + Rc @ (np.array([0, 0.3, 3.0 - 1.1 * j]) * s)
        tp = f.surface_point(q, _n(Rc @ np.array([0, 1.0, 0.2])), t_max=10.0)
        if tp is not None:
            f.add(Ellipsoid(tp, np.array([3.2 - 0.25 * j, 0.9, 1.0]) * s * 0.75, Rc), k=0.25)
    for j in range(3):
        f.add(Ellipsoid(Pc((0, -1.6, 1.8 - 1.2 * j)), np.array([2.8 - 0.3 * j, 0.9, 0.5]) * s, Rc), k=0.2)  # thorax ridges
    for sx in (-1, 1):
        for j in range(3):  # layered, angular chitin plates cascading over the shoulder
            ang = math.radians(sx * (18 + 16 * j))
            Rt = Rc @ np.array([[math.cos(ang), 0, math.sin(ang)], [0, 1.0, 0], [-math.sin(ang), 0, math.cos(ang)]])
            q = J[("sh", sx)] + Rc @ np.array([sx * (0.15 + 0.45 * j), 0.15, 0.85 - 0.6 * j]) * s
            f.add(Box(q, np.array([1.25 - 0.12 * j, 1.3 - 0.1 * j, 0.24]) * s, 0.2, Rt), k=0.12)
            f.add(Cone(q + Rt @ np.array([0, -1.0, 0.3]) * s, q + Rt @ np.array([0, 1.1, 0.3]) * s, rf(0.32), rf(0.32)), k=0.08)  # keel
            tip_ = q + Rt @ np.array([sx * 1.15, 0.7, 0.1]) * s
            f.add(Cone(tip_ - Rt @ np.array([sx * 0.6, 0, 0]) * s, tip_ + Rt @ np.array([sx * 0.5, 0.5, -0.1]) * s, 0.45, rf(0.3)), k=0.06)  # its pointed rear corner
        el_out = _n(J[("elbow", sx)] - (J[("sh", sx)] + J[("wrist", sx)]) / 2)
        carapace(f, J[("sh", sx)] + (J[("elbow", sx)] - J[("sh", sx)]) * 0.15, J[("elbow", sx)], 2)
        carapace(f, J[("elbow", sx)], J[("wrist", sx)], 3, keel=el_out)
        carapace(f, J[("hip", sx)] + (J[("knee", sx)] - J[("hip", sx)]) * 0.12, J[("knee", sx)], 3, keel=np.array([0, -1.0, 0]))
        carapace(f, J[("knee", sx)], J[("ankle", sx)], 4, keel=np.array([0, -1.0, 0.0]))
        f.add(Ellipsoid(J[("knee", sx)] + np.array([0, -0.6, 0.2]) * s, np.array([1.0, 0.6, 1.1]) * s, _frame_z(np.array([0, -1.0, 0.4]))), k=0.15)  # knee cap plate
        for jt, out in ((J[("elbow", sx)], _n(J[("elbow", sx)] - (J[("sh", sx)] + J[("wrist", sx)]) / 2)),
                        (J[("knee", sx)], np.array([0, -1.0, 0.3]))):
            tp = f.surface_point(jt, out, t_max=5.0)
            if tp is not None:
                f.add(Cone(tp - out * 0.2, tp + out * 1.6, 0.6, rf(0.3)), k=0.1)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc, (0, 0, 1), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    # ---- sheet ice: frosted, cracked from impact points, with big crystal clusters and frost lumps
    gops = []
    for c in ((-15.0, -6.0), (14.0, -12.0), (-12.0, 14.0), (-2.0, -18.0), (17.0, 8.0)):
        cc = np.array([c[0], c[1], Z(0.0)])
        n_c = config.fdm_pick(6, 4)
        for kk in range(n_c):
            d = _n(np.array([rng.normal() * 0.45, rng.normal() * 0.45, 1.0]))
            big = kk == 0
            crystal(gops, cc + rng.normal(size=3) * np.array([0.9, 0.9, 0]), d, rng.uniform(5.5, 7.5) if big else rng.uniform(2.5, 5.0),
                    rng.uniform(1.2, 1.5) if big else rng.uniform(0.6, 1.0), k=0.12, rng=rng)
    for _ in range(6):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(10.0, 20.0)
        gops.append(("add", Ellipsoid((r * math.cos(a), r * math.sin(a), Z(0.3)), (rng.uniform(1.0, 1.8), rng.uniform(0.8, 1.4), 0.6)), 0.3))
    ground = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(9.0)), config.vox(0.12))
    Xg, Yg, Zg = ground.grid()
    rr_ = np.sqrt(Xg ** 2 + Yg ** 2)
    nz = Noise2(0.9, seed + 3)
    frost = 0.06 * nz(np.broadcast_to(Xg, rr_.shape), np.broadcast_to(Yg, rr_.shape))  # frost texture
    ground.d = np.broadcast_to(np.maximum(Zg - Z(0.45) - frost, rr_ - (R_top - 1.2)), ground.d.shape).astype(np.float32)
    ground.apply_ops(gops)
    cw = config.fdm_pick(0.28, 0.45)
    for o in ((-6.0, -14.0), (10.0, 2.0), (-9.0, 6.0)):  # cracks radiating from impact points, jagged
        for _ in range(5):
            a = rng.uniform(0, 2 * math.pi)
            p0 = np.array([o[0], o[1]])
            for j in range(5):
                a += rng.uniform(-0.45, 0.45)
                p1 = p0 + np.array([math.cos(a), math.sin(a)]) * rng.uniform(1.3, 2.4)
                ground.sub(Cone(np.r_[p0, Z(0.4)], np.r_[p1, Z(0.4)], cw * (1 - 0.12 * j), cw * (1 - 0.12 * (j + 1)) + 0.05), k=0.03)
                p0 = p1
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (spines, spear and tail excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ice_devil.py",
#  "items": [
#   {"id": "detail:ice_devil", "name": "Ice Devil", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/ice_devil.jpg", "hp": 180, "armor_class": 18, "challenge": 14.0, "stat_block": "Ice Devil (SRD 5.1)", "engraved": "HP 180",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["bludgeoning", "cold", "piercing", "slashing"],
#     "environment": ["nine-hells"],
#     "features": ["carapace", "compound eyes", "ice crystals", "insect head", "mandibles", "spiked tail"],
#     "gear": ["ice spear"],
#     "immunity": ["fire", "poison"],
#     "pose": ["striding, spear levelled"],
#     "race": ["ice devil"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["commander"],
#     "weapons": ["bite", "claws", "ice spear", "tail"]}}
#  ]}
# ///
