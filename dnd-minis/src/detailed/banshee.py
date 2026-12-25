"""Banshee, Medium, 25 mm base: the anguished ghost of an elf maiden drifting above a moonlit barrow,
her head thrown back in a deathly wail, both hands clutching at her temples, her long hair and the
torn sleeves of her gown streaming up and out as if in a gale, the gown's ragged skirt trailing down
into a swirling pool of mist among the barrow stones.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`), slender and drawn, no legs.
The gown's bodice over the torso flares into a long skirt of torn panels of flowing cloth (`cloth_ops`:
smooth sheets of even thickness from `membrane.membrane_ops` between their two rippling edges, each with an
unevenly ripped hem) that trail and twist down into a low pool of mist, the only point where she touches
the ground. Hands: long, thin fingers (`ghoul._hand`) clawing at the head. Face: thrown back, gaunt and
elven, with hollow eyes sunk under the brow, high cheekbones over sunken cheeks, long pointed ears, and the
jaw stretched down in the wail. Hair: swept off the skull and streaming up and back in fine, wavy,
hard-jointed strands, some splitting into wisps. Sleeves: wide, torn, flat cloth flaring up from the
elbows. Mist: a low pool churned by noise and swirl, with bands of vapour (cloth sheets) spiralling up
round the skirt's hem.

Base (rocky): a barrow mound, a broken standing stone carved with a triskele, more leaning barrow stones,
and tufts of barrow grass.

Engraved HP 58 (SRD 5.1 Banshee).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, solve_pose, torso_ops
from detailed.membrane import membrane_ops, polyline
from detailed.parts import bezier_tube_ops

META = {"name": "Banshee", "diam": 25.0, "size": "M", "height": 25.0, "color": (200, 206, 214)}
TAGS = {"category": "monster", "race": "banshee", "creature_type": "undead", "role": "haunter",
        "weapons": ["wail", "corrupting touch"], "gear": ["gown"], "armor": "none",
        "features": ["incorporeal", "streaming hair", "torn gown", "wailing", "pointed ears"], "pose": "wailing, hands to head"}
HEAD_TOP = None


def cloth_ops(pts, widths, rng, t=None, hint=(0, 0, 1.0), ragged=True, ripple=0.25):
    """A strip of flowing cloth through the points `pts`: a smooth sheet of even thickness (membrane_ops
    between its two edges), its half-width following `widths`, rippling and twisting gently, ending in an
    unevenly torn hem."""
    t = config.fdm_pick(0.68, 1.1) if t is None else t
    pts = [np.asarray(q, float) for q in pts]
    n = len(pts) - 1
    ph = rng.uniform(0, 2 * math.pi)
    hv = np.asarray(hint, float)
    A, B = [], []
    for i, q in enumerate(pts):
        u = i / n
        zz = _n(pts[min(i + 1, n)] - pts[max(i - 1, 0)])
        xx = _n(np.cross(zz, hv)) if np.linalg.norm(np.cross(zz, hv)) > 1e-3 else _n(np.cross(zz, (1.0, 0, 0)))
        tw = 0.4 * math.sin(ph + 2.2 * u)
        xr = xx * math.cos(tw) + np.cross(zz, xx) * math.sin(tw)
        w = max(float(np.interp(u, np.linspace(0, 1, len(widths)), widths)), t)
        c = q + np.cross(zz, xr) * ripple * math.sin(ph + 6.0 * u)
        A.append(c - xr * w)
        B.append(c + xr * w)
    if ragged:  # the hem torn unevenly: one edge ripped back, a wisp trailing from the other
        sh_ = rng.uniform(0.3, 0.6)
        if rng.uniform() < 0.5:
            A[-1] = A[-2] + (A[-1] - A[-2]) * sh_
        else:
            B[-1] = B[-2] + (B[-1] - B[-2]) * sh_
    return membrane_ops(polyline(A), polyline(B), t, nu=2 * n, nv=1, hint=tuple(hv), k=0.04)


def bez(p0, p1, p2, n):
    p0, p1, p2 = (np.asarray(q, float) for q in (p0, p1, p2))
    return [(1 - u) ** 2 * p0 + 2 * (1 - u) * u * p1 + u * u * p2 for u in np.linspace(0, 1, n + 1)]


def build(seed=1058):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.114)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    mist_c = np.array([0.6, 1.2, Z(0.6)])
    pose = {"scale": 0.92, "pelvis": (0.0, 0.8, Z(13.6)), "pelvis_rot": (-6, 0, 0), "chest_rot": (-14, 0, 6),
            "head_rot": (32, 0, -6), "span_mul": 0.86, "head_scale": 1.0,
            "ankle": {-1: (-1.0, 0.8, Z(5.0)), 1: (1.0, 0.8, Z(5.0))},
            "hand": {-1: (-2.1, -0.6, Z(26.0)), 1: (2.1, -0.4, Z(26.2))},
            "elbow_pole": {-1: (-1.0, -0.2, 0.0), 1: (1.0, -0.2, 0.0)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=-0.8, chest_mul=0.85)
    det = []
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.78, bare_forearm=True)
    hb, hd, P = head_ops(J, ears=True, hair=None, jaw=0.9)
    ops += hb
    det += hd
    hops = OpList()
    for sx in (-1, 1):
        _hand(hops, J[("wrist", sx)], _n(J[("hand", sx)] - J[("elbow", sx)]), np.array([-sx * 1.0, 0, 0]), s=1.0, spread=26.0, curl=36.0, talon=0.6)
    # ---- the gown: a long skirt of torn panels trailing down into the pool of mist
    pel = J["pelvis"]
    skirt = []
    skirt.append(("add", Cone(pel + Rp @ np.array([0, 0, 0.6]) * s, np.array([pel[0], pel[1], Z(9.0)]), 2.2 * s, 1.6), 0.6))  # the skirt's body
    for j in range(14):
        a = 2 * math.pi * j / 14
        d = np.array([math.sin(a), -math.cos(a), 0])
        top_ = pel + Rp @ np.array([0, 0, 0.6]) * s + d * 2.2 * s
        twist = a + 0.9
        mid = np.array([pel[0], pel[1], Z(7.5)]) + np.array([math.sin(twist), -math.cos(twist), 0]) * 3.6
        bot = mist_c + np.array([math.sin(twist + 0.5), -math.cos(twist + 0.5), 0]) * rng.uniform(4.0, 5.6) + np.array([0, 0, rng.uniform(0.6, 2.4)])
        skirt += cloth_ops(bez(top_, mid, bot, 10), (1.0, 1.35, 1.2, 0.8), rng, hint=tuple(d))  # a torn, flowing panel
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(34.0)), h)
    f.apply_ops(ops + skirt)
    for op, p, k in det + hops.ops:
        f.apply(p, op, k)
    hs, Rh = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    # ---- the wailing face: eyes shut tight, mouth stretched wide
    # a gaunt, elven face: hollow eyes sunk deep under the brow, sunken cheeks under high cheekbones, long
    # pointed ears, and the jaw stretched down in the wail
    for sx in (-1, 1):
        f.sub(Ellipsoid(P((sx * 0.6, -2.15, 0.05)), np.array([0.42, 0.5, 0.42]) * hs, Rh), k=0.1)  # hollow eyes
        f.add(E((sx * 1.0, -1.85, -0.35), (0.38, 0.3, 0.22)), k=0.08)  # high cheekbones
        f.sub(E((sx * 0.95, -1.55, -1.05), (0.38, 0.55, 0.5)), k=0.22)  # sunken cheeks
        f.add(Cone(P((sx * 1.8, 0.1, 0.1)), P((sx * 3.1, 0.9, 1.4)), rf(0.36), rf(0.27)), k=0.1)  # long elven ears
    f.sub(E((0, -2.05, -1.7), (0.5, 0.6, 1.05)), k=0.12)  # the long, stretched wail
    f.add(E((0, -1.55, -2.85), (0.7, 0.7, 0.42)), k=0.3)  # the jaw dropped and stretched
    # ---- bodice and torn sleeves flaring up from the elbows
    f.add(Ellipsoid(Pc((0, -0.1, 0.2)), np.array([2.8, 2.05, 3.0]) * s, Rc), k=0.4)
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        for j in range(2):  # wide, torn sleeves: flat cloth flaring up from the elbow, ragged at the end
            q = el + (wr - el) * (0.2 + 0.35 * j)
            d = _n(np.array([sx * 1.0, 0.7, 0.5]) + rng.normal(size=3) * 0.15)
            ln = rng.uniform(3.0, 4.2)
            f.apply_ops(cloth_ops(bez(q, q + d * ln * 0.5 + np.array([0, 0, -0.5]), q + d * ln, 7), (0.9, 1.1, 0.8), rng, hint=tuple(_n(wr - el))))
    # ---- very long hair streaming up and back
    f.add(E((0, 0.55, 0.8), (1.6, 1.9, 1.4)), k=0.25)  # hair swept back off the skull
    hrng = np.random.default_rng(seed + 3)
    for j in range(22):  # fine, wavy strands streaming up and back in the gale, splitting into wisps
        a = -1.45 + 2.9 * j / 21 + hrng.uniform(-0.05, 0.05)
        root = P((1.6 * math.sin(a), 0.8 + 0.3 * hrng.uniform(), 1.1 - 0.3 * abs(a)))
        out = _n(root - J["head"])
        end = root + out * 1.8 + np.array([hrng.uniform(-1.2, 1.2), 4.2 + hrng.uniform(0, 1.8), 0.6 + hrng.uniform(0, 1.2)])
        mid = root + out * 1.4 + np.array([0, 1.2, -0.3])
        ph = hrng.uniform(0, 2 * math.pi)
        pts = bez(root, mid, end, 12)
        side = _n(np.cross(_n(end - root), (0, 0, 1.0)) + np.array([1e-6, 0, 0]))
        pts = [q + side * 0.35 * math.sin(ph + 7.0 * i / 12) * (i / 12) for i, q in enumerate(pts)]  # a wave along it
        for i, (q0, q1) in enumerate(zip(pts[:-1], pts[1:])):
            r0_ = max(config.fdm_pick(0.36, 0.5) * (1 - 0.35 * i / 12), rf(0.3))
            f.add(Cone(q0, q1, r0_, max(r0_ * 0.97, rf(0.3))), k=0.12 if i == 0 else 0.04)
        if j % 4 == 1:  # a wisp splitting off
            q = pts[7]
            w_ = bez(q, q + np.array([hrng.uniform(-0.8, 0.8), 0.8, 0.9]), q + np.array([hrng.uniform(-1.2, 1.2), 1.6, 0.5]), 5)
            for q0, q1 in zip(w_[:-1], w_[1:]):
                f.add(Cone(q0, q1, rf(0.3), rf(0.3)), k=0.04)
    # ---- the pool of mist she trails into
    # layered, swirling mist: a low pool, and bands of vapour spiralling up round the skirt's hem
    f.add(Ellipsoid(mist_c + np.array([0, 0, -0.3]), (5.4, 5.0, 1.0)), k=0.6)
    mrng = np.random.default_rng(seed + 5)
    for ph in (0.0, 2.1, 4.2):
        pts = []
        for u in np.linspace(0, 1, 14):
            a = ph + 2 * math.pi * 0.9 * u
            rr_ = 5.2 - 1.6 * u
            pts.append(mist_c + np.array([rr_ * math.cos(a), rr_ * math.sin(a), 0.2 + 4.2 * u]))
        f.apply_ops(cloth_ops(pts, (1.1, 0.9, 0.5), mrng, hint=(0, 0, 1.0), ragged=False, ripple=0.15))
    band = np.nonzero((np.abs(f.d) < 0.4) & (np.broadcast_to(f.grid()[2], f.d.shape) < Z(1.6)))
    Pk = f.lo + f.h * np.stack(band, 1).astype(np.float64)
    nm = Noise3(1.6, seed + 6)
    f.d[band] = (f.d[band] + 0.18 * nm(Pk[:, 0], Pk[:, 1], Pk[:, 2]) + 0.08 * np.sin(np.arctan2(Pk[:, 1] - mist_c[1], Pk[:, 0] - mist_c[0]) * 5
                                                                                      + np.hypot(Pk[:, 0] - mist_c[0], Pk[:, 1] - mist_c[1]) * 1.6)).astype(np.float32)  # swirled
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- barrow: a low mound, a broken standing stone carved with spirals
    gops = [("add", Ellipsoid((0.0, 2.0, Z(-1.2)), (9.0, 8.0, 1.8)), 0.0)]
    sc = np.array([-6.8, 5.6, Z(0.0)])
    Rs = rot_matrix(4, -6, 25)
    gops += [("add", Box(sc + Rs @ np.array([0, 0, 3.2]), np.array([1.6, 0.9, 3.4]), 0.4, Rs), 0.0),
             ("sub", Ellipsoid(sc + Rs @ np.array([1.2, 0, 6.8]), (2.2, 1.8, 1.6), Rs @ rot_matrix(0, 30, 0)), 0.2)]
    for k_ in range(3):  # a carved triskele: three spirals wound from a common centre
        a0 = 2 * math.pi * k_ / 3
        cx, cz = 0.55 * math.cos(a0), 3.4 + 0.55 * math.sin(a0)
        pts = [sc + Rs @ np.array([cx + 0.6 * t * math.cos(a0 + math.pi + 3.5 * math.pi * t), -0.98, cz + 0.6 * t * math.sin(a0 + math.pi + 3.5 * math.pi * t)])
               for t in np.linspace(0.08, 1, 18)]
        for i in range(len(pts) - 1):
            gops.append(("sub", Cone(pts[i], pts[i + 1], 0.17, 0.17), 0.02))
    for c_, hgt, rot in (((7.4, 5.4), 2.4, (8, 10, -30)), ((5.6, -7.2), 1.6, (-12, 6, 50)), ((-8.4, -3.6), 1.2, (20, -15, 10))):
        cc_ = np.array([c_[0], c_[1], Z(0.0)])
        Rk = rot_matrix(*rot)
        gops.append(("add", Box(cc_ + Rk @ np.array([0, 0, hgt]), np.array([1.1, 0.75, hgt]), 0.35, Rk), 0.1))  # barrow stones
    grng = np.random.default_rng(seed + 9)
    for cx, cy in ((-4.5, -8.5), (8.6, 0.4), (-9.6, 1.0), (3.0, 9.4), (-3.6, 9.2)):  # tufts of barrow grass
        for _ in range(8):
            a, r = grng.uniform(0, 2 * math.pi), grng.uniform(0, 0.8)
            p0 = np.array([cx + r * math.cos(a), cy + r * math.sin(a), Z(-0.1)])
            lean = grng.uniform(15, 40)
            ln = grng.uniform(1.4, 2.4)
            d = np.array([math.cos(a) * math.sin(math.radians(lean)), math.sin(a) * math.sin(math.radians(lean)), math.cos(math.radians(lean))])
            gops += bezier_tube_ops(p0, p0 + np.array([0, 0, ln * 0.55]) + d * ln * 0.15, p0 + d * ln, rf(0.34), rf(0.26), n=4, k=0.05)
    ground = field_from_ops(gops, config.vox(0.095), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (hair and hands excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/banshee.py",
#  "items": [
#   {"id": "detail:banshee", "name": "Banshee", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/banshee.jpg", "hp": 58, "armor_class": 12, "challenge": 4.0, "stat_block": "Banshee (Monster Manual 2014)", "engraved": "HP 58",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic", "psychic"],
#     "environment": ["tomb"],
#     "features": ["incorporeal", "pointed ears", "streaming hair", "torn gown", "wailing"],
#     "gear": ["gown"],
#     "immunity": ["cold", "necrotic", "poison"],
#     "origin": ["irish"],
#     "pose": ["wailing, hands to head"],
#     "race": ["banshee"],
#     "resistance": ["acid", "bludgeoning", "fire", "lightning", "piercing", "slashing", "thunder"],
#     "role": ["haunter"],
#     "weapons": ["corrupting touch", "wail"]}}
#  ]}
# ///
