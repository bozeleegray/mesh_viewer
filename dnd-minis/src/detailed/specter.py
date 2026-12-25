"""Specter, Medium, 25 mm base: the hate-filled ghost of a murdered soul rising out of a cracked tomb slab,
its gaunt, hollow-eyed body ending at the waist in a twisting plume of mist, both clawed hands reaching
out to grasp, its hair and the rags of its burial shroud streaming back as though in a cold wind, its mouth
open in a soundless scream.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`), emaciated, with no legs:
below the ribs the body narrows into a spiral plume of mist down into the crack in the slab. The plume's
surface is churned by noise and spiral ripples that fade out up into the body. Spiralling bands of vapour
wrap it, and layered wisps (flat `ribbon_ops`) curl off it, swept up and back. Hands: long, open, grasping
claws (`ghoul._hand`). Face: a skull-like cast, with deep orbits under a sharp brow ridge, jutting
cheekbones over hollow cheeks, a nasal cavity for a nose, a long stretched scream with a dropped chin, and
a few teeth. Hair: swept flat over the skull and streaming back in fine, hard-jointed strands, some
splitting into curling wisps. Shroud: flowing ribbons of burial cloth (`ribbon_ops`, smooth sheets of even
thickness from `membrane.membrane_ops` between their two edges, rippling and twisting, each with an
unevenly torn end) stream back from the shoulders and arms, and rags trail from the waist down into the
mist.

Base (flagstone): a crypt floor with a cracked, upheaved tomb slab. Jagged teeth line both broken edges of
a deep dark fissure. A carved border and rows of rune-like inscription are cut into the larger half. There
is rubble, and a toppled funerary urn on a lathe profile (`urn_ops`) with a band round its foot, spilling a
fan of ashes and a few bone fragments.

Engraved HP 22 (SRD 5.1 Specter).

Conventions: millimetres, Z up, the specter faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, solve_pose, torso_ops
from detailed.membrane import membrane_ops, polyline
from detailed.parts import bezier_tube_ops

META = {"name": "Specter", "diam": 25.0, "size": "M", "height": 25.0, "color": (190, 200, 210)}
TAGS = {"category": "monster", "race": "specter", "creature_type": "undead", "role": "haunter",
        "weapons": ["life drain"], "gear": [], "armor": "none",
        "features": ["incorporeal", "mist tail", "hollow eyes", "floating hair", "shroud"], "pose": "rising from a tomb, reaching"}
HEAD_TOP = None


def ribbon_ops(p0, p1, p2, width, rng, n=10, t=None, hint=(0, 0, 1.0), ragged=True):
    """A flowing, tattered strip of burial cloth along a quadratic Bezier: a smooth sheet of even thickness
    (`membrane.membrane_ops` between its two edges), rippling and twisting gently, narrowing toward a torn
    end with ragged notches."""
    t = config.fdm_pick(0.78, 1.15) if t is None else t
    p0, p1, p2 = (np.asarray(q, float) for q in (p0, p1, p2))
    ts = np.linspace(0, 1, n + 1)
    pts = [(1 - u) ** 2 * p0 + 2 * (1 - u) * u * p1 + u * u * p2 for u in ts]
    ph = rng.uniform(0, 2 * math.pi)
    hv = np.asarray(hint, float)
    A, B = [], []
    for i, u in enumerate(ts):
        zz = _n(pts[min(i + 1, n)] - pts[max(i - 1, 0)])
        xx = _n(np.cross(zz, hv)) if np.linalg.norm(np.cross(zz, hv)) > 1e-3 else _n(np.cross(zz, (1.0, 0, 0)))
        tw = 0.45 * math.sin(ph + 2.5 * u)
        xr = xx * math.cos(tw) + np.cross(zz, xx) * math.sin(tw)
        w = max(width * (1.0 - 0.4 * u) * (0.88 + 0.12 * math.sin(ph + 7.0 * u)), t)
        c = pts[i] + np.cross(zz, xr) * 0.25 * math.sin(ph + 5.0 * u)  # the cloth ripples as it streams
        A.append(c - xr * w)
        B.append(c + xr * w)
    if ragged:  # torn end: the two edges end unevenly, one ripped back short of the other
        sh_ = rng.uniform(0.35, 0.6)
        if rng.uniform() < 0.5:
            A[-1] = A[-2] + (A[-1] - A[-2]) * sh_
        else:
            B[-1] = B[-2] + (B[-1] - B[-2]) * sh_
    return membrane_ops(polyline(A), polyline(B), t, nu=2 * n, nv=1, hint=hv, k=0.04)


def urn_ops(c, axis, L, R0):
    """A funerary urn on a lathe profile (foot, swelling body, waisted neck, flared lip), hollow at the mouth."""
    c, ax = np.asarray(c, float), _n(axis)
    zs = np.array([0.0, 0.12, 0.25, 0.55, 0.8, 0.9, 1.0])
    rs = np.array([0.62, 0.5, 0.85, 1.0, 0.8, 0.78, 0.92]) * R0

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = np.stack([X - c[0], Y - c[1], Z - c[2]], -1)
        zl = d @ ax
        rr = np.sqrt(np.maximum((d * d).sum(-1) - zl * zl, 0.0))
        u = np.clip(zl / L, 0, 1)
        prof = np.interp(u, zs, rs)
        return np.maximum(rr - prof, np.maximum(-zl, zl - L)) * 0.85
    e = L + R0 + 0.5
    return [("add", Func(fn, c - e, c + e), 0.0), ("sub", Ellipsoid(c + ax * (L + 0.35), (R0 * 0.5, R0 * 0.5, 0.5), _fz(ax)), 0.08)]  # a shallow dished mouth


def _fz(z):
    z = _n(z)
    x = _n(np.cross(z, (0.0, 0.0, 1.0)) if abs(z[2]) < 0.9 else np.cross(z, (1.0, 0.0, 0.0)))
    return np.stack([x, np.cross(z, x), z], 1)


def build(seed=1022):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.08, 0.086))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    slab_c = np.array([0.0, 1.0, Z(0.8)])
    crack = np.array([0.3, 1.6, Z(1.4)])
    pose = {"scale": 0.95, "pelvis": (0.2, 0.0, Z(13.0)), "pelvis_rot": (10, 0, 0), "chest_rot": (12, 0, 4),
            "head_rot": (-14, 0, -6), "span_mul": 0.9, "head_scale": 1.0,
            "ankle": {-1: (-1.0, 0.0, Z(4.0)), 1: (1.0, 0.0, Z(4.0))},
            "hand": {-1: (-5.6, -7.0, Z(21.0)), 1: (5.0, -7.4, Z(19.0))},
            "elbow_pole": {-1: (-1.0, 0.5, -0.4), 1: (1.0, 0.5, -0.4)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=-1.0, chest_mul=0.86)
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.78, bare_forearm=True)
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.9)
    ops += hb
    det += hd
    hops = OpList()
    for sx in (-1, 1):
        _hand(hops, J[("wrist", sx)], _n(J[("hand", sx)] - J[("elbow", sx)]), np.array([0, 0.3, -1.0]), s=1.15, spread=34.0, curl=26.0, talon=0.9)
    # ---- mist plume: from the waist spiralling down into the crack in the slab
    pel = J["pelvis"]
    pts = []
    for t in np.linspace(0, 1, 24):
        a = 2 * math.pi * 1.25 * t
        rr = 0.9 * (1 - t) + 0.2
        pts.append(pel * (1 - t) + crack * t + np.array([rr * math.cos(a), rr * math.sin(a), 0]))
    for i in range(len(pts) - 1):
        r0 = 1.7 * (1 - i / 23) + 0.6
        r1 = 1.7 * (1 - (i + 1) / 23) + 0.6
        ops.append(("add", Cone(pts[i], pts[i + 1], r0, r1), 0.6))
    wrng = np.random.default_rng(seed + 2)
    for i in range(1, 21, 2):  # layered wisps of vapour curling off the plume, swept up and back
        tg = _n(pts[i + 1] - pts[i - 1])
        sd = _n(np.cross(tg, (0, 0, 1)))
        ang = 2.1 * i
        d = _n(sd * math.cos(ang) + np.cross(tg, sd) * math.sin(ang) * 0.6 + np.array([0, 0.25, 0.35]))
        r = 1.7 * (1 - i / 23) + 0.6
        a = pts[i] + d * r * 0.55
        ln = 1.6 + 1.6 * (1 - i / 21)
        ops += ribbon_ops(a, a + d * ln * 0.6 + np.array([0, 0.3, 0.5]), a + d * ln + np.cross(d, tg) * 0.8 + np.array([0, 0.9, 1.4]),
                          0.55 + 0.35 * (1 - i / 21), wrng, n=7, hint=tg, ragged=False)
    for t0 in (0.15, 0.45, 0.75):  # bands of vapour spiralling round the plume
        for k_ in range(6):
            u = t0 + 0.04 * k_
            i = int(u * 23)
            if i >= 22:
                break
            a = 2 * math.pi * (1.25 * u + 0.6 * k_ / 6 + t0)
            r = 1.7 * (1 - i / 23) + 0.6
            dv = np.array([math.cos(a), math.sin(a), 0.0])
            ops.append(("add", Ellipsoid(pts[i] + dv * r * 0.85, (0.55, 0.95, 0.38), _fz(np.cross(dv, (0, 0, 1)))), 0.3))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(30.0)), h)
    f.apply_ops(ops)
    # turbulence: the mist plume's surface churned and rippled, smoothly fading out up into the body
    band = np.nonzero(np.abs(f.d) < 0.35)
    Pk = f.lo + f.h * np.stack(band, 1).astype(np.float64)
    zt = pel[2] - 0.5
    mask = np.clip((zt - Pk[:, 2]) / 2.5, 0.0, 1.0)
    nt = Noise3(1.0, seed + 6)
    tw_ = np.arctan2(Pk[:, 1] - crack[1], Pk[:, 0] - crack[0])
    f.d[band] = (f.d[band] + mask * (config.fdm_pick(0.12, 0.09) * nt(Pk[:, 0], Pk[:, 1], Pk[:, 2])
                                     + config.fdm_pick(0.06, 0.04) * np.sin(4.0 * tw_ + 2.2 * Pk[:, 2]))).astype(np.float32)
    for op, p, k in det + hops.ops:
        f.apply(p, op, k)
    hs, Rh = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    # ---- gaunt face: hollow eyes, sunken cheeks, a stretched, gaping scream
    # a skull-like cast: deep, dark orbits under a sharp brow, jutting cheekbones over hollow cheeks, a
    # nasal cavity in place of a nose, and a long, stretched scream dropping the jaw
    f.add(E((0, -1.95, 0.5), (1.25, 0.35, 0.25)), k=0.2)  # brow ridge
    for sx in (-1, 1):
        f.sub(E((sx * 0.6, -2.15, 0.05), (0.52, 0.6, 0.55)), k=0.12)  # deep orbits
        f.sub(Sphere(P((sx * 0.58, -1.75, 0.05)), 0.3 * hs), k=0.08)  # deeper still at the back
        f.add(E((sx * 1.05, -1.75, -0.45), (0.42, 0.42, 0.3)), k=0.15)  # jutting cheekbone
        f.sub(E((sx * 1.0, -1.45, -1.15), (0.42, 0.62, 0.5)), k=0.22)  # hollow cheek
    f.sub(E((0, -2.3, -0.55), (0.22, 0.4, 0.3)), k=0.06)  # nasal cavity
    f.sub(E((0, -2.15, -1.75), (0.45, 0.55, 0.82)), k=0.1)  # long, stretched scream
    f.add(E((0, -1.65, -2.75), (0.75, 0.8, 0.45)), k=0.3)  # dropped chin
    for sx in (-1, 1):
        for j in range(2):
            f.add(Cone(P((sx * (0.18 + 0.2 * j), -2.4, -1.05)), P((sx * (0.17 + 0.2 * j), -2.42, -1.32)), rf(0.27), rf(0.27)), k=0.03)  # teeth
    # ribs on the gaunt chest
    for j in range(4):
        tp = f.surface_point(Pc((0, 0, 0.6 - 0.75 * j)), _n(Rc @ np.array([0, -1.0, 0])), t_max=6.0)
        if tp is not None:
            f.add(Ellipsoid(tp, np.array([2.0, 0.34, 0.34]) * s, Rc), k=0.15)
    # ---- hair floating up and back
    hrng = np.random.default_rng(seed + 4)
    f.add(E((0, 0.55, 0.7), (1.55, 1.75, 1.35)), k=0.25)  # hair swept flat over the skull
    rh0 = config.fdm_pick(0.34, 0.5)
    for j in range(20):  # fine strands streaming back, splitting into wisps that thin to nothing
        a = -1.35 + 2.7 * j / 19 + hrng.uniform(-0.05, 0.05)
        root = P((1.55 * math.sin(a), 0.6 + 0.3 * hrng.uniform(), 1.3 - 0.35 * abs(a)))
        out = _n(root - J["head"])
        ln = 3.2 + hrng.uniform(0, 1.8)
        mid = root + out * 0.7 + np.array([0, 1.4, 0.0])
        end = root + out * 0.9 + np.array([hrng.uniform(-0.8, 0.8) + 0.6 * math.sin(a), ln, -1.6 + hrng.uniform(0, 1.0)])
        hp = bezier_tube_ops(root, mid, end, rh0, rf(0.3), n=10, k=0.15)
        f.apply_ops(hp[:1] + [(op, pr, 0.04) for op, pr, _k in hp[1:]])
        if j % 3 == 0:  # a wisp splitting off and curling away
            q = (root + 2 * mid + end) / 4
            f.apply_ops([(op, pr, 0.04 if i else 0.08) for i, (op, pr, _k) in enumerate(
                bezier_tube_ops(q, q + np.array([hrng.uniform(-0.6, 0.6), 0.8, 0.9]), q + np.array([hrng.uniform(-1.0, 1.0), 1.6, 0.4]),
                                rf(0.3), rf(0.3), n=6, k=0.04))])
    # ---- torn shroud strips drifting up from the shoulders and arms, a ragged hem at the waist
    srng = np.random.default_rng(seed + 8)
    for sx in (-1, 1):  # tattered shroud ribbons streaming back off the shoulders and arms
        for j, t in enumerate((0.15, 0.55, 0.95)):
            a = J[("sh", sx)] + (J[("elbow", sx)] - J[("sh", sx)]) * t + np.array([0, 0.45, 0.1])
            ln = srng.uniform(3.0, 4.5)
            f.apply_ops(ribbon_ops(a, a + np.array([sx * 0.8, ln * 0.5, -0.7]), a + np.array([sx * 1.4, ln, 0.4 + 0.3 * j]),
                                   0.9, srng, n=9, hint=(sx * 0.2, 0, 1.0)))
    for j in range(9):  # ragged hem of the shroud round the waist, its rags trailing down and back into the mist
        a = 2 * math.pi * j / 9 + srng.uniform(-0.15, 0.15)
        d = Rp @ np.array([math.sin(a), -math.cos(a), 0])
        q = pel + Rp @ np.array([0, 0, 1.4]) * s + d * 2.15 * s
        ln = srng.uniform(2.6, 4.2)
        f.apply_ops(ribbon_ops(q, q + d * 0.9 + np.array([0, 0.5, -ln * 0.5]), q + d * 1.3 + np.array([srng.uniform(-0.5, 0.5), 1.4, -ln]),
                               0.95, srng, n=8, hint=d))
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- crypt floor: a cracked, upheaved tomb slab, rubble, a fallen urn
    Rs = rot_matrix(0, 0, 15)
    gops = [("add", Box(slab_c + Rs @ np.array([-2.0, 0, 0]), np.array([2.6, 6.0, 0.9]), 0.2, Rs @ rot_matrix(0, -8, 0)), 0.0),
            ("add", Box(slab_c + Rs @ np.array([2.4, 0, 0.2]), np.array([2.2, 6.0, 0.9]), 0.2, Rs @ rot_matrix(0, 10, 0)), 0.0)]
    S_ = lambda q: slab_c + Rs @ np.asarray(q, float)  # noqa: E731
    # the fissure: jagged teeth along both broken edges, a deep dark split between the halves, and the mist
    # pouring down into it
    for j in range(9):
        y = -5.4 + 1.35 * j
        sg = 1 if j % 2 else -1
        gops.append(("add", Box(S_((0.2 + 0.35 * sg, y, 0.55)), np.array([0.55, 0.42, 0.6]), 0.12, Rs @ rot_matrix(0, 0, 25 * sg)), 0.05))
    gops.append(("sub", Box(S_((0.25, 0, 0.6)), np.array([0.2, 5.6, 1.4]), 0.08, Rs), 0.04))  # the dark split
    # an inscription cut into the larger half: rows of rune-like strokes under a carved border
    for sg in (-1, 1):
        gops.append(("sub", Box(S_((-2.0, sg * 5.2, 0.95)), np.array([1.9, 0.12, 0.12]), 0.06, Rs @ rot_matrix(0, -8, 0)), 0.02))
    irng = np.random.default_rng(seed + 12)
    for row in range(5):
        y = -3.4 + 1.5 * row
        x = -3.4
        while x < -0.9:
            w = irng.uniform(0.18, 0.4)
            ang = irng.choice([0.0, 35.0, -35.0, 90.0])
            gops.append(("sub", Box(S_((x, y, 1.05 - 0.14 * (x + 2.0))), np.array([w, 0.09, 0.14]), 0.04,
                                    Rs @ rot_matrix(0, -8, 0) @ rot_matrix(0, 0, ang)), 0.01))
            x += w * 2 + 0.25
    for _ in range(6):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(7.0, 10.0)
        gops.append(("add", Box((r * math.cos(a), r * math.sin(a), Z(0.3)), np.array([0.7, 0.55, 0.45]) * rng.uniform(0.8, 1.3), 0.15, rot_matrix(0, 0, rng.uniform(0, 90))), 0.05))
    # a toppled funerary urn, its ashes spilled across the floor in a fan with a few bone fragments
    uax = _n(np.array([0.55, -0.8, 0.0]))
    uc = np.array([-8.4, -2.6, Z(1.05)])
    gops += urn_ops(uc, uax, 3.6, 1.15)
    gops.append(("add", Torus(uc + uax * 0.9, uax, 0.95, config.fdm_pick(0.32, 0.5)), 0.05))  # band round the swell of the body
    mouth = uc + uax * 3.6
    ash = np.array([mouth[0], mouth[1], Z(0.0)])
    for j in range(6):
        q = ash + uax * (0.8 + 0.7 * j) + np.cross(uax, (0, 0, 1)) * (0.3 * math.sin(2.0 * j))
        if np.hypot(q[0], q[1]) < R_top - 1.6:
            gops.append(("add", Ellipsoid(q, (0.9 + 0.15 * j, 0.8 + 0.12 * j, 0.35)), 0.35))  # spilled ash
    for q, dv in (((-5.2, -6.0), (0.6, 0.3)), ((-4.4, -5.0), (0.2, 0.7))):
        a = np.array([q[0], q[1], Z(0.4)])
        gops.append(("add", Cone(a, a + np.array([dv[0], dv[1], 0.05]), rf(0.3), rf(0.3)), 0.05))  # bone fragments
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (floating hair excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/specter.py",
#  "items": [
#   {"id": "detail:specter", "name": "Specter", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/specter.jpg", "hp": 22, "armor_class": 12, "challenge": 1.0, "stat_block": "Specter (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic"],
#     "environment": ["ruins", "shadowfell", "tomb", "underdark", "urban"],
#     "features": ["floating hair", "hollow eyes", "incorporeal", "mist tail", "shroud"],
#     "immunity": ["necrotic", "poison"],
#     "pose": ["rising from a tomb, reaching"],
#     "race": ["specter"],
#     "resistance": ["acid", "bludgeoning", "cold", "fire", "lightning", "piercing", "slashing", "thunder"],
#     "role": ["haunter"],
#     "weapons": ["life drain"]}}
#  ]}
# ///
