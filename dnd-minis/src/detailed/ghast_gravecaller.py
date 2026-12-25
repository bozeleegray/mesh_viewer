"""Ghast Gravecaller, Medium, 25 mm base: a gaunt, pot-bellied ghast-priest in a rotting burial shroud, calling the
dead out of the ground. Its right fist holds a staff of fused bone, topped with a horned skull and a crook from
which a grave bell hangs; its left hand is held out palm up with a lick of grave-fire on it, and below that hand a
corpse is hauling itself out of its grave.

Body: the swept-section anatomy of the Ghoul (`ghoul._Seg`, `_hand`, `_foot`, `_head`) on an upright, stooped
skeleton: standing ribs over a swollen belly, a knobbly spine, wasted limbs, a jaw hanging open on needle teeth
with a long tongue lolling out of it. The left hand is the right-hand kit reflected (`_Mirror`), so the thumbs
are on the correct sides. Dress: a torn shroud hanging from a rolled cowl on the shoulders to the calves, a rope
belt with a front rag, and a skull on the hip.

Base (earth): a burst grave with clods heaped round it and the risen corpse (skull, shoulders, one arm reaching up,
one hand clawing at the edge), a leaning headstone behind, a long bone.

No SRD stat block: the base carries the name only.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Prim, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.ghoul import _bend_out, _chain, _flap, _foot, _frame, _hand, _head, _headstone_sdf, _Seg
from detailed.imp import _flame_ops, _n, _perp
from detailed.kobold import catmull
from detailed.parts import bone_ops, skull_ops
from detailed.undead import Tube

META = {"name": "Ghast Gravecaller", "diam": 25.0, "size": "M", "height": 22.0, "color": (150, 156, 128)}
TAGS = {"category": "monster", "race": "ghast", "creature_type": "undead", "role": "caster",
        "weapons": ["bone staff", "claws", "bite"], "gear": ["grave bell", "shroud", "rope", "skull", "headstone"],
        "armor": "none", "features": ["bloated belly", "long tongue", "pointed ears", "open mouth", "claws", "rot",
                                      "grave-fire", "rising corpse"],
        "pose": "casting, staff planted"}
HEAD_TOP = None


class _Mirror(Prim):
    """A primitive reflected in the plane x = 0."""

    def __init__(self, p):
        self.p = p

    def bbox(self):
        lo, hi = self.p.bbox()
        return np.array([-hi[0], lo[1], lo[2]]), np.array([-lo[0], hi[1], hi[2]])

    def __call__(self, X, Y, Z):
        return self.p(-X, Y, Z)


def _sturdy(ops, rmin):
    """Blunt the needle tips of the shared kit's talons: no cone end thinner than rmin."""
    for _op, p, _k in ops:
        if isinstance(p, Cone):
            p.ra, p.rb = max(p.ra, rmin), max(p.rb, rmin)


def _left_hand(ops, wrist, fwd, palm_n, **kw):
    """`_hand` models a right hand; build it at the mirrored place and reflect it."""
    m = np.array([-1.0, 1.0, 1.0])
    o = OpList()
    _hand(o, np.asarray(wrist, float) * m, np.asarray(fwd, float) * m, np.asarray(palm_n, float) * m, **kw)
    _sturdy(o.ops, config.fdm_pick(0.26, 0.5))
    ops.ops += [(op, _Mirror(p), k) for op, p, k in o.ops]


def _arm(ops, s0, e, w, skin, lat_ref, s=1.0):
    """Wasted arm from shoulder s0 over elbow e to wrist w (section profiles as on the Ghoul)."""
    ad, fd = _n(e - s0), _n(w - e)
    out = _bend_out(s0, e, w)
    sc = lambda rows: [(t, a * s, b * s, o * s) for t, a, b, o in rows]  # noqa: E731
    ops.add(Displace(_Seg(s0, e, -out, sc([(0.0, 0.62, 0.62, 0.0), (0.2, 0.56, 0.56, 0.0), (0.48, 0.45, 0.48, 0.04),
                                           (0.82, 0.36, 0.38, 0.0), (1.0, 0.45, 0.36, -0.04)])), skin, 0.05), 0.25)
    lat = _perp(lat_ref, ad)
    ops.add(Ellipsoid(s0 + ad * 0.55 * s + lat * 0.2 * s, np.array([0.55, 0.45, 0.95]) * s, _frame(ad, lat)), 0.3)
    ops.add(Displace(_Seg(e, w, -out, sc([(0.0, 0.45, 0.42, 0.0), (0.2, 0.54, 0.47, 0.06), (0.5, 0.42, 0.38, 0.02),
                                          (0.85, 0.34, 0.31, 0.0), (1.0, 0.36, 0.31, 0.0)])), skin, 0.05), 0.2)
    oc = _perp(out, fd)
    ops.add(Ellipsoid(e + oc * 0.3 * s, np.array([0.24, 0.22, 0.36]) * s, _frame(_n(fd - ad), oc)), 0.1)
    ops.add(Cone(e + oc * 0.3 * s + fd * 0.4, w + oc * 0.22 * s - fd * 0.25, config.fdm_pick(0.14, 0.42),
                 config.fdm_pick(0.13, 0.4)), 0.12)


