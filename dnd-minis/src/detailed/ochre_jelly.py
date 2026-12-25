"""Ochre Jelly, Large, 50 mm base: a yellow-brown amoeboid jelly pouring down a flight of worn dungeon stairs and
splitting in two as it comes, the way a blow divides it: two rearing masses, still joined by a waist of
stretched jelly and a few strings that have not yet snapped.

Detail pass:
- Body: two smooth, heavy lobes with sagging folds that run downhill and a thick rounded lip where the jelly
  meets the stone (it was a lumpy crust). Fingers of jelly spill over the step edges.
- Division: the lobes pull apart over a narrow waist, with strings of slime slung across the gap.
- Pseudopods: each lobe rears one, thick at the root and swollen at the tip, with slime hanging from it.
- Victims: a skull and rib cage sinking into the lower lobe with one arm still reaching out, a round shield
  half swallowed by the upper lobe, and a sword standing in the waist.
- Stairs: laid stone blocks with joints, rounded, chipped nosings and hollowed treads (they were plain slabs).

Base (flagstone): the landing at the foot of the stairs, with a dropped lantern and slime trailing from it.

Engraved HP 45 (SRD 5.1 Ochre Jelly).

Conventions: millimetres, Z up, the stairs descend toward -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.gray_ooze import _limb
from detailed.parts import bone_ops
from detailed.undead import skull_ops

META = {"name": "Ochre Jelly", "diam": 50.0, "size": "L", "height": 14.0, "color": (196, 150, 70)}
TAGS = {"category": "monster", "race": "ochre jelly", "creature_type": "ooze", "role": "lurker",
        "weapons": ["pseudopod", "acid"], "gear": ["dissolved shield", "sword", "bones", "lantern"], "armor": "none",
        "features": ["amoeboid", "splitting", "pseudopods", "drips", "blisters"], "pose": "flowing down stairs, dividing"}
TOP = None
STEPS = [(12.0, 5.4), (3.0, 3.6), (-6.0, 1.8)]  # (y of the riser edge, top z) for each step, highest first


def _floor(y):
    """Height of the stairs above the base top at depth y."""
    for ye, z in STEPS:
        if y >= ye:
            return z
    return 0.0


def _stairs(H, R_top, seed):
    """Three steps of laid blocks: joints, rounded and chipped nosings, treads hollowed by feet."""
    rough, chip = Noise3(1.3, seed), Noise3(2.2, seed + 1)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = Z - H
        d = np.full(X.shape, 50.0)
        for i, (ye, zt) in enumerate(STEPS):
            worn = 0.45 * np.exp(-((X - 1.5 + 2 * i) / 6.5) ** 2) * np.exp(-((Y - ye) / 3.2) ** 2)
            ch = 0.55 * np.clip(chip(X, Y * 0.6, Z * 0.6 + 9 * i) - 0.25, 0, 1)
            sd = smax(ye + ch - Y, z - (zt - worn), 0.7)
            jx = (X + (3.6 if i % 2 else 0.4)) / 8.0  # joints between the blocks of this step
            j = np.abs(jx - np.round(jx)) * 8.0
            sd = smax(sd, 0.34 - np.sqrt(j ** 2 + np.minimum(0.0, sd + 0.42) ** 2), 0.12)
            d = np.minimum(d, sd)
        return d * 0.85 + 0.05 * rough(X, Y, Z)
    return Func(fn, (-R_top, -8.0, H - 0.7), (R_top, R_top, H + 6.2))


def build(seed=1721):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.12)
    rf, pick = config.r_feature, config.fdm_pick
    fold, sagn = Noise3(5.0, seed), Noise3(3.0, seed + 4)
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731

    def skin(X, Y, Z):
        """Long folds that sag downhill, over slow swells."""
        z = Z - H
        w = 1.05 * z + 0.42 * Y + 2.6 * fold(X, Y, Z) + 0.6 * np.sin(0.33 * X)
        return 0.3 * np.sin(w) * np.abs(np.sin(w * 0.5 + 0.6)) + 0.22 * sagn(X, Y, Z)
    lip = lambda X, Y, Z: 0.16 * sagn(X, Y, Z)  # noqa: E731
    ops = []

    def add(p, k, fn=skin, amp=0.55):
        ops.append(("add", Displace(p, fn, amp), k))
    # ---- upper lobe, on the top step and spilling over its edge
    add(Ellipsoid(P(-9.0, 14.0, 6.2), (9.2, 6.8, 3.6)), 0.0)
    add(Ellipsoid(P(-10.0, 14.6, 9.2), (5.8, 5.0, 4.4)), 2.6)
    add(Ellipsoid(P(-10.0, 8.6, 4.8), (7.6, 4.4, 2.6)), 2.2)
    # ---- lower lobe, over the two lower steps and the landing
    add(Ellipsoid(P(6.5, -4.0, 3.0), (10.4, 8.6, 3.7)), 1.2)
    add(Ellipsoid(P(7.5, -2.6, 6.2), (6.6, 5.8, 4.4)), 2.6)
    add(Ellipsoid(P(5.0, -11.2, 1.1), (9.0, 5.0, 2.0)), 2.2)
    # ---- the waist between them
    add(_limb([P(-6.0, 9.0, 6.0), P(-2.0, 5.4, 5.6), P(1.6, 2.2, 5.0), P(5.0, -1.0, 4.6)], [3.4, 1.9, 1.75, 3.2], 8), 1.6, lip, 0.2)
    # ---- fingers creeping over the steps, each with a swollen end
    for pts, r in (([(-14, 9, 4.4), (-16.0, 5.0, 4.5), (-16.4, 2.4, 3.6), (-16.4, 0.4, 2.8)], 1.9),
                   ([(-9, 8, 4.4), (-9.6, 4.4, 4.5), (-9.8, 2.0, 3.2), (-9.6, -0.6, 2.7)], 2.0),
                   ([(-1, -9, 1.6), (-5.6, -11.6, 1.3), (-9.6, -12.4, 1.0), (-12.4, -11.2, 1.1)], 2.1),
                   ([(2, -13, 1.2), (-0.6, -16.4, 1.0), (-3.4, -18.6, 1.0)], 1.9),
                   ([(8, -13, 1.2), (9.4, -16.6, 1.0), (8.8, -19.0, 1.0)], 2.0),
                   ([(14, -5, 2.4), (17.4, -7.4, 1.8), (18.6, -10.0, 1.1)], 2.0),
                   ([(-3, 15, 6.0), (1.4, 16.4, 6.2), (5.0, 15.4, 6.1)], 2.1)):
        q = [P(*p) for p in pts]
        add(_limb(q, [r * 1.25, r, r * 0.8, r * 0.85][:len(q)] if len(q) == 4 else [r * 1.25, r * 0.95, r * 0.85], 6), 1.4, lip, 0.2)
        add(Ellipsoid(q[-1], (r * 1.15, r * 1.15, r * 0.95)), 0.9, lip, 0.2)
    # ---- a rearing pseudopod on each lobe
    pods = (([(8.0, -2.6, 8.6), (9.6, -2.2, 13.0), (8.6, -4.4, 17.0), (5.2, -8.4, 18.4), (2.2, -11.2, 16.6)], [4.0, 2.7, 2.1, 1.75, 1.7], 2.35),
            ([(-10.6, 15.0, 12.0), (-12.6, 15.0, 16.0), (-15.6, 12.6, 18.2), (-18.0, 9.0, 17.0)], [3.4, 2.2, 1.7, 1.6], 2.1))
    for pts, rs, rt in pods:
        q = [P(*p) for p in pts]
        add(_limb(q, rs, 8), 1.8, lip, 0.2)
        add(Ellipsoid(q[-1] + _n(q[-1] - q[-2]) * 0.5, (rt, rt, rt)), 1.0, lip, 0.2)
        d = _n(q[-1] - q[-2])
        for off, ln, r in (((0.8, 0.2, -1.2), 3.4, 0.75), ((-0.9, 0.3, -1.2), 2.2, 0.7), ((0.1, -0.7, -1.4), 1.5, 0.65)):
            a = q[-1] + d * 0.4 + np.array(off)
            ops.append(("add", _limb([a, a - (0, 0, ln * 0.55), a - (0, 0, ln)], [r * 1.3, rf(pick(0.42, 0.55)), r]), 0.6))
        a, b = q[-3], q[1]  # slime slung under the bend
        ops.append(("add", _limb([a - (0, 0, 1.0), (a + b) / 2 + (0, -0.6, -4.2), P(b[0], b[1] - 2.6, 0) + (0, 0, b[2] - H - 5.0)], [1.0, pick(0.5, 0.6), 1.3]), 0.8))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.5), h)
    f.apply_ops(ops)
    # ---- strings slung across the gap
    for a, b, sag, r in (((-6.0, 13.0, 9.6), (4.4, 0.6, 8.8), 2.0, 0.55), ((-3.6, 14.4, 7.6), (9.0, 2.0, 7.6), 1.2, 0.6), ((-10.6, 8.0, 7.2), (0.0, -3.2, 5.4), 0.7, 0.5)):
        a, b = P(*a), P(*b)
        m = (a + b) / 2 - (0, 0, sag)
        f.add(_limb([a, (a + m) / 2 - (0, 0, sag * 0.25), m, (b + m) / 2 - (0, 0, sag * 0.25), b], [1.6, 0.75, rf(pick(r * 0.85, 0.58)), 0.75, 1.6], 6), k=0.9)
    # ---- drips running down the risers
    rng = np.random.default_rng(seed)
    for ye, xs in ((12.0, (-16.6, -13.2, -6.0, -3.4)), (3.0, (-13.2, -6.6, -2.4, 13.6)), (-6.0, (-3.6, 0.2, 14.0, 16.6))):
        for x in xs:
            z = _floor(ye + 0.1)
            a = P(x + rng.uniform(-0.4, 0.4), ye + 0.5, z + 0.5)
            ln = rng.uniform(1.0, 1.6)
            f.add(_limb([a + (0, 1.6, 0.1), a, a + (0, -0.75, -0.5), a + (0, -0.8, -ln)], [1.1, 0.95, 0.75, 0.85]), k=0.5)
    # ---- blisters and burst craters
    c1, c2 = P(-10.0, 14.0, 7.0), P(7.0, -3.4, 4.6)
    for c, az, el, r, burst in ((c2, -30, 28, 1.3, 0), (c2, 14, 40, 1.0, 0), (c2, 52, 30, 1.35, 1), (c2, 95, 35, 1.2, 0), (c2, 140, 30, 0.9, 0),
                                (c2, 172, 45, 1.3, 1), (c2, -75, 24, 0.95, 0), (c2, 38, 12, 0.9, 0), (c1, -20, 30, 1.2, 0), (c1, 35, 42, 0.95, 0),
                                (c1, 110, 25, 1.3, 1), (c1, 165, 32, 1.2, 0), (c1, -140, 35, 0.9, 0), (c1, -95, 15, 1.15, 0)):
        a, e = math.radians(az), math.radians(el)
        d = np.array([math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e)])
        tp = f.surface_point(c, d, t_max=13.0)
        if tp is None:
            continue
        if burst:
            f.add(Torus(tp - d * 0.1, d, r, pick(0.5, 0.65)), k=0.4)
            f.sub(Ellipsoid(tp + d * 0.2, (r * 0.75, r * 0.75, r * 0.85)), k=0.2)
        else:
            f.add(Sphere(tp - d * r * 0.25, r), k=0.4)
    # ---- the victim: skull, ribs, a reaching arm
    s = pick(1.0, 1.1)
    sk = P(-1.4, -9.4, 5.0)
    f.apply_ops(skull_ops(sk, rot_matrix(-14, 10, -16), s=s, jaw_open=14.0, teeth=not config.FDM)[0])
    f.add(Displace(Ellipsoid(sk + (1.2, 2.5, -0.9), (3.4, 2.4, 2.7)), lip, 0.2), k=0.8)
    spine = [P(2.0, -10.2, 4.6), P(4.6, -11.6, 4.3), P(7.4, -12.2, 3.5)]
    f.add(_limb(spine, [0.8, 0.8, 0.8]), k=0.2)
    rr = rf(pick(0.42, 0.55))
    for i in range(5):
        c = spine[0] + (spine[2] - spine[0]) * (0.1 + 0.2 * i) + (0, -0.2 - 0.9 * math.sin(math.pi * (0.1 + 0.2 * i)), 0.3)
        for sy in (-1, 1):
            L = 2.5 - 0.25 * abs(i - 1.5)
            f.add(_limb([c, c + (0.2, sy * L * 0.6, 0.95), c + (0.45, sy * L * 1.15, 0.1), c + (0.7, sy * L * 1.25, -1.6)], [rr * 1.05, rr, rr, rr]), k=0.08)
    sh = P(-2.4, -12.6, 2.8)
    el, wr = sh + (-3.2, -2.4, 2.8), sh + (-6.0, -3.4, 0.6)
    for op, q, k in bone_ops(sh, el, r=pick(0.62, 0.7), knob=1.0) + bone_ops(el, wr, r=pick(0.52, 0.62), knob=0.85):
        f.apply(q, op, k)
    f.add(Ellipsoid(wr + (-0.5, -0.2, -0.2), (0.95, 0.85, 0.6)), k=0.15)
    for ang in (150, 178, 206, 236):
        d = np.array([math.cos(math.radians(ang)), math.sin(math.radians(ang)), 0])
        a0 = wr + (-0.4, -0.1, -0.2) + d * 0.5
        f.add(_limb([a0, a0 + d * 1.1 + (0, 0, 0.45), a0 + d * 2.0 + (0, 0, -0.5)], [pick(0.42, 0.55), pick(0.36, 0.52), pick(0.32, 0.5)]), k=0.08)
    # ---- a round shield half swallowed by the upper lobe
    n = _n(np.array([0.42, -0.72, 0.55]))
    sc = P(-5.0, 8.4, 8.6)
    u = _n(np.cross((0, 0, 1.0), n))
    M = np.stack([u, np.cross(n, u), n], 1)
    tk = pick(0.42, 0.58)

    def shield(X, Y, Z):
        d = [X - sc[0], Y - sc[1], Z - sc[2]]
        a, b, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        r = np.sqrt(a * a + b * b)
        plank = np.abs(a / 1.45 - np.round(a / 1.45)) * 1.45
        dish = w - 0.5 * (1 - (r / 4.4) ** 2)
        face = np.abs(dish) - tk + pick(0.14, 0.0) * np.clip(1 - plank / 0.16, 0, 1) * (w > 0)
        return smax(r - 4.4, face, 0.15) * 0.9
    f.add(Func(shield, sc - 5.0, sc + 5.0), k=0.3)
    f.add(Torus(sc, n, 4.25, pick(0.5, 0.62)), k=0.1)
    f.add(Ellipsoid(sc + n * 0.7, (1.35, 1.35, 0.95), M), k=0.12)
    for i in range(8):
        a = 2 * math.pi * i / 8
        f.add(Sphere(sc + M @ np.array([4.2 * math.cos(a), 4.2 * math.sin(a), 0.45]), pick(0.4, 0.5)), k=0.05)
    f.add(Displace(Ellipsoid(sc + (-3.4, 2.4, -1.6), (3.0, 3.0, 2.8)), lip, 0.2), k=0.8)
    # ---- a sword standing in the waist
    sb, sd = P(1.0, 3.4, 5.6), _n(np.array([0.22, 0.12, 1.0]))
    f.add(Box(sb + sd * 3.6, (1.0, pick(0.36, 0.55), 4.0), 0.12, np.stack([_n(np.cross((0, 1.0, 0), sd)), np.cross(sd, _n(np.cross((0, 1.0, 0), sd))), sd], 1)), k=0.35)
    g0, gx = sb + sd * 7.6, _n(np.cross((0, 1.0, 0), sd))
    f.add(_limb([g0 - gx * 2.4 - sd * 0.3, g0, g0 + gx * 2.4 - sd * 0.3], [0.62, 0.62, 0.62]), k=0.08)
    f.add(Cone(g0, g0 + sd * 3.0, 0.55, 0.5), k=0.05)
    for j in range(4):
        f.add(Torus(g0 + sd * (0.8 + 0.6 * j), sd, 0.45, rf(0.22)), k=0.04)
    f.add(Sphere(g0 + sd * 3.5, 0.85), k=0.06)
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.4)).astype(np.float32)
    TOP = 10.6
    # ---- stairs and the lantern
    st = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 6.6), h)
    st.add(_stairs(H, R_top, seed))
    lc = P(16.6, -13.6, 1.35)
    ax = _n(np.array([0.8, 0.6, 0.0]))
    st.add(Cone(lc - ax * 1.3, lc + ax * 1.3, 0.85), k=0.0)
    for t in (-1.7, 1.7):
        st.add(Torus(lc + ax * t, ax, 0.85, pick(0.42, 0.55)), k=0.1)
        st.add(Ellipsoid(lc + ax * t, (0.95, 0.95, 0.95)), k=0.1)
    for i in range(6):
        a = 2 * math.pi * i / 6
        o = _n(np.cross((0, 0, 1.0), ax)) * math.cos(a) * 1.15 + np.array([0, 0, 1.15 * math.sin(a)])
        st.add(Cone(lc - ax * 1.7 + o, lc + ax * 1.7 + o, rf(pick(0.32, 0.5))), k=0.05)
    st.add(Torus(lc + ax * 2.9, _n(np.cross((0, 0, 1.0), ax)), 0.85, rf(pick(0.34, 0.5))), k=0.06)
    X, Y, Zg = st.grid()
    st.d = np.maximum(st.d, (H - 0.6) - np.broadcast_to(Zg, st.d.shape)).astype(np.float32)
    st.d = np.maximum(st.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.4)).astype(np.float32)
    m = f.to_manifold() + st.to_manifold()
    base, _ = textured_base(D, "flagstone", seed=seed)
    m = base + m
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the lower lobe above the base top (pseudopods excluded)."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ochre_jelly.py",
#  "items": [
#   {"id": "detail:ochre_jelly", "name": "Ochre Jelly", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 14.0, "preview": "dnd-minis/previews/detail/ochre_jelly.jpg", "hp": 45, "armor_class": 8, "challenge": 2.0, "stat_block": "Ochre Jelly (SRD 5.1)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "damage": ["acid", "bludgeoning"],
#     "environment": ["caves", "ruins", "sewer", "underdark", "water"],
#     "features": ["amoeboid", "blisters", "drips", "pseudopods", "splitting"],
#     "gear": ["bones", "dissolved shield", "lantern", "sword"],
#     "immunity": ["lightning", "slashing"],
#     "pose": ["flowing down stairs, dividing"],
#     "race": ["ochre jelly"],
#     "resistance": ["acid"],
#     "role": ["lurker"],
#     "weapons": ["acid", "pseudopod"]}}
#  ]}
# ///
