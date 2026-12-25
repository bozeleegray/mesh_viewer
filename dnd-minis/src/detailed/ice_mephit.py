"""Ice Mephit, Small, 25 mm base: an impish creature of living ice perched on a frost-rimed boulder,
bat wings spread wide, the right arm flung up with a jagged shard of ice in its fist, ready to hurl, the
left arm swept down and back, its fingers pointed at the ground where a burst of frost crystals erupts.
Its jaw hangs open in a sneer, icicles hang from its chin and elbows, and a crown of ice spikes juts back
off its scalp between two stubby horns.

Body on the Magma Mephit / Imp kit (`imp._Limb`, `imp._hand`, `imp._foot`, `imp._wing`): the same
swept limbs and pose. Skin: a mild frosty crust (`magma_mephit.crust_fn`) under a crystalline pass
(`_ice_skin`): Voronoi facets dished slightly with raised glassy ridges along their borders, and frost
rime on the upward-facing surfaces. Ice: every shard is a `HexShard`, a hexagonal prism with flat faces
and sharp edges ending in a six-sided point; the raised fist grips a big double-terminated spear with side
crystals; the crown is nine distinct crystal spikes, and the horns are capped with crystal points and
spurs. Wings: rime beads along the free edges and tapering icicles from the lower edges and the lowest
finger tips (the edges are found by probing the field outward from the wrist and the elbow).

Base (rocky): the boulder is rimed and crusted with clustered ice shards; rime lines with feathered
branches radiate over the floor from the frost burst; wind-sculpted crescent drifts (rippled windward
slopes, scooped lee faces), scattered ice crystals and pebbles.

Engraved HP 21 (SRD 5.1 Ice Mephit).

Conventions: millimetres, Z up, the mephit faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from scipy.spatial import cKDTree

from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, OpList, Prim, Sphere, rot_matrix
from detailed.canine import _n, _tip
from detailed.magma_mephit import crust_fn
from detailed.imp import _bend_out, _foot, _frame, _hand, _Limb, _perp, _wing
from detailed.parts import bezier_tube_ops

META = {"name": "Ice Mephit", "diam": 25.0, "size": "S", "height": 20.0, "color": (168, 196, 214)}
TAGS = {"category": "monster", "race": "mephit", "creature_type": "elemental", "role": "trickster",
        "weapons": ["ice shard", "frost breath"], "gear": ["ice boulder"], "armor": "none",
        "features": ["wings", "horns", "icicles", "ice crown", "open jaw", "claws", "frost burst"],
        "pose": "standing on a boulder, wings spread, hurling an ice shard"}
HEAD_TOP = None


class HexShard(Prim):
    """A six-sided crystal: a hexagonal prism of apothem a from b along d, flat faces and sharp edges,
    ending over its last `tf` of length in a faceted six-sided point (apothem down to amin)."""

    def __init__(self, b, d, L, a, tf=0.32, amin=None, rot=0.0):
        self.b, d = np.asarray(b, float), _n(np.asarray(d, float))
        u = np.cross(d, np.array([0, 0, 1.0]))
        u = _n(u) if np.linalg.norm(u) > 1e-6 else np.array([1.0, 0, 0])
        v = np.cross(d, u)
        c, s_ = math.cos(math.radians(rot)), math.sin(math.radians(rot))
        u, v = u * c + v * s_, -u * s_ + v * c
        self.R = np.stack([u, v, d], 1)
        self.L, self.a, self.tf = float(L), float(a), float(tf)
        self.amin = config.fdm_pick(0.1, 0.5) if amin is None else float(amin)
        self.d = d

    def bbox(self):
        e = self.a * 1.16 + 0.05
        p0, p1 = self.b, self.b + self.d * self.L
        return np.minimum(p0, p1) - e, np.maximum(p0, p1) + e

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.b[0], Y - self.b[1], Z - self.b[2]
        R = self.R
        lx, ly, lz = (R[0, i] * dx + R[1, i] * dy + R[2, i] * dz for i in range(3))
        g = np.clip((self.L - lz) / (self.L * self.tf), 0.0, 1.0)
        ap = self.amin + (self.a - self.amin) * g
        qx, qy = np.abs(lx), np.abs(ly)
        dh = np.maximum(qx * 0.866025 + qy * 0.5, qy) - ap
        return np.maximum(dh, np.maximum(-lz, lz - self.L))


def shard(ops, base, d, ln, r, k=0.08, tf=0.32):
    """Ice shard: a faceted hexagonal crystal (flat faces, sharp edges) ending in a six-sided point."""
    base = np.asarray(base, float)
    rot = float((abs(base[0]) * 37.0 + abs(base[1]) * 53.0 + abs(base[2]) * 11.0) % 60.0)
    ops.append(("add", HexShard(base, d, ln, max(r * 0.95, config.fdm_pick(0.0, 0.64)), tf=tf, rot=rot), k * 0.4))


def _ice_skin(f, zmin, seed, cell=0.85):
    """Crystalline skin over the surface band above zmin: Voronoi facets, dished slightly, with raised
    glassy ridges along their borders, and frost rime (fine bumps) on the upward-facing surfaces."""
    idx = np.nonzero(np.abs(f.d) < 0.3)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    keep = P[:, 2] > zmin
    idx = tuple(i[keep] for i in idx)
    P = P[keep]
    rng = np.random.default_rng(seed)
    lo, hi = P.min(0) - 1.0, P.max(0) + 1.0
    n = int(np.prod((hi - lo) / cell))
    tree = cKDTree(lo + rng.random((n, 3)) * (hi - lo))
    dd, _ = tree.query(P, k=2)
    edge = dd[:, 1] - dd[:, 0]
    ridge = np.clip((0.14 - edge) / 0.14, 0.0, 1.0)
    disp = -0.075 * ridge * ridge * (3 - 2 * ridge) + 0.035 * np.clip(dd[:, 0] / cell, 0.0, 1.0)
    i, j, k = (np.clip(a, 1, m - 2) for a, m in zip(idx, f.d.shape))
    gx, gy, gz = (f.d[i + 1, j, k] - f.d[i - 1, j, k], f.d[i, j + 1, k] - f.d[i, j - 1, k], f.d[i, j, k + 1] - f.d[i, j, k - 1])
    nz = gz / np.maximum(np.sqrt(gx * gx + gy * gy + gz * gz), 1e-9)
    nr = Noise3(0.22, seed + 5)
    rime = np.clip((nz - 0.3) / 0.4, 0.0, 1.0) * np.clip(nr(P[:, 0], P[:, 1], P[:, 2]) * 1.5, 0.0, 1.0)
    f.d[idx] = (f.d[idx] + disp - 0.07 * rime).astype(np.float32)


def build(seed=1313):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.075, 0.08))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 26.0), h)
    skin = crust_fn(seed, amp=0.035, crack=0.0, cell=0.7)  # mild: the crystalline facets come later
    rock = crust_fn(seed + 7, amp=0.22, crack=0.0, cell=1.6)
    up = np.array([0, 0, 1.0])
    # ---- the boulder
    T = H + 3.0
    ops = OpList()
    ops.add(Displace(Ellipsoid((0.2, 0.4, H + 0.9), (5.4, 4.8, 2.2)), rock, 0.3), 0.0)
    ops.add(Displace(Ellipsoid((-2.6, 2.6, H + 1.6), (2.4, 2.2, 1.6)), rock, 0.3), 0.8)
    ops.add(Displace(Ellipsoid((3.0, -1.6, H + 0.8), (2.0, 2.2, 1.3)), rock, 0.3), 0.8)
    f.apply_ops(ops.ops)
    # ---- torso: upright, heavier than the imp
    pelvis = np.array([0.0, 0.7, T + 5.0])
    belly = np.array([0.0, 0.1, T + 6.4])
    chest = np.array([0.0, -0.3, T + 8.3])
    neck = np.array([0.0, -0.8, T + 9.9])
    hc = np.array([0.0, -1.3, T + 11.4])
    Mc = rot_matrix(-12, 0, 0)
    ops = OpList()
    ops.add(Displace(Ellipsoid(pelvis, (1.5, 1.25, 1.15), rot_matrix(-15, 0, 0)), skin, 0.2), 0.0)
    ops.add(Displace(Ellipsoid(belly, (1.4, 1.3, 1.3)), skin, 0.2), 0.6)
    ops.add(Displace(Ellipsoid(chest, (1.8, 1.3, 1.65), Mc), skin, 0.2), 0.6)
    for sx in (-1, 1):
        ops.add(Displace(Ellipsoid(chest + np.array([sx * 0.8, -0.85, 0.4]), (0.75, 0.42, 0.6), Mc), skin, 0.2), 0.3)  # pectorals
        ops.add(Displace(Ellipsoid(chest + np.array([sx * 1.6, 0.05, 0.85]), (0.7, 0.7, 0.62)), skin, 0.2), 0.35)  # shoulders
    ops.add(Cone(chest + np.array([0, -0.2, 1.1]), neck, 0.85, 0.6), 0.4)
    ops.add(Cone(neck, hc + np.array([0, 0.5, -0.9]), 0.6, 0.66), 0.3)
    f.apply_ops(ops.ops)
    # ---- legs: digitigrade, planted on the rock, the right a half step back
    ops = OpList()
    legs = {1: (np.array([1.7, -1.7, T + 3.1]), np.array([1.65, 0.5, T + 1.25]), np.array([1.85, -1.2, T + 0.25])),
            -1: (np.array([-1.7, -0.9, T + 3.0]), np.array([-1.6, 1.4, T + 1.3]), np.array([-1.8, -0.3, T + 0.2]))}
    for sx, (knee, hock, ball) in legs.items():
        hip = pelvis + np.array([sx * 1.1, -0.2, -0.25])
        ok = _bend_out(hip, knee, hock)
        th = _n(knee - hip)
        sh_d = _n(hock - knee)
        ops.add(Displace(_Limb(hip, knee, ok, [(0.0, 1.0, 0.98, -0.05), (0.3, 0.9, 0.95, 0.1), (0.7, 0.64, 0.66, 0.05),
                                               (1.0, 0.52, 0.5, -0.03)]), skin, 0.2), 0.4)
        ops.add(Ellipsoid(knee + ok * 0.32 - th * 0.08, (0.32, 0.22, 0.36), _frame(_n(th - sh_d), ok)), 0.12)
        fs = _perp(ok, sh_d)
        ops.add(Displace(_Limb(knee, hock, fs, [(0.0, 0.55, 0.52, 0.0), (0.25, 0.5, 0.62, -0.15), (0.6, 0.4, 0.44, -0.06),
                                                (1.0, 0.38, 0.36, 0.0)]), skin, 0.2), 0.25)
        _foot(ops, hock, ball, (sx * 0.15, -1.0, 0), T - 0.15, toe_r=config.fdm_pick(0.36, 0.5))
    f.apply_ops(ops.ops)
    # ---- arms
    ops = OpList()
    sR, sL = chest + np.array([-1.6, 0.0, 0.8]), chest + np.array([1.6, 0.0, 0.8])
    eR, wR = np.array([-3.1, -1.5, T + 10.1]), np.array([-3.0, -3.6, T + 11.6])  # flung up and forward
    eL, wL = np.array([3.3, 0.9, T + 7.4]), np.array([3.8, 0.4, T + 5.4])  # swept down and back
    for s0, e, w in ((sR, eR, wR), (sL, eL, wL)):
        out = _bend_out(s0, e, w)
        ops.add(Displace(_Limb(s0, e, -out, [(0.0, 0.62, 0.62, 0.0), (0.3, 0.54, 0.56, 0.04), (0.6, 0.46, 0.5, 0.06),
                                             (1.0, 0.42, 0.38, -0.02)]), skin, 0.2), 0.25)
        ops.add(Displace(_Limb(e, w, -out, [(0.0, 0.42, 0.4, 0.0), (0.25, 0.48, 0.44, 0.05), (0.6, 0.38, 0.35, 0.02),
                                            (1.0, 0.34, 0.3, 0.0)]), skin, 0.2), 0.2)
        oc = _perp(out, _n(w - e))
        ops.add(Ellipsoid(e + oc * 0.28, (0.28, 0.26, 0.32), _frame(_n(_n(w - e) + _n(s0 - e)), oc)), 0.1)  # elbow
    _hand(ops, wR, np.array([0.0, -0.7, 0.55]), np.array([0.1, 0.2, 1.0]), s=1.05, spread=20.0, curl=40.0)
    _hand(ops, wL, np.array([0.15, -0.3, -1.0]), np.array([-1.0, 0.2, 0.0]), s=1.05, spread=12.0, curl=30.0)
    f.apply_ops(ops.ops)
    rf = config.r_feature
    # ---- head: an icy skull, brow ridge, deep cold eyes, open jaw hung with icicles, stubby horns
    hf = _n(np.array([0.1, -1.0, 0.1]))
    sd = _n(np.cross(hf, up))
    hu = np.cross(sd, hf)
    P = lambda q: hc + sd * q[0] + (-hf) * q[1] + hu * q[2]  # noqa: E731  local: x side, y back (+), z up
    M = np.stack([sd, -hf, hu], 1)
    ops = []
    ops.append(("add", Displace(Ellipsoid(P((0, 0.1, 0.25)), (1.25, 1.3, 1.25), M), skin, 0.2), 0.0))  # cranium
    ops.append(("add", Displace(Ellipsoid(P((0, -0.8, 0.35)), (1.15, 0.55, 0.4), M), skin, 0.2), 0.3))  # brow ridge
    ops.append(("add", Ellipsoid(P((0, -0.95, -0.35)), (0.75, 0.7, 0.55), M), 0.35))  # snout
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(P((sx * 0.8, -0.5, -0.3)), (0.45, 0.55, 0.45), M), 0.3))  # cheekbones
    Rj = rot_matrix(28, 0, 0)
    jaw_c = P((0, -0.7, -0.95))
    ops.append(("add", Ellipsoid(jaw_c + M @ (Rj @ np.array([0, -0.3, -0.25])), (0.7, 0.85, 0.32), M @ Rj), 0.3))  # dropped jaw
    f.apply_ops(ops)
    f.sub(Ellipsoid(P((0, -1.25, -0.7)), (0.55, 0.5, 0.3), M), k=0.08)  # gaping mouth
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.45, -1.2, 0.12)), 0.3), k=0.08)  # deep sockets
        f.add(Sphere(P((sx * 0.45, -1.0, 0.1)), config.r_feature(0.22)), k=0.05)  # cold glinting eyes
        for k_ in range(2):  # fangs
            x = sx * (0.22 + 0.2 * k_)
            f.add(Cone(P((x, -1.3, -0.45)), P((x, -1.38, -0.78)), config.r_feature(0.16), _tip(0.07)), k=0.03)
        # stubby horns curving back
        f.apply_ops(bezier_tube_ops(P((sx * 0.7, -0.4, 1.05)), P((sx * 1.15, 0.1, 1.65)), P((sx * 1.2, 0.9, 1.9)),
                                    0.36, _tip(0.12), n=7, k=0.15))
    # ---- crystalline skin: facets, glassy ridges, rime
    _ice_skin(f, T + 0.35, seed + 11)
    # ---- a big jagged spear of ice in the raised fist, double-terminated, with side crystals
    iops = []
    grip = wR + np.array([0.0, -0.5, 0.7])
    dS = _n(np.array([0.1, -0.35, 1.0]))
    sS = _n(np.cross(dS, np.array([0, 1.0, 0])))
    shard(iops, grip - dS * 0.4, dS, 6.2, 0.64, tf=0.24)
    shard(iops, grip + dS * 0.4, -dS, 2.4, 0.56, tf=0.5)
    shard(iops, grip + dS * 2.0, _n(dS + sS * 0.75), 1.7, rf(0.34))
    shard(iops, grip + dS * 3.3, _n(dS - sS * 0.65 - np.array([0, 0.3, 0])), 1.4, rf(0.3))
    shard(iops, grip + dS * 0.6, _n(dS * 0.4 + sS * 0.9), 1.1, rf(0.28))
    # ---- the frost burst where the left hand points: a crystal cluster and rime lines radiating over the floor
    land = np.array([6.6, -4.8, H + 0.2])
    for k_ in range(7):
        a = 2 * math.pi * k_ / 7 + 0.3
        d = np.array([math.cos(a) * 0.7, math.sin(a) * 0.7, 1.0])
        shard(iops, land + np.array([math.cos(a), math.sin(a), 0]) * 0.4, d, rng.uniform(2.2, 3.4), rf(0.5))
    iops.append(("add", Ellipsoid(land, (1.4, 1.2, 0.4)), 0.3))
    for k_ in range(10):
        a = 2 * math.pi * k_ / 10 + rng.uniform(-0.2, 0.2)
        dr = np.array([math.cos(a), math.sin(a), 0.0])
        sd_ = np.array([-dr[1], dr[0], 0.0])
        L_ = rng.uniform(2.4, 4.2)
        for zz in (H + 0.05, H - 0.35):  # the visible ridge on a buried footing
            iops.append(("add", Cone(np.array([land[0], land[1], zz]) + dr * 0.9, np.array([land[0], land[1], zz]) + dr * L_, rf(0.26), rf(0.18)), 0.05))
        for t_, sg in ((0.5, 1), (0.7, -1)):
            q = np.array([land[0], land[1], H + 0.05]) + dr * (0.9 + (L_ - 0.9) * t_)
            iops.append(("add", Cone(q, q + _n(dr + sd_ * sg * 0.9) * L_ * 0.3, rf(0.2), rf(0.16)), 0.04))  # feathered branches
    f.apply_ops(iops)
    # icicles hanging from the elbows
    for e in (eR, eL):
        p0 = e + np.array([0, 0.25, -0.3])
        f.apply_ops([("add", Cone(p0, p0 - np.array([0, 0, 1.2]), rf(0.34), rf(0.2)), 0.12)])
    # icicles from the chin
    for x in (-0.25, 0.1, 0.35):
        lip = P((x, -1.15, -1.15))
        f.add(Cone(lip, lip + np.array([0, -0.05, -0.9 - abs(x)]), config.r_feature(0.3), config.r_feature(0.2)), k=0.1)
    # crown of ice spikes jutting back off the scalp
    cops = []
    for i in range(9):  # distinct faceted crystal spikes, longest at the centre
        a = math.pi * (0.1 + 0.8 * i / 8)
        q = P((0.98 * math.cos(a), 0.25 + 0.7 * math.sin(a) * 0.6, 0.95 + 0.25 * math.sin(a)))
        d = _n(np.array([math.cos(a) * 0.7, 0.0, 1.0]) + (-hf) * 0.55)
        ln = (1.6 + 1.6 * math.sin(a) ** 2) * rng.uniform(0.9, 1.1)
        shard(cops, q - d * 0.25, d, ln, config.r_feature(0.42 if i % 2 else 0.5), tf=0.4)
    for sx in (-1, 1):  # crystal points capping the horns, and a spur on each
        shard(cops, P((sx * 1.12, 0.55, 1.75)), _n(sd * sx * 0.25 + (-hf) * 0.75 + hu * 0.5), 1.2, config.r_feature(0.3), tf=0.5)
        shard(cops, P((sx * 1.0, 0.05, 1.5)), _n(sd * sx * 0.8 + hu * 0.7), 0.8, config.r_feature(0.26), tf=0.55)
    f.apply_ops(cops)
    # ---- wings, spread
    for sx in (-1, 1):
        sh = chest + np.array([sx * 0.9, 1.1, 1.0])
        bones, mem = _wing(sx, sh, pelvis + np.array([sx * 1.1, 0.8, 0.3]), skin)
        f.apply_ops(mem + bones)
    # ---- frosted wing edges: rime beads along the free edges, icicles hanging from the lower edges and
    # the lowest finger tips (edges found by probing the field outward from the wrist / elbow)
    nb = Noise3(0.2, seed + 9)
    for sx in (-1, 1):
        sh = chest + np.array([sx * 0.9, 1.1, 1.0])
        z = lambda x, y, zz: sh + np.array([sx * x, y, zz])  # noqa: E731  (as imp._wing)
        el, wr = z(2.2, 1.9, 2.3), z(4.0, 1.5, 4.7)
        tips = [z(5.7, -0.7, 8.2), z(7.8, 1.2, 7.2), z(8.5, 3.5, 4.6), z(6.9, 5.0, 1.1)]
        hip_a = pelvis + np.array([sx * 1.1, 0.8, 0.3])
        wn = _n(np.cross(tips[0] - wr, tips[3] - wr))
        offs = np.linspace(-1.0, 1.0, 21)

        def probe(p0, p1):
            last = None
            for t_ in np.arange(0.1, 1.4, 0.025):
                pts = (p0 + (p1 - p0) * t_)[None, :] + offs[:, None] * wn
                vals = f.sample(pts)
                jm = int(np.argmin(vals))
                if vals[jm] < -0.12:
                    last = pts[jm]
                elif last is not None:
                    break
            return last
        wops, lower = [], []
        for i_ in range(3):
            for t_ in (0.2, 0.4, 0.6, 0.8):
                e_ = probe(wr, tips[i_] + (tips[i_ + 1] - tips[i_]) * t_)
                if e_ is not None:
                    wops.append(("add", Displace(Sphere(e_, rf(0.26)), lambda X, Y, Z_: 0.08 * nb(X, Y, Z_), 0.08), 0.06))
                    if i_ == 2 and t_ > 0.5:
                        lower.append(e_)
        for t_ in (0.15, 0.38, 0.62):
            e_ = probe(el, tips[3] + (hip_a - tips[3]) * t_)
            if e_ is not None:
                wops.append(("add", Displace(Sphere(e_, rf(0.26)), lambda X, Y, Z_: 0.08 * nb(X, Y, Z_), 0.08), 0.06))
                lower.append(e_)
        ri, ro = config.fdm_pick(0.46, 0.62), config.fdm_pick(0.3, 0.5)
        for j_, e_ in enumerate(lower):  # tapering icicles of varied length
            ln = (0.8, 1.5, 1.1, 1.8, 0.9)[j_ % 5]
            wops.append(("add", Cone(e_ + np.array([0, 0, 0.1]), e_ - np.array([0, 0, ln]), ri, ro), 0.06))
        for tp_, ln in zip(tips[2:], (1.2, 1.6)):
            wops.append(("add", Cone(tp_ + np.array([0, 0, -0.1]), tp_ - np.array([0, 0, ln]), ri, ro), 0.06))
        f.apply_ops(wops)
    # ---- ground: shards crusting the boulder, snow drifts, scattered crystals, pebbles
    gops = []
    for c, d, ln in (((-3.6, 2.8, H + 2.4), (-0.6, 0.4, 1.0), 2.6), ((-4.4, 1.6, H + 1.6), (-1.0, -0.2, 0.7), 2.0),
                     ((3.8, -2.6, H + 1.4), (0.8, -0.6, 0.8), 1.8), ((-1.0, 4.2, H + 1.8), (-0.2, 1.0, 0.8), 2.2),
                     ((4.6, 1.8, H + 1.0), (1.0, 0.3, 0.6), 1.6)):
        shard(gops, np.asarray(c, float), d, ln * 1.7, config.r_feature(0.6))
    wd = _n(np.array([1.0, 0.6, 0.0]))  # the wind blows towards +x +y
    yaw = math.degrees(math.atan2(wd[1], wd[0]))
    rip = lambda X, Y, Z_: 0.05 * np.sin(2 * math.pi * (X * wd[0] + Y * wd[1]) / 0.65)  # noqa: E731  ripples across the wind
    for cx, cy, sc_ in ((-7.0, -4.4, 1.0), (6.8, 5.2, 0.85), (-6.2, 6.4, 0.9), (1.8, -8.8, 0.7)):  # crescent drifts
        c = np.array([cx, cy, H])
        gops.append(("add", Displace(Ellipsoid(c, np.array([1.9, 2.5, 0.85]) * sc_, rot_matrix(0, 0, yaw)), rip, 0.05), 0.2))
        gops.append(("sub", Ellipsoid(c + wd * 1.55 * sc_ + np.array([0, 0, 0.4 * sc_]), np.array([1.4, 1.95, 0.95]) * sc_, rot_matrix(0, 0, yaw)), 0.25))  # the lee scoop
    for c in ((8.4, -3.0), (-9.0, 0.2), (1.6, 9.4), (-3.0, -9.4)):
        a = rng.uniform(0, 6.28)
        shard(gops, np.array([c[0], c[1], H - 0.1]), (math.cos(a) * 0.5, math.sin(a) * 0.5, 1.0), 2.2, config.r_feature(0.45))
    for c, r in (((7.8, -5.2), 0.7), ((-8.6, 1.4), 0.6), ((2.4, 9.2), 0.65)):
        gops.append(("add", Displace(Ellipsoid((c[0], c[1], H + 0.15), (r * 1.25, r, r * 0.8)), rock, 0.3), 0.15))
    f.apply_ops(gops)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hc + np.array([0, 0.3, 0]), (0, 0, 1))
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + f.to_manifold()


def measure_height(m):
    """Top of the head (through the ice crown) above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ice_mephit.py",
#  "items": [
#   {"id": "detail:ice_mephit", "name": "Ice Mephit", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/ice_mephit.jpg", "hp": 21, "armor_class": 11, "challenge": 0.5, "stat_block": "Ice Mephit (SRD 5.1)", "engraved": "HP 21",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["cold", "slashing"],
#     "environment": ["arctic", "mountain", "plane-of-air", "plane-of-water"],
#     "features": ["claws", "frost burst", "horns", "ice crown", "icicles", "open jaw", "wings"],
#     "gear": ["ice boulder"],
#     "immunity": ["cold", "poison"],
#     "pose": ["standing on a boulder, wings spread, hurling an ice shard"],
#     "race": ["mephit"],
#     "role": ["trickster"],
#     "vulnerability": ["bludgeoning", "fire"],
#     "weapons": ["frost breath", "ice shard"]}}
#  ]}
# ///