def build(seed=1132):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    T = H
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 30.0), config.vox(fp(0.087, 0.093)))
    n1, n2, n3 = Noise3(0.32, seed + 1), Noise3(1.4, seed + 2), Noise3(0.16, seed + 3)

    def skin(X, Y, Z):
        return 0.025 * n3(X, Y, Z) + 0.03 * n1(X, Y, Z)

    def soil(X, Y, Z):
        return 0.12 * n2(X, Y, Z) + 0.05 * n3(X, Y, Z)

    V = lambda x, y, z: np.array([x, y, T + z], float)  # noqa: E731

    # --------------------------------------------------------------- headstone behind
    hsR = rot_matrix(-9, 7, -16)
    hc0 = V(-4.8, 7.2, -0.6)
    ops = OpList()
    ops.add(Displace(_headstone_sdf(hc0, hsR, 2.4, 0.65, 4.8), lambda X, Y, Z: 0.05 * n2(X, Y, Z), 0.05), 0.0)
    ops.add(Displace(Ellipsoid(V(-4.6, 7.0, -0.2), (3.6, 2.0, 0.9)), soil, 0.18), 0.5)
    f.apply_ops(ops.ops)
    Ph = lambda q: hc0 + hsR @ np.asarray(q, float)  # noqa: E731
    f.sub(Sphere(Ph((-2.3, 0, 6.8)), 1.0), k=0.4)
    for sg in (-1, 1):  # sunken panel on both faces, a raised cross in each
        f.sub(Box(Ph((0, sg * 0.68, 4.4)), (1.6, 0.17, 2.4), 0.2, hsR), k=0.08)
        rc = fp(0.18, 0.32)
        f.add(Cone(Ph((0, sg * 0.5, 2.8)), Ph((0, sg * 0.5, 6.2)), rc), k=0.05)
        f.add(Cone(Ph((-0.9, sg * 0.5, 5.2)), Ph((0.9, sg * 0.5, 5.2)), rc), k=0.05)

    # --------------------------------------------------------------- trunk
    P0, P1, P2, P3, P4 = V(0, 2.4, 11.0), V(0, 2.1, 13.1), V(0, 1.3, 15.4), V(0, 0.0, 17.3), V(0, -1.2, 18.2)
    xa = np.array([1.0, 0, 0])
    u = _n(P3 - P1)
    b = _n(np.cross(xa, u))
    M = np.stack([xa, b, u], 1)
    uP = _n(P1 - P0)
    bP = _n(np.cross(xa, uP))
    MP = np.stack([xa, bP, uP], 1)
    ops = OpList()
    rib_c = 0.5 * (P2 + P3) + b * 0.45
    ops.add(Displace(Ellipsoid(rib_c, (2.2, 1.6, 2.3), M), skin, 0.07), 0.0)
    ops.add(Displace(Ellipsoid(P1 + b * 0.1, (1.5, 1.1, 1.6), M), skin, 0.07), 0.6)
    ops.add(Displace(Ellipsoid(P0 + bP * 0.2, (1.85, 1.35, 1.2), MP), skin, 0.07), 0.6)
    belly = P1 + np.array([0, -1.15, -0.35])
    ops.add(Displace(Ellipsoid(belly, (1.95, 1.75, 1.8)), skin, 0.07), 0.5)  # swollen, sagging belly
    for sx in (-1, 1):
        ops.add(Ellipsoid(P0 + xa * sx * 0.85 - bP * 0.45 - uP * 0.3, (0.85, 0.7, 0.9), MP), 0.4)
        ops.add(Ellipsoid(P3 - b * 0.8 + xa * sx * 1.2 - u * 0.5, (0.9, 0.4, 1.1), M @ rot_matrix(0, sx * 12, 0)), 0.35)
    f.apply_ops(ops.ops)
    f.sub(Sphere(belly + np.array([0, -1.8, 0.15]), 0.2), k=0.12)  # navel
    ops = OpList()
    rr = fp(0.29, 0.45)
    for z in (1.3, 0.72, 0.14, -0.44):
        s_ = math.sqrt(1 - (z / 2.3) ** 2)
        for sx in (-1, 1):
            pts = []
            for phi in np.linspace(-50, 64, 12):
                ph = math.radians(phi)
                pts.append(rib_c + M @ np.array([sx * 2.24 * s_ * math.cos(ph), 1.63 * s_ * math.sin(ph),
                                                 z - 0.45 * (phi + 50) / 114]))
            ops.add(Tube(pts, np.linspace(rr, rr * 0.85, 12)), 0.18)
    st0, st1 = rib_c + M @ np.array([0, 1.57, 1.3]), rib_c + M @ np.array([0, 1.55, -0.7])
    ops.add(Cone(st0, st1, fp(0.27, 0.4)), 0.2)
    sh = {}
    for sx in (-1, 1):
        sh[sx] = P3 + xa * sx * 2.3 + b * 0.1 + u * 0.1
        ops.add(Cone(st0 + u * 0.1, sh[sx] + b * 0.2 + u * 0.1, fp(0.28, 0.42), 0.32), 0.18)
        ops.add(Ellipsoid(sh[sx] + u * 0.15, (0.55, 0.55, 0.4), M), 0.3)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- legs
    ops = OpList()
    legs = {1: ((2.3, -1.5, 6.4), (2.4, 0.0, 1.35), (2.7, -1.9, 0.45), (0.2, -1.0)),
            -1: ((-2.1, 1.1, 5.9), (-2.4, 4.2, 1.9), (-2.7, 2.6, 0.45), (-0.25, -1.0))}
    for sx, (k_, a_, b_, fw) in legs.items():
        hip = P0 + xa * sx * 1.25 + bP * 0.2 - uP * 0.2
        knee, ankle, ball = V(*k_), V(*a_), V(*b_)
        out = _bend_out(hip, knee, ankle)
        th, sd = _n(knee - hip), _n(ankle - knee)
        rmin = fp(0.32, 0.56)
        ops.add(Displace(_Seg(hip, knee, out, [(0.0, 0.95, 0.95, -0.05), (0.28, 0.82, 0.86, 0.06), (0.62, 0.62, 0.64, 0.04),
                                               (0.9, 0.52, 0.5, 0.0), (1.0, 0.58, 0.5, -0.04)], rmin=rmin), skin, 0.06), 0.35)
        ops.add(Ellipsoid(knee + out * 0.4, (0.36, 0.22, 0.42), _frame(_n(th - sd), out)), 0.12)
        ops.add(Displace(_Seg(knee, ankle, out, [(0.0, 0.56, 0.54, 0.0), (0.15, 0.55, 0.57, -0.08), (0.36, 0.52, 0.66, -0.2),
                                                 (0.62, 0.42, 0.46, -0.08), (0.88, 0.36, 0.36, 0.0), (1.0, 0.38, 0.36, 0.0)],
                                 rmin=rmin), skin, 0.05), 0.25)
        fo = _perp(out, sd)
        ops.add(Cone(knee + sd * 0.8 + fo * 0.42, knee + sd * 4.2 + fo * 0.28, fp(0.16, 0.42), fp(0.13, 0.4)), 0.1)
        _foot(ops, ankle, ball, (fw[0], fw[1], 0), T, -sx)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- shroud: cape, cowl, belt and rag
    cloth = lambda X, Y, Z: 0.03 * n1(X, Y, Z)  # noqa: E731
    ops = OpList()
    ct = fp(1.05, 1.6)
    ctop = P3 - b * 1.1 + np.array([0, 0.75, -0.35])
    ops.add(Displace(_flap(ctop, xa, np.array([0, 1.0, 0]), ctop[2] - (T + 3.0), 2.2, 3.5, ct, fp(0.42, 0.4), 3.0, seed + 5,
                           cup=0.13, lean=0.24, jag=fp(1.0, 0.5)), cloth, 0.03), 0.3)
    cowl = []  # rolled collar over the shoulders, dipping on the breast
    for a in np.linspace(0, 2 * math.pi, 33):
        cowl.append(P3 + u * (0.75 + 0.1 * math.sin(3 * a)) + xa * 2.05 * math.cos(a) + b * (1.5 * math.sin(a) + 0.1)
                    - np.array([0, 0, 0.55 * max(math.sin(a), 0.0)]))
    ops.add(Displace(Tube(cowl, [0.55] * 33), lambda X, Y, Z: 0.08 * n2(X, Y, Z), 0.1), 0.2)
    ops.add(Displace(Ellipsoid(ctop + np.array([0, -0.4, 0.1]), (2.5, 0.8, 0.9)), cloth, 0.03), 0.5)  # gathered under the cowl
    ops.add(Displace(Tube([q - u * 0.55 + (q - P3) * 0.12 for q in cowl], [0.45] * 33),
                     lambda X, Y, Z: 0.08 * n2(X, Y, Z), 0.1), 0.15)
    br = fp(0.3, 0.42)
    belt = [P0 + uP * (0.15 + 0.1 * math.sin(a)) + bP * (0.35 + (1.62 if a < math.pi else 1.25) * math.sin(a)) + xa * 1.98 * math.cos(a)
            for a in np.linspace(0, 2 * math.pi, 29)]
    ops.add(Tube(belt, [br] * 29), 0.08)
    for a, c in zip(belt[:-1], belt[1:]):  # rope lay
        ops.add(Sphere(0.5 * (a + c) + _n(0.5 * (a + c) - P0) * 0.14, br * 0.85), 0.04)
    ftop = P0 + bP * 1.5 + uP * 0.1
    ops.add(Displace(_flap(ftop, xa, np.array([0, -1.0, 0]), ftop[2] - (T + 5.2), 0.95, 1.15, ct, fp(0.19, 0.16), 1.6,
                           seed + 7, cup=0.12, lean=0.08, jag=fp(0.45, 0.2)), cloth, 0.03), 0.3)
    f.apply_ops(ops.ops)
    f.apply_ops(skull_ops(P0 + xa * 2.45 + np.array([0, -1.0, -1.0]), yaw=35.0, pitch=8.0, scale=fp(0.54, 0.66)))  # on the hip

    # --------------------------------------------------------------- arms
    ops = OpList()
    eR, wR = V(-5.4, 1.7, 13.9), V(-5.7, -3.0, 15.2)
    eL, wL = V(5.3, 1.3, 14.4), V(5.5, -3.3, 17.2)
    for sx, e, w in ((-1, eR, wR), (1, eL, wL)):
        _arm(ops, sh[sx], e, w, skin, xa * sx + u * 0.6)
    hf_r, pn_r = _n(np.array([0.1, -1.0, 0.0])), np.array([1.0, 0.1, 0.0])
    _hand(ops, wR, hf_r, pn_r, s=1.1, spread=5.0, curl=58.0, talon=0.6, thumb_curl=40.0)
    _sturdy(ops.ops, fp(0.26, 0.5))
    _left_hand(ops, wL, np.array([0.05, -1.0, 0.25]), np.array([0.0, 0.3, 1.0]), s=1.15, spread=17.0, curl=24.0, talon=1.05)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- staff of fused bone with skull, crook and bell
    grip = wR + hf_r * (1.45 * 1.1 + 0.35) + pn_r * 0.72
    rs = config.r_haft(0.48)
    s0 = np.array([grip[0] - 0.15, grip[1] - 0.25, T - 0.2])
    sax = _n(grip - s0)
    s1 = grip + sax * 7.2
    ops = OpList()
    sp = [s0 + (s1 - s0) * t + np.array([0.12 * math.sin(9 * t), 0.12 * math.cos(7 * t), 0]) for t in np.linspace(0, 1, 24)]
    ops.add(Tube(sp, [rs] * 24), 0.0)
    L = float(np.linalg.norm(s1 - s0))
    for z in np.arange(1.6, L - 0.3, 1.55):  # joints of the fused bones
        q = s0 + sax * z
        if abs(np.linalg.norm(q - grip)) < 1.3:
            continue
        ops.add(Ellipsoid(q, (rs * 1.5, rs * 1.5, fp(0.48, 0.62)), _frame(sax, b)), 0.14)
        a = 2.4 * z
        ops.add(Sphere(q + np.array([math.cos(a), math.sin(a), 0]) * rs * 1.35, fp(0.27, 0.45)), 0.1)
    f.apply_ops(ops.ops)
    kc = s1 + sax * 1.0
    f.apply_ops(skull_ops(kc, yaw=0.0, pitch=6.0, scale=fp(0.76, 0.84)))
    ops = OpList()
    for sx in (-1, 1):  # horns
        hp = catmull([kc + np.array([sx * 0.9, 0.2, 0.7]), kc + np.array([sx * 1.9, 0.4, 1.3]),
                      kc + np.array([sx * 2.2, 0.3, 2.4]), kc + np.array([sx * 1.6, 0.0, 3.3])], 5)
        ops.add(Tube(hp, np.linspace(0.5, fp(0.24, 0.45), len(hp))), 0.1)
    # crook: a rib curving forward and down from under the skull, with the bell on its end
    c0 = s1 - sax * 1.3
    ck = catmull([c0, c0 + np.array([-1.1, -0.5, 0.9]), c0 + np.array([-2.3, -0.9, 0.5]), c0 + np.array([-2.7, -1.0, -0.6])], 6)
    ops.add(Tube(ck, np.linspace(fp(0.42, 0.55), fp(0.36, 0.5), len(ck))), 0.12)
    bt = ck[-1] + np.array([0, 0, -0.9])
    ops.add(Cone(ck[-1], bt, fp(0.3, 0.48)), 0.05)  # cord
    prof = [(0.0, 0.5), (0.35, 0.68), (0.9, 0.78), (1.4, 0.98), (1.75, 1.22)]
    for (z0, r0), (z1, r1) in zip(prof[:-1], prof[1:]):
        ops.add(Cone(bt - np.array([0, 0, z0]), bt - np.array([0, 0, z1]), r0, r1), 0.08)
    bm = bt - np.array([0, 0, 1.75])
    f.apply_ops(ops.ops)
    f.sub(Box(bm - np.array([0, 0, 1.0]), (1.6, 1.6, 0.85)), k=0.05)  # flat mouth
    f.sub(Ellipsoid(bm - np.array([0, 0, 0.1]), (0.62, 0.62, 0.55)), k=0.05)
    f.add(Torus(bm + np.array([0, 0, 0.12]), (0, 0, 1.0), 1.0, fp(0.36, 0.52)), k=0.06)  # lip
    f.add(Cone(bm + np.array([0, 0, 1.0]), bm - np.array([0, 0, 0.35]), fp(0.32, 0.5), fp(0.4, 0.55)), k=0.05)  # clapper

    # --------------------------------------------------------------- grave-fire on the left palm
    pc = wL + _n(np.array([0.05, -1.0, 0.25])) * 1.15 + np.array([0, 0.2, 1.0])
    f.apply_ops([(o, p, max(k, 0.12)) for o, p, k in _flame_ops(pc, 1.05, rng, Noise3(0.5, seed + 9))])

    # --------------------------------------------------------------- neck, head, tongue
    hc = V(0.1, -3.3, 19.9)
    hf = _n(np.array([0.22, -1.0, -0.12]))
    hu = _perp(np.array([0.08, 0, 1.0]), hf)
    ops = OpList()
    ntop = hc - hu * 0.9 - hf * 0.6
    ops.add(Displace(_Seg(P4 - b * 0.2 - u * 0.4, ntop, -b, [(0.0, 0.95, 0.85, 0.0), (0.5, 0.72, 0.7, 0.0), (1.0, 0.72, 0.7, 0.0)]),
                     skin, 0.05), 0.4)
    ops.add(Cone(hc - hu * 1.9, st0 - b * 0.1, 0.55, 0.5), 0.3)
    f.apply_ops(ops.ops)
    hadd, hcut, hdet = _head(hc, hf, hu, skin)
    f.apply_ops(hadd.ops)
    # the ear hollows (cuts 0 and 1) are left out: the ears are too thin for them at this size
    f.apply_ops([("sub", p, k) for _o, p, k in hcut.ops[2:]])
    f.apply_ops(hdet.ops)
    hs = _n(np.cross(hf, hu))
    Q = lambda x, y, z: hc + hs * x + hf * y + hu * z  # noqa: E731
    tg = catmull([Q(0, 0.7, -2.2), Q(0.05, 1.5, -2.3), Q(0.2, 1.75, -3.1), Q(0.5, 1.6, -4.1), Q(0.95, 1.8, -4.8)], 5)
    ops = OpList()
    _chain(ops, tg, fp(0.38, 0.5), fp(0.27, 0.46), k=0.05)
    f.apply_ops(ops.ops)
    global HEAD_TOP
    HEAD_TOP = float(hc[2] + 1.9 - H)

    # --------------------------------------------------------------- the burst grave and the corpse rising from it
    g = V(4.6, -6.0, 0.0)
    ops = OpList()
    for j in range(13):  # clods heaped round the hole
        a = 2 * math.pi * j / 13 + rng.uniform(-0.15, 0.15)
        q = g + np.array([2.9 * math.cos(a), 2.5 * math.sin(a), 0.15])
        r = rng.uniform(0.6, 0.95)
        ops.add(Displace(Ellipsoid(q, (r * 1.2, r, r * 0.8), rot_matrix(*rng.uniform(-30, 30, 3))), soil, 0.15), 0.25)
    ops.add(Displace(Ellipsoid(g + np.array([0, 0, -0.1]), (2.7, 2.3, 0.6)), soil, 0.15), 0.3)
    f.apply_ops(ops.ops)
    ops = OpList()
    cs = g + np.array([0.0, 0.3, 1.9])  # shoulders
    ops.add(Displace(Ellipsoid(cs - np.array([0, 0, 0.9]), (1.35, 0.95, 1.7)), skin, 0.06), 0.15)
    ops.add(Cone(cs + np.array([-1.25, 0, 0.1]), cs + np.array([1.25, 0, 0.2]), 0.45), 0.2)
    ops.add(Cone(cs, cs + np.array([0, -0.45, 1.3]), 0.5, 0.45), 0.2)
    ehi, whi = cs + np.array([2.0, -0.5, 1.9]), cs + np.array([1.5, -0.9, 4.4])
    _arm(ops, cs + np.array([1.25, 0, 0.2]), ehi, whi, skin, xa, s=0.85)  # reaching up to the caller
    _left_hand(ops, whi, np.array([-0.1, -0.1, 1.0]), np.array([-0.3, -1.0, 0.0]), s=0.85, spread=18.0, curl=24.0, talon=0.7)
    elo, wlo = cs + np.array([-2.4, -0.4, 0.5]), cs + np.array([-2.7, -2.2, -0.75])
    _arm(ops, cs + np.array([-1.25, 0, 0.1]), elo, wlo, skin, -xa, s=0.85)  # clawing at the edge
    _hand(ops, wlo, np.array([-0.1, -1.0, -0.3]), np.array([0, 0.25, -1.0]), s=0.85, spread=15.0, curl=24.0, talon=0.6)
    _sturdy(ops.ops, fp(0.26, 0.5))
    f.apply_ops(ops.ops)
    f.apply_ops(skull_ops(cs + np.array([0, -0.75, 2.1]), yaw=-8.0, pitch=-16.0, scale=0.68, jaw=True))
    ops = OpList()
    ops.ops += bone_ops(V(-7.6, -0.6, 0.4), V(-8.6, 3.6, 0.4), r=0.48, knob=0.75)
    ops.ops += skull_ops(V(-1.8, -8.4, 1.0), yaw=-20.0, pitch=10.0, roll=14.0, scale=fp(0.7, 0.8))
    for c, r in (((-6.6, -7.0), 0.55), ((7.8, 3.2), 0.65), ((5.6, 6.8), 0.8), ((-9.2, -2.6), 0.5), ((8.6, 1.6), 0.4)):
        ops.add(Displace(Ellipsoid(V(c[0], c[1], 0.1), (r * 1.2, r, r * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))),
                         soil, 0.1), 0.15)
    f.apply_ops(ops.ops)

    f.d -= fp(0.035, 0.06)  # grow the skin a little: margin for the thinnest edges
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    fig = f.to_manifold()
    base, _ = textured_base(D, "earth", seed=seed)
    return base + fig


def measure_height(m):
    """Top of the head above the base top (staff excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ghast_gravecaller.py",
#  "items": [
#   {"id": "detail:ghast_gravecaller", "name": "Ghast Gravecaller", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/ghast_gravecaller.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["abyss", "arctic", "caves", "desert", "forest", "grassland", "hills", "mountain", "ruins", "sewer", "shadowfell", "swamp", "temple", "tomb", "underdark", "urban"],
#     "features": ["bloated belly", "claws", "grave-fire", "long tongue", "open mouth", "pointed ears", "rising corpse", "rot"],
#     "gear": ["grave bell", "headstone", "rope", "shroud", "skull"],
#     "pose": ["casting, staff planted"],
#     "race": ["ghast"],
#     "role": ["caster"],
#     "weapons": ["bite", "bone staff", "claws"]}}
#  ]}
# ///
