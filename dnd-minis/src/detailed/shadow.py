"""Shadow (new monster), Medium, 25 mm base: an undead silhouette of living darkness peeling up off
a crypt floor, gaunt and stooped, reaching forward with long clawed hands to drain the strength of
the living. Printed solid, darkness is told as form: a featureless smoky body whose edges fray into
drifting wisps, and its own flat shadow still lying on the floor behind it, which it rises out of.

Body: a gaunt, elongated humanoid (Gnoll lean-arm kit, `gnoll.lean_arm_ops`, `raised_claw_hand`)
with a narrow hunched trunk, the head thrust forward on a long neck; arms too long, both reaching
forward, the left higher, fingers splayed and hooked. A smooth, faceless head with two hollow eye
sockets and a pale ember point in each. Below the waist the body has no legs: it thins and twists
down into three smoke tendrils that run back along the floor and merge into the flat cast shadow.

Surface: a low, soft smoke noise over the whole body (fBm displacement), and wisps peeling off the
shoulders, elbows, the back of the head and the trailing edge of the arms, each a thin curling
tube drifting back and up.

Floor (flagstone, a crypt): the cast shadow, a raised flat silhouette of a man lying on the stones
behind, joined to the tendrils at its feet; a guttered candle stub with a drip of wax, a fallen
silver holy symbol, and a scatter of bone fragments.

Engraved HP 16 (SRD 5.1 Shadow).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.gnoll import lean_arm_ops, raised_claw_hand
from detailed.imp import _Cyl
from detailed.parts import bone_ops

META = {"name": "Shadow", "diam": 25.0, "size": "M", "height": 26.0, "color": (96, 98, 108)}
TAGS = {"category": "monster", "race": "shadow", "creature_type": "undead", "role": "drainer",
        "weapons": ["claws"], "gear": ["candle", "holy symbol", "bones"], "armor": "none",
        "features": ["smoke", "wisps", "eye embers", "cast shadow", "faceless", "claws"],
        "pose": "rising, reaching"}
HEAD_TOP = None


def _tube(ops, pts, r0, r1, k=0.3):
    pts = [np.asarray(p, float) for p in pts]
    n = len(pts) - 1
    for i in range(n):
        ops.append(("add", Cone(pts[i], pts[i + 1], r0 + (r1 - r0) * i / n, r0 + (r1 - r0) * (i + 1) / n), k))


def _curve(p0, p1, p2, n=10):
    p0, p1, p2 = (np.asarray(p, float) for p in (p0, p1, p2))
    return [(1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t * t * p2 for t in np.linspace(0, 1, n)]


def _ribbon(f, p0, d, up, L, sign=1.0, w0=0.95, n=26, curl=1.0, twist=0.6):
    """A flat smoke ribbon peeling off at p0: it drifts along d, then rolls up at its tip like a
    scroll (turning about the axis across d and up). Built as a chain of flattened ellipsoids,
    wide across the curl axis, a printable sheet thick."""
    d, up = _n(d), _n(up)
    ax = _n(np.cross(d, up) + 1e-6)
    th = config.fdm_pick(0.34, 0.76)
    wmin = config.fdm_pick(0.34, 0.76)
    head, p = d.copy(), np.asarray(p0, float)
    ds = L / n
    for i in range(n):
        t = i / (n - 1)
        a = sign * ds * curl * (0.2 + 3.2 * t ** 2)  # curvature rises toward the tip
        c, sn = math.cos(a), math.sin(a)
        head = _n(head * c + np.cross(ax, head) * sn + ax * np.dot(ax, head) * (1 - c))
        q = p + head * ds
        tw = twist * t
        wdir = _n(ax * math.cos(tw) + np.cross(head, ax) * math.sin(tw))
        ndir = _n(np.cross(head, wdir))
        M = np.stack([wdir, ndir, head], 1)
        w = max(wmin, w0 * (1 - t) ** 0.5 + 0.32 * t)
        f.add(Ellipsoid((p + q) / 2, (w, th, ds * 0.9 + th), M), k=0.12)
        p = q


def _flat(ops, a, b, w, zc, hz=3.0, k=0.3):
    """A flat, vertical-walled segment of the cast shadow from a to b (XY), half-width w."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    yaw = math.degrees(math.atan2(b[1] - a[1], b[0] - a[0]))
    ops.append(("add", Ellipsoid(((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, zc), (L / 2 + w * 0.5, w, hz), rot_matrix(0, 0, yaw)), k))


def build(seed=16):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.1, 0.105))
    rh = config.r_haft
    Z = lambda z: H + z  # noqa: E731
    ops, det = [], []
    # ---- gaunt hunched trunk, leaning forward, pinched in at a narrow waist
    ops += [("add", Ellipsoid((0, 1.4, Z(12.8)), (1.5, 1.3, 2.2), rot_matrix(20, 0, 0)), 0.0),  # narrow waist
            ("add", Ellipsoid((0, 0.0, Z(16.6)), (2.8, 2.0, 2.8), rot_matrix(30, 0, 0)), 1.1),  # chest
            ("add", Ellipsoid((0, 1.0, Z(18.2)), (2.9, 1.9, 2.1), rot_matrix(35, 0, 0)), 1.1),  # hunched back
            ("add", Cone((0, -0.8, Z(18.6)), (0, -3.8, Z(20.8)), 1.3, 1.0), 0.8)]  # long neck, thrust forward
    for sx in (-1, 1):
        ops.append(("add", Sphere((sx * 3.1, -0.4, Z(18.6)), 1.1), 0.7))  # bony shoulders
        ops.append(("add", Ellipsoid((sx * 1.6, -1.3, Z(15.0)), (0.7, 0.6, 1.6), rot_matrix(25, 0, sx * 8)), 0.6))  # ribs
        # sharp shoulder blades jutting from the hunched back
        ops.append(("add", Ellipsoid((sx * 1.55, 2.45, Z(17.9)), (1.05, 0.42, 1.35), rot_matrix(40, 0, sx * -18)), 0.35))
    # ---- faceless head: a smooth skull-like ovoid, eye sockets and embers added after the noise
    hc = np.array([0.0, -5.0, Z(21.6)])
    hR = rot_matrix(-15, 0, 6)
    ops.append(("add", Ellipsoid(hc, (1.75, 2.1, 2.25), hR), 0.6))
    ops.append(("add", Ellipsoid(hc + hR @ np.array([0, -1.2, -1.3]), (1.2, 1.1, 1.1), hR), 0.6))  # jaw mass
    # ---- arms: too long, both reaching forward, the left higher
    arms = {-1: [(-3.1, -0.4, Z(18.6)), (-5.0, -2.8, Z(15.4)), (-4.8, -6.2, Z(14.8))],
            1: [(3.1, -0.4, Z(18.6)), (5.0, -3.0, Z(17.6)), (4.2, -6.4, Z(19.0))]}
    claws = []
    for sx, J in arms.items():
        J = [np.array(j, float) for j in J]
        ops += lean_arm_ops(J, s=0.66)
        arms[sx] = J
        fa = _n(J[2] - J[1])
        hb, cl = raised_claw_hand(J[2] + fa * 0.8, fa, (-0.2 * sx, -0.2, -1.0), s=config.fdm_pick(1.15, 1.4),
                                  spread=1.6, flen=config.fdm_pick(1.3, 1.0))
        det += hb
        claws += cl
    # ---- no legs: below the waist a twisting smoke column that thins and frays, at about mid-height,
    # into five tendrils pouring back along the floor into the cast shadow
    ccol = lambda z: np.array([0.0, 1.5 + 0.2 * (12.0 - z), Z(z)])  # noqa: E731
    for z in np.linspace(11.6, 6.2, 10):
        t = (11.6 - z) / 5.4
        ops.append(("add", Ellipsoid(ccol(z), (1.45 - 0.35 * t, 1.0 - 0.15 * t, 0.9), rot_matrix(0, 0, 25 + 95 * t)), 0.7))
    tendril_ends = []
    for j, (dx, dy, r0, r1, zs) in enumerate(((-1.7, 4.2, 1.05, 0.75, 8.6), (0.3, 5.4, 1.1, 0.8, 9.2), (1.9, 4.1, 1.0, 0.75, 8.2),
                                               (-0.9, 2.8, 0.8, 0.6, 6.6), (1.0, 3.0, 0.8, 0.6, 7.0))):
        pts = []
        a0 = 2 * math.pi * j / 5
        c0 = ccol(zs)
        for t in np.linspace(0, 1, 16):
            a = a0 + 2.0 * t
            rr = 0.8 * (1 - t) + 0.25
            z = c0[2] + (Z(0.6) - c0[2]) * min(1.0, t * 1.3)
            pts.append(np.array([rr * math.cos(a) + dx * t * t, c0[1] + rr * math.sin(a) + (dy - c0[1] + 1.5) * t * t, z]))
        _tube(ops, pts, r0, rh(r1 * config.fdm_pick(1.0, 1.15)), k=0.35)
        tendril_ends.append(pts[-1])
    f = field_from_ops(ops, h, pad=2.4)
    # ---- smoke surface: soft fBm over the whole body
    X, Y, Zg = f.grid()
    n1, n2 = Noise3(1.6, seed), Noise3(0.7, seed + 1)
    amp = config.fdm_pick(0.2, 0.26)
    band = np.abs(f.d) < 1.2
    f.d[band] = (f.d[band] + amp * (np.broadcast_to(n1(X, Y, Zg), f.d.shape)[band]
                                    + 0.45 * np.broadcast_to(n2(X, Y, Zg), f.d.shape)[band])).astype(np.float32)
    for op, p, k in det + claws:
        f.apply(p, op, k)
    # spine ridge down the hunched back: a row of vertebra knobs set on the surface
    for z in np.linspace(19.4, 12.6, 16):
        sp = f.surface_point((0, -0.5, Z(z)), (0, 1.0, 0.15))
        if sp is not None:
            f.add(Ellipsoid(sp - np.array([0, 0.14, 0]), (0.34, 0.36, 0.24)), k=0.3)
    # deep eye sockets with a larger ember set into the back wall of each
    for sx in (-1, 1):
        e = hc + hR @ np.array([sx * 0.75, -1.9, 0.35])
        f.sub(Ellipsoid(e, (0.72, 0.78, 0.56), hR @ rot_matrix(0, sx * 18, 0)), k=0.25)
        f.sub(Ellipsoid(e + hR @ np.array([0, 0.6, 0]), (0.5, 0.65, 0.42), hR @ rot_matrix(0, sx * 18, 0)), k=0.15)
        f.add(Sphere(e + hR @ np.array([0, 0.95, 0]), config.fdm_pick(0.31, 0.42)), k=0.1)
    # ---- smoke ribbons spiralling down the column, flat on it, lifting free at their lower ends
    for j in range(2):
        a0 = math.pi * j
        pts = []
        for t in np.linspace(0, 1, 40):
            z = 13.4 - 7.6 * t
            a = a0 + 3.4 * t
            c = ccol(z)
            rr = (1.45 - 0.35 * min(1, max(0, (11.6 - z) / 5.4))) * 0.85 + 0.15 + 0.9 * t ** 3
            pts.append(c + np.array([rr * math.cos(a), rr * math.sin(a) * 0.8, 0]))
        th = config.fdm_pick(0.32, 0.74)
        for q0, q1 in zip(pts[:-1], pts[1:]):
            tg = _n(q1 - q0)
            mid = (q0 + q1) / 2
            rad = mid - ccol(mid[2] - H)
            rad[2] = 0
            nr = _n(rad)
            wd = _n(np.cross(tg, nr))
            f.add(Ellipsoid(mid, (config.fdm_pick(0.62, 0.7), th, np.linalg.norm(q1 - q0) * 0.6 + th),
                            np.stack([wd, nr, tg], 1)), k=0.15)
    # ---- wisps: a few flat ribbons peeling off the trailing edges and rolling up as they drift back
    for sx in (-1, 1):
        S, E, W = arms[sx]
        _ribbon(f, S + (sx * 0.5, 1.2, -0.4), (sx * 0.55, 1.0, 0.05), (0, 0, 1), 4.8, sign=-1.0, w0=1.2, curl=0.4, twist=sx * 0.9)
        _ribbon(f, E + (sx * 0.2, 0.6, -0.5), (sx * 0.3, 1.0, -0.05), (0, 0, 1), 4.0, sign=-1.0, w0=1.0, curl=0.4, twist=-sx * 0.7)
    _ribbon(f, (0, 2.5, Z(14.6)), (0.25, 1.0, 0.0), (0, 0, 1), 5.0, sign=-1.0, w0=1.25, curl=0.38, twist=0.8)
    Zc = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zc, f.d.shape)).astype(np.float32)
    top = f.surface_point(hc, (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- the cast shadow: a flat, sharp-edged plate in the outline of the creature lying behind it
    # on a smoothed patch of floor (stone joints filled), feet at the tendrils, arms reaching back
    T = H + 0.1
    sops = []
    _flat(sops, (0, 4.0), (0, 6.4), 1.25, H)  # legless lower body
    sops.append(("add", Ellipsoid((0, 7.0, H), (2.2, 1.25, 3.0)), 0.5))  # chest and shoulders
    _flat(sops, (0, 7.9), (0, 8.5), 0.55, H)  # neck
    sops.append(("add", Ellipsoid((0.2, 9.4, H), (1.2, 1.35, 3.0), rot_matrix(0, 0, 8)), 0.35))  # head
    hands = {}
    for sx, (el, wr) in ((-1, ((-3.2, 7.9), (-4.0, 8.6))), (1, ((3.4, 8.1), (3.9, 9.0)))):
        sh_ = (sx * 1.7, 7.4)
        _flat(sops, sh_, el, 0.55, H)  # upper arm
        _flat(sops, el, wr, 0.45, H)  # forearm
        wr = np.array(wr)
        fwd = _n(np.r_[wr - np.array(el), 0])[:2]
        sops.append(("add", Ellipsoid((wr[0] + fwd[0] * 0.4, wr[1] + fwd[1] * 0.4, H), (0.65, 0.6, 3.0)), 0.25))
        for kf in range(4):  # long splayed claw fingers
            a = math.atan2(fwd[1], fwd[0]) + math.radians((-1.5 + kf) * 22)
            q0 = wr + fwd * 0.6
            q1 = q0 + 1.1 * np.array([math.cos(a), math.sin(a)])
            _flat(sops, q0, q1, config.fdm_pick(0.3, 0.5), H, k=0.12)
        hands[sx] = wr
    sops.append(("add", Ellipsoid((-2.6, 5.2, H), (1.2, 0.9, 3.0)), 0.6))  # a pooled lobe the bone hand reaches out of
    for e in tendril_ends:
        sops.append(("add", Ellipsoid((e[0], e[1], H), (1.1, 1.1, 3.0)), 0.5))
    sf = field_from_ops(sops, config.vox(0.08), pad=0.8)
    Xs, Ys, Zs = (np.broadcast_to(g, sf.d.shape) for g in sf.grid())
    sf.d = np.maximum(sf.d, np.hypot(Xs, Ys) - (R_top - 0.4))  # keep it off the bevel
    sf.d = np.maximum(sf.d, Zs - (H + config.fdm_pick(0.95, 1.1)))  # flat top, sheer edges
    sf.d = np.maximum(sf.d, (H - 0.6) - Zs).astype(np.float32)
    m_shadow = sf.to_manifold()
    gops = []
    # guttered candle stub with a wax drip, just snuffed: a smoke trail bending from the wick toward the shadow
    cc = np.array([-7.4, -5.2, T])
    gops.append(("add", _Cyl(cc + (0, 0, 1.3), np.array([0, 0, 1.0]), 0.85, 1.3, 0.1), 0.0))
    gops.append(("add", Ellipsoid(cc + (0, 0, 0.15), (1.7, 1.5, config.fdm_pick(0.3, 0.55))), 0.3))  # wax pool
    gops.append(("add", Cone(cc + (0.75, -0.2, 2.4), cc + (1.0, -0.3, 0.8), 0.35, 0.45), 0.2))  # drip
    gops.append(("add", Cone(cc + (0, 0, 2.5), cc + (0.1, 0, 3.0), rh(0.25), rh(0.22)), 0.05))  # charred wick
    # fallen holy symbol: a sun disc with rays on a short chain stub
    hs = np.array([6.8, -6.0, T + 0.25])
    gops.append(("add", _Cyl(hs, np.array([0, 0, 1.0]), 1.1, config.fdm_pick(0.25, 0.5), 0.06), 0.0))
    for a in np.linspace(0, 2 * math.pi, 8, endpoint=False):
        gops.append(("add", Cone(hs + 1.0 * np.array([math.cos(a), math.sin(a), 0]), hs + 1.8 * np.array([math.cos(a), math.sin(a), 0]),
                                 config.fdm_pick(0.3, 0.5), config.fdm_pick(0.2, 0.4)), 0.05))
    for i in range(3):
        q = hs + np.array([-2.2 - 0.8 * i, 0.6 + 0.4 * i, 0.0])
        gops.append(("add", Ellipsoid(q, (0.45, config.fdm_pick(0.3, 0.5), config.fdm_pick(0.22, 0.5)), rot_matrix(0, 0, 20 + 40 * i)), 0.02))
    gops += bone_ops((7.6, 5.6, T + 0.35), (9.4, 2.4, T + 0.35), r=0.45, knob=0.75)
    for (x, y, r) in [(-8.8, 3.0, 0.55), (-6.2, 8.6, 0.45), (3.6, -9.6, 0.5)]:
        gops.append(("add", Ellipsoid((x, y, T), (r, max(r * 0.6, config.fdm_pick(0, 0.5)), max(r * 0.5, config.fdm_pick(0, 0.5))), rot_matrix(0, 0, x * 17)), 0.1))
    # a skeletal hand reaching up out of the shadow pool: wrist bones, knuckles, four hooked finger bones
    rb = config.fdm_pick(0.3, 0.62)
    hb = np.array([-2.7, 5.2, H + 0.9])
    wrist = hb + (0.1, 0.2, 1.0)
    gops.append(("add", Cone(hb, wrist, rb * 1.4, rb * 1.2), 0.1))  # radius and ulna
    gops.append(("add", Ellipsoid(wrist + (0, -0.1, 0.35), (0.75, 0.38, 0.45), rot_matrix(-20, 0, 0)), 0.15))  # carpals
    for kf in range(4):
        x0 = -0.55 + 0.37 * kf
        k0 = wrist + (x0, -0.2, 0.7)
        gops.append(("add", Cone(wrist + (x0 * 0.5, 0, 0.3), k0, rb, rb), 0.06))  # metacarpal
        gops.append(("add", Sphere(k0, rb * 1.25), 0.05))  # knuckle
        k1 = k0 + (x0 * 0.25, -0.35, 0.75 - 0.08 * abs(kf - 1.5))
        k2 = k1 + (x0 * 0.1, -0.55, 0.35)
        gops.append(("add", Cone(k0, k1, rb, rb * 0.95), 0.04))
        gops.append(("add", Sphere(k1, rb * 1.12), 0.04))
        gops.append(("add", Cone(k1, k2, rb * 0.95, rb * 0.9), 0.04))
    gops.append(("add", Cone(wrist + (-0.65, -0.1, 0.25), wrist + (-1.15, -0.5, 0.85), rb, rb * 0.9), 0.06))  # thumb
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    # the snuffed candle's smoke, a thin ribbon rising from the wick and bending toward the shadow
    wt = cc + (0.1, 0, 2.95)
    sm = Field(wt + (-1.5, -1.5, -0.5), wt + (5.0, 5.0, 5.5), config.vox(0.08))
    _ribbon(sm, wt, (0.1, 0.05, 1.0), (1.0, 0.8, 0), 5.2, sign=1.0, w0=0.6, curl=0.33, twist=1.6)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_shadow + gf.to_manifold() + sm.to_manifold() + m_body


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shadow.py",
#  "items": [
#   {"id": "detail:shadow", "name": "Shadow", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/shadow.jpg", "hp": 16, "armor_class": 12, "challenge": 0.5, "stat_block": "Shadow (SRD 5.1)", "engraved": "HP 16",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic"],
#     "environment": ["caves", "ruins", "shadowfell", "tomb", "underdark", "urban"],
#     "features": ["cast shadow", "claws", "eye embers", "faceless", "smoke", "wisps"],
#     "gear": ["bones", "candle", "holy symbol"],
#     "immunity": ["necrotic", "poison"],
#     "pose": ["rising, reaching"],
#     "race": ["shadow"],
#     "resistance": ["acid", "bludgeoning", "cold", "fire", "lightning", "piercing", "slashing", "thunder"],
#     "role": ["drainer"],
#     "vulnerability": ["radiant"],
#     "weapons": ["claws"]}}
#  ]}
# ///
