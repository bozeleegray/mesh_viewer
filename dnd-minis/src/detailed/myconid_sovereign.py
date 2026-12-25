"""Myconid Sovereign, Large, 50 mm base (#1068): the towering elder of a mushroom circle, wading out of the dark with
a puffball smoking spores in its raised right hand and a root staff in its left, two sprouts at its feet.

- Cap: a broad, wavy, inrolled cap thrown back off the face, hollow beneath with radial gills (the Shrieker's cap
  functions, scaled), torn scabs over the crown and a ring of young pointed caps growing on it as a crown.
- Body: one swollen stalk split into two trunk legs, with sinuous fibres running down it; root toes grip the rock. A
  torn veil hangs as a mantle round the neck and a second as a skirt round the hips; bracket fungi shelve the shoulders.
- Face: two deep-set eyes under heavy folds of flesh, a slack crease of a mouth, no nose.
- Arms: long, with knotted elbows, three thick fingers and a thumb. The spores rise as a curling plume.
- Staff: a twisted root with brackets, its crook hung with a bell-cap lantern.
- Base (cave rock): two sprouts looking up, a cluster of toadstools and puffballs, an adventurer's skull.

FDM: fewer, thicker gills, thicker veils, fingers and plume.

No SRD stat block, so no hit points are engraved; original sculpt.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Sphere, field_from_ops, frame, rot_matrix, smax
from detailed.canine import _n
from detailed.magma_mephit import crust_fn
from detailed.shrieker import _gills, _Local, _shell, _toadstool
from detailed.undead import Tube, skull_ops, spline

META = {"name": "Myconid Sovereign", "diam": 50.0, "size": "L", "height": 50.0, "color": (186, 160, 172)}
TAGS = {"category": "monster", "race": "myconid", "creature_type": "plant", "role": "circle leader",
        "weapons": ["staff"], "gear": ["puffball", "bell-cap lantern"], "armor": "none",
        "features": ["fungus", "mushroom cap", "gills", "crown of young caps", "torn veil", "bracket fungi", "spore plume",
                     "two sprouts", "toadstools", "skull"],
        "pose": "striding, puffball raised in the right hand, staff in the left"}
HEAD_TOP = None
UP = np.array([0, 0, 1.0])


def _scaled(fn, s):
    """fn scaled up s times about the local origin."""
    return lambda u, v, w: fn(u / s, v / s, w / s) * s


def _veil(c, r0, flare, drop, th, seed, front=0.0):
    """Torn skirt hung round the vertical axis through c: radius r0 at the top, r0 + flare at the hem, drop long.
    front > 0 shortens it by that fraction at the front."""
    p = np.random.default_rng(seed).uniform(0, 6.28, 4)
    ext = r0 + flare + 1.6

    def fn(X, Y, Z):
        dx, dy, z = X - c[0], Y - c[1], Z - c[2]
        a = np.arctan2(dx, dy)
        r = np.sqrt(dx * dx + dy * dy)
        t = np.clip(-z / drop, 0.0, 1.0)
        shell = np.abs(r - (r0 + flare * t ** 1.3 + 0.4 * t * np.sin(13 * a + p[0]))) * 0.75 - th / 2
        ln = drop * (0.8 + 0.09 * np.sin(4 * a + p[1]) + 0.08 * np.sin(9 * a + p[2]) + 0.05 * np.sin(17 * a + p[3]))
        ln = ln * (1 - front * np.clip(1 - (math.pi - np.abs(a)) / 0.8, 0.0, 1.0))
        return smax(smax(shell, -ln - z, 0.4), z - 0.2, 0.3) * 0.8
    c = np.asarray(c, float)
    return Func(fn, c - np.array([ext, ext, drop * 1.1]), c + np.array([ext, ext, 0.6]))


def _bracket(p, out, w, th):
    """Bracket fungus: a thick half-disc shelf growing from p along `out`, with a growth step on top."""
    out = _n(np.asarray(out, float))
    u = _n(np.cross(UP, out))
    M = np.stack([u, out, np.cross(u, out)], 1)
    return [("add", Ellipsoid(p + out * w * 0.25, (w, w * 0.85, th), M), 0.25),
            ("add", Ellipsoid(p + out * w * 0.1 + UP * th * 0.62, (w * 0.7, w * 0.6, th * 0.65), M), 0.12)]


def _sprout(x, y, H, s, look):
    """A myconid child: pot belly, stub legs and arms, dot eyes, a cap too big for it. look: heading in degrees."""
    M = rot_matrix(0, 0, look)
    o = np.array([x, y, H])
    P = lambda *q: o + M @ (np.array(q) * s)  # noqa: E731
    ops = [("add", Ellipsoid(P(0, 0, 2.6), np.array([1.75, 1.6, 2.1]) * s, M), 0.0),
           ("add", Cone(P(0, 0, 3.4), P(0, 0.15, 6.3), 1.45 * s, 1.15 * s), 0.6 * s)]
    for sx in (-1, 1):
        ops.append(("add", Cone(P(sx * 0.95, 0, 1.6), P(sx * 1.15, -0.25, 0.2), 0.8 * s, 0.85 * s), 0.3))
        ops.append(("add", Ellipsoid(P(sx * 1.2, -0.85, 0.25), np.array([0.8, 1.15, 0.55]) * s, M), 0.25))
        hand = P(sx * 2.0, -1.9, 3.3) if sx > 0 else P(-2.75, -1.1, 5.2)
        ops.append(("add", Tube([P(sx * 1.1, 0, 4.1), P(sx * 2.25, -0.55, 3.5), hand],
                                [0.62 * s, 0.55 * s, 0.68 * s]), 0.25))
    Mc = M @ rot_matrix(-20, 6, 0)
    c = P(0, 0.25, 6.5)
    cs = 0.44 * s
    ops.append(("add", _Local(c, Mc, _scaled(_shell(7.6, 6.2, 1.2, 0.35), cs), 9.2 * cs), 0.25))
    for a, t in ((0.3, 0.5), (1.9, 0.75), (3.4, 0.55), (4.6, 0.9), (5.5, 0.45), (2.6, 0.2)):
        d = np.array([7.6 * math.sin(t) * math.cos(a), 7.6 * math.sin(t) * math.sin(a), 6.2 * math.cos(t)]) * cs
        ops.append(("add", Sphere(c + Mc @ d, 0.5 * s), 0.12))
    for sx in (-1, 1):  # eyes
        e = P(sx * 0.55, -1.12, 5.0)
        ops += [("sub", Sphere(e, 0.42 * s), 0.1), ("add", Sphere(e + M @ np.array([0, 0.12 * s, 0]), 0.3 * s), 0.0)]
    ops.append(("sub", Ellipsoid(P(0, -1.42, 4.0), np.array([0.42, 0.4, 0.24]) * s, M), 0.1))
    return ops


def build(seed=1068):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, rf = config.fdm_pick, config.r_feature
    h = config.vox(0.2)
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    lumpy = crust_fn(seed, amp=0.22, crack=0.0, cell=2.2)

    def fibres(axis, n, amp, lo, hi):
        """Sinuous lengthwise fibres round a limb whose axis passes through the points `axis`, fading out outside
        the heights lo..hi (where the limb turns into the next one and the angle round the axis loses its meaning)."""
        zs, xs, ys = (np.array(q) for q in zip(*sorted((p[2], p[0], p[1]) for p in axis)))

        def fn(X, Y, Z):
            cx, cy = np.interp(Z, zs, xs), np.interp(Z, zs, ys)
            a = np.arctan2(Y - cy, X - cx)
            q = np.sin(n * a + 0.9 * np.sin(0.33 * Z) + 1.2 * np.sin(3 * a + 0.12 * Z))
            return amp * np.abs(q) * np.clip((Z - H - lo) / 1.5, 0, 1) * np.clip((H + hi - Z) / 2.5, 0, 1) + lumpy(X, Y, Z)
        return fn

    f = Field((-R + 0.2, -R + 0.2, H - 0.7), (R - 0.2, R - 0.2, H + 56.0), h)
    # ---- stalk body and trunk legs
    spine = [V(0, 2.0, 11.0), V(0, 2.0, 16.0), V(0, 1.3, 22.0), V(0, 0.6, 27.5), V(0, 0.8, 33.5)]
    ops = [("add", Displace(Tube(spine, [7.0, 7.5, 6.3, 5.3, 4.9]), fibres(spine, 21, 0.34, 10.0, 60.0), 0.7), 0.0)]
    legs = {-1: [V(-4.0, 2.6, 12.5), V(-6.8, 3.4, 7.2), V(-7.2, 5.4, 2.0)], 1: [V(4.0, 1.2, 12.5), V(6.8, -3.2, 7.6), V(6.6, -4.6, 2.0)]}
    for sx in (-1, 1):
        ft = legs[sx][2]
        ops.append(("add", Displace(Tube(legs[sx], [4.9, 4.1, 3.9]), fibres(legs[sx], 13, 0.36, 1.0, 12.0), 0.6), 2.0))
        ops.append(("add", Displace(Ellipsoid(ft - UP * 0.6, (4.7, 5.0, 2.3)), lumpy, 0.3), 1.2))
        n = 9
        for j in range(n):  # root toes
            a = 2 * math.pi * (j + rng.uniform(-0.2, 0.2)) / n
            d = np.array([math.cos(a), math.sin(a), 0.0])
            e = np.array([-d[1], d[0], 0.0]) * rng.uniform(-0.8, 0.8)
            ln = rng.uniform(1.4, 2.6) + (0.8 if d[1] < -0.5 else 0.0)
            g = np.array([ft[0], ft[1], H])
            ops.append(("add", Tube([g + d * 3.4 + UP * 1.7, g + d * 5.2 + UP * 0.9, g + d * (5.2 + ln) + e + UP * 0.1],
                                    [1.25, 0.95, rf(0.45)]), 0.6))
    # ---- arms
    arms = {-1: [V(-4.8, 0.8, 24.8), V(-9.0, 0.6, 23.4), V(-13.6, -1.6, 21.6), V(-16.4, -5.4, 25.0), V(-17.8, -8.2, 28.6)],
            1: [V(4.8, 0.8, 24.8), V(8.8, 1.2, 22.6), V(12.6, 0.2, 18.2), V(14.6, -4.0, 18.6), V(15.6, -7.4, 19.9)]}
    for sx in (-1, 1):
        ops.append(("add", Displace(Tube(spline(arms[sx], 5), np.interp(np.linspace(0, 1, len(spline(arms[sx], 5))),
                    [0, 0.25, 0.5, 0.75, 1], [3.1, 2.5, 2.25, 2.15, 1.75])), lumpy, 0.3), 1.0))
        el = arms[sx][2]
        sp = spline(arms[sx], 5)
        for j in range(8):  # cords of flesh running down the arm, winding slowly round it
            pts = []
            for i in range(2, len(sp) - 1):
                u, v, _ = frame(sp[i + 1] - sp[i - 1], up=(0.15, 1.0, 0.1))
                a = 2 * math.pi * j / 8 + 0.05 * i + 0.25 * math.sin(0.55 * i + 2 * j)
                rr = np.interp(i / (len(sp) - 1), [0, 0.25, 0.5, 0.75, 1], [3.1, 2.5, 2.25, 2.15, 1.75]) - 0.02
                pts.append(sp[i] + rr * (u * math.cos(a) + v * math.sin(a)))
            ops.append(("add", Tube(pts, np.interp(np.linspace(0, 1, len(pts)), [0, 0.3, 0.8, 1], [0.3, 0.45, 0.42, 0.3])), 0.25))
        for q, r in (((0.9 * sx, 1.0, -0.5), 1.5), ((0.4 * sx, 1.5, 0.9), 0.9), ((-0.6 * sx, 0.6, -1.5), 0.85)):
            ops.append(("add", Sphere(el + np.array(q), r), 0.5))
    f.apply_ops(ops)

    # ---- face, on the stalk under the rim
    fz = H + 27.6
    front = lambda x, z: f.surface_point((x, 1.0, z), (0, -1.0, 0), t_max=8.0)  # noqa: E731
    eyes = {sx: front(sx * 1.95, fz) for sx in (-1, 1)}
    brow = {sx: [front(sx * x, fz + z) for x, z in ((0.35, 0.75), (1.4, 1.45), (2.7, 1.55), (3.9, 0.5))] for sx in (-1, 1)}
    bag = {sx: [front(sx * x, fz + z) for x, z in ((0.8, -0.7), (1.8, -1.35), (2.9, -1.1), (3.6, -0.2))] for sx in (-1, 1)}
    mouth = [front(x, fz - 3.7 - 0.09 * x * x + 0.12 * math.sin(3 * x)) for x in np.linspace(-2.5, 2.5, 9)]
    for sx in (-1, 1):
        f.sub(Ellipsoid(eyes[sx], (1.25, 1.15, 0.95), rot_matrix(0, sx * 14, 0)), k=0.4)
        f.add(Sphere(eyes[sx] + np.array([0, 0.45, -0.05]), 0.85), k=0.0)
        f.add(Tube([p + np.array([0, -0.15, 0]) for p in brow[sx]], [0.6, 0.85, 0.8, 0.5]), k=0.35)
        f.add(Tube([p + np.array([0, 0.1, 0]) for p in bag[sx]], [0.35, 0.5, 0.45, 0.35]), k=0.3)
    f.sub(Tube(mouth, [0.15, 0.4, 0.55, 0.6, 0.62, 0.6, 0.55, 0.4, 0.15]), k=0.2)
    f.add(Tube([p + np.array([0, 0.1, -0.95]) for p in mouth[1:-1]], [0.35, 0.5, 0.6, 0.65, 0.6, 0.5, 0.35]), k=0.35)

    # ---- veils and shoulder brackets
    th = fp(0.8, 1.25)
    f.add(_veil(V(0, 1.1, 23.0), 5.7, 2.6, 5.6, th, seed + 1), k=0.45)
    f.add(_veil(V(0, 1.9, 14.8), 7.2, 1.9, 6.4, th, seed + 2, front=0.25), k=0.45)
    bops = []
    for sx in (-1, 1):
        for x, y, z, w, o in ((6.2, 1.0, 26.6, 3.0, (1, 0.1, 0.12)), (8.6, 1.3, 25.0, 2.5, (1, 0.5, 0.0)),
                              (5.2, 3.6, 25.0, 2.5, (0.7, 1, 0.1)), (6.6, -1.5, 24.7, 1.9, (0.9, -0.8, 0.05))):
            bops += _bracket(V(sx * x, y, z), (sx * o[0], o[1], o[2]), w, fp(0.62, 0.8))
    for x, y, z, w in ((-3.5, 9.0, 18.4, 2.3), (-1.2, 8.6, 20.6, 1.8), (2.6, 9.0, 17.0, 2.0)):  # up the back
        bops += _bracket(V(x, y - 0.6, z), (x * 0.15, 1, 0.1), w, fp(0.6, 0.8))
    f.apply_ops(bops)

    # ---- cap: thrown back off the face
    cc = V(0, 0.9, 33.6)
    M = rot_matrix(-15, -4, 0)
    s = 1.86
    rc, hc, zu = 7.6, 4.9, 1.7
    f.add(Displace(_Local(cc, M, _scaled(_shell(rc, hc, zu, 0.45), s), 9.0 * s), lumpy, 0.3), k=0.4)
    f.add(_Local(cc, M, _scaled(_gills(rc, zu, fp(34, 20), fp(0.42, 0.72)), s), 9.0 * s), k=0.06)
    f.add(Cone(spine[-1] - UP * 2.0, cc + M @ np.array([0, 0, 3.8]), 4.8, 5.2), k=0.8)

    def on_cap(t, a):
        d = M @ np.array([math.sin(t) * math.cos(a), math.sin(t) * math.sin(a), math.cos(t) * hc / rc])
        tp = f.surface_point(cc + M @ np.array([0, 0, 4.4]), d, t_max=17.0)
        nrm = _n(np.array([f.sample([tp + e])[0] - f.sample([tp - e])[0] for e in np.eye(3) * 0.8]))
        return tp, nrm
    seats = [(0.0, 0.0, 6.0, 2.7)] + [(0.62, 2 * math.pi * j / 6 + 0.35, 3.3 + 0.8 * (j % 2), 1.65 + 0.25 * (j % 2)) for j in range(6)]
    seats = [(*on_cap(t, a), ln, r) for t, a, ln, r in seats]
    scabs = []
    for ring, (t, n, sz) in enumerate(((0.33, 7, 0.95), (0.85, 13, 1.15), (1.08, 17, 1.0), (1.28, 20, 0.8))):
        for j in range(n):
            a = 2 * math.pi * (j + rng.uniform(-0.28, 0.28)) / n + ring * 0.7
            scabs.append((*on_cap(t + rng.uniform(-0.07, 0.07), a), sz * rng.uniform(0.75, 1.25)))
    for tp, nrm, r in scabs:
        u, v, _ = frame(nrm)
        sp = rng.uniform(0, math.pi)
        u, v = u * math.cos(sp) + v * math.sin(sp), v * math.cos(sp) - u * math.sin(sp)
        f.add(Ellipsoid(tp + nrm * 0.05, (r, r * rng.uniform(0.6, 0.9), 0.4 * r + 0.12), np.stack([u, v, nrm], 1)), k=0.1)
    crown = []
    for tp, nrm, ln, r in seats:  # young pointed caps
        ax = _n(nrm + UP * 0.9)
        top = tp + ax * ln * 0.55
        crown.append(("add", Tube([tp - nrm * 0.6, tp + ax * ln * 0.25, top + ax * 0.5], [r * 0.6, r * 0.42, r * 0.42]), 0.4))
        crown.append(("add", Cone(top, top + ax * ln * 0.62, r, rf(r * 0.22)), 0.12))
        crown.append(("add", Ellipsoid(top - ax * 0.1, (r * 1.12, r * 1.12, r * 0.55), np.stack(frame(ax), 1)), 0.25))
    f.apply_ops(crown)
    HEAD_TOP = float(max((tp + _n(nrm + UP * 0.9) * ln * 1.17)[2] + r * 0.3 for tp, nrm, ln, r in seats) - H)

    # ---- right hand: palm up under a smoking puffball
    hr = []
    W = arms[-1][-1]
    pc = W + np.array([-0.4, -0.7, 1.7])
    ball, br = pc + np.array([0, -0.2, 3.5]), 3.0
    hr.append(("add", Ellipsoid(pc, (2.5, 2.4, 1.3)), 0.7))
    for a in (200, 262, 322, 80):  # three fingers and a thumb cupping the ball
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0.0])
        k = 0.95 if a != 80 else 1.1
        fr = fp(0.78, 0.85) * k
        pts = [pc + d * 1.4, ball + _n(d - UP * 0.75) * (br + 0.45), ball + _n(d - UP * 0.1) * (br + 0.5), ball + _n(d + UP * 0.42) * (br + 0.25)]
        hr.append(("add", Tube(spline(pts, 4), np.linspace(fr * 1.25, fr * 0.85, len(spline(pts, 4))).tolist()), 0.3))
        hr.append(("add", Sphere(pts[2], fr * 1.15), 0.25))
    hr.append(("add", Displace(Sphere(ball, br), lumpy, 0.3), 0.12))
    pore = ball + UP * br
    hr.append(("add", Cone(pore - UP * 0.4, pore + UP * 0.6, 1.35, 1.0), 0.4))
    plume = [pore + np.array(q) for q in ((0, 0, -0.3), (-0.2, -0.3, 1.8), (0.9, 0.5, 3.8), (0.5, 1.4, 6.0), (-1.1, 0.7, 7.8), (-1.2, -0.8, 9.5), (0.2, -0.9, 10.9))]
    pp = spline(plume, 6)
    hr.append(("add", Tube(pp, np.interp(np.linspace(0, 1, len(pp)), [0, 0.3, 0.6, 1], [0.8, 1.1, 1.5, 1.5]).tolist()), 0.2))
    for i in range(44):  # billows along it
        t = rng.uniform(0.1, 1.0)
        p = np.array(pp[int(t * (len(pp) - 1))])
        d = _n(rng.normal(size=3))
        r = rng.uniform(0.7, 1.05) * (0.75 + 0.75 * t)
        hr.append(("add", Sphere(p + d * (0.6 + 1.5 * t), r), 0.22))
    f.apply_ops(hr)

    # ---- left hand and staff
    st = []
    G = arms[1][-1] + np.array([1.1, -0.9, 0.2])
    foot, tip = V(17.0, -9.6, 0.0), V(17.2, -9.2, 36.0)
    shaft = [foot + (tip - foot) * t for t in np.linspace(0, 1, 9)]
    shift = G - (foot + (tip - foot) * ((G - foot)[2] / (tip - foot)[2]))
    shaft = [p + shift * [0.55, 0.8, 1, 1, 1, 1, 1, 1, 1][i] for i, p in enumerate(shaft)]
    top = shaft[-1]
    crook = [top, top + np.array([0.3, -0.4, 3.0]), top + np.array([-0.4, -1.9, 5.2]), top + np.array([-1.6, -4.0, 5.6]), top + np.array([-2.4, -5.4, 3.9])]
    line = spline(shaft + crook[1:], 5)
    for ph in (0.0, 2.1, 4.2):  # three roots twisted together
        pts = []
        for i, p in enumerate(line):
            a = ph + i * 0.34
            pts.append(np.array(p) + 0.5 * np.array([math.cos(a), math.sin(a), 0.35 * math.sin(a)]))
        st.append(("add", Tube(pts, np.linspace(0.8, fp(0.52, 0.62), len(pts)).tolist()), 0.12))
    for a in (0.4, 2.3, 3.9, 5.3):  # staff roots on the rock
        d = np.array([math.cos(a), math.sin(a), 0.0])
        st.append(("add", Tube([shaft[0] + UP * 1.8, shaft[0] + d * 1.3 + UP * 0.6, shaft[0] + d * 2.6 + UP * 0.1], [0.8, 0.65, rf(0.4)]), 0.3))
    for i, (o, w) in {5: ((1, -0.3, 0.1), 1.7), 6: ((0.2, 1, 0.1), 1.4), 2: ((0.6, -1, 0.1), 1.5)}.items():
        st += _bracket(shaft[i], o, w, fp(0.55, 0.75))
    e = crook[-1]  # bell-cap lantern on the crook
    st.append(("add", Cone(e, e - UP * 1.5, rf(0.5), rf(0.5)), 0.2))
    bell = e - UP * 1.3

    def bellfn(X, Y, Z):
        r = np.sqrt((X - bell[0]) ** 2 + (Y - bell[1]) ** 2)
        z = bell[2] - Z
        a = np.arctan2(Y - bell[1], X - bell[0])
        prof = 2.05 * np.clip(z / 1.4, 1e-4, 1) ** 0.6 + 0.45 * np.clip((z - 2.6) / 1.2, 0, 1) ** 2 + 0.07 * np.cos(9 * a)
        return smax(smax((r - prof) * 0.75, z - 3.9, 0.3), -z, 0.2)
    st.append(("add", Func(bellfn, bell - np.array([2.9, 2.9, 4.2]), bell + np.array([2.9, 2.9, 0.4])), 0.2))
    st.append(("add", Displace(Sphere(bell - UP * 4.0, 1.45), lumpy, 0.2), 0.12))
    f.apply_ops(st)
    hl = [("add", Ellipsoid((arms[1][-1] + G) / 2 + np.array([-0.5, 0.3, 0]), (1.7, 1.9, 2.3), rot_matrix(0, 0, 30)), 0.6)]
    ax = _n(tip - foot)
    e1 = _n(np.array([-0.75, 0.75, 0.0]))  # from the staff toward the palm
    e2 = np.cross(ax, e1)
    for j, z in enumerate((1.75, 0.0, -1.75)):
        o = G + ax * z
        pts = [o + 1.75 * (e1 * math.cos(b) + e2 * math.sin(b)) - UP * 0.25 * k for k, b in enumerate(np.linspace(0.3, 3.7, 7))]
        hl.append(("add", Tube(pts, np.linspace(fp(0.9, 0.95), fp(0.72, 0.8), 7).tolist()), 0.12))
    pts = [G + ax * (2.6 + 0.15 * k) + 1.7 * (e1 * math.cos(b) - e2 * math.sin(b)) for k, b in enumerate(np.linspace(0.2, 2.5, 5))]
    hl.append(("add", Tube(pts, np.linspace(0.95, 0.75, 5).tolist()), 0.15))
    f.apply_ops(hl)

    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("dropped parts:", [(round(p.volume(), 2), [round(float(q), 1) for q in p.bounding_box()]) for p in parts[:12]])
        m_fig = max(parts, key=lambda q: q.volume())

    # ---- cave floor
    gops = _sprout(-5.2, -14.6, H, 1.12, 22) + _sprout(-13.6, -11.6, H, 0.84, -14)
    for x, y, hh, r_, lean in ((-17.0, 9.0, 6.2, 2.5, (-0.8, 0.4)), (-14.0, 13.6, 4.6, 2.0, (-0.3, 0.8)), (-19.4, 4.6, 3.4, 1.6, (-0.6, -0.4)),
                               (13.4, 12.8, 5.6, 2.3, (0.6, 0.6)), (17.4, 8.6, 4.0, 1.8, (0.8, 0.2)), (9.0, 17.6, 3.2, 1.5, (0.2, 0.7)),
                               (-9.4, 18.0, 3.0, 1.4, (0, 0.6)), (0.4, 19.0, 2.4, 1.25, (0.1, 0.4))):
        gops += _toadstool(x, y, H, hh, r_, lean)
    for x, y, r in ((19.6, 1.6, 1.7), (17.6, 4.2, 1.15), (3.0, 14.8, 1.3), (-20.6, 0.2, 1.1)):
        c = np.array([x, y, H + r * 0.6])
        gops += [("add", Displace(Sphere(c, r), lumpy, 0.2), 0.25), ("add", Sphere(c + UP * r * 0.95, r * 0.34), 0.25),
                 ("sub", Sphere(c + UP * r * 1.35, r * 0.24), 0.08)]
    sb, _ = skull_ops(np.array([6.4, -17.2, H + 1.9]), rot_matrix(-12, 12, 24), s=1.05, jaw_open=0.0, teeth=not config.FDM)
    gops += sb
    for x, y, r in ((1.0, -20.0, 0.8), (11.6, -13.8, 1.1), (-19.4, -7.6, 0.9), (-3.0, 12.4, 1.2), (6.0, 11.0, 0.9), (-21.0, 7.6, 0.8), (0.4, -8.6, 0.9)):
        gops.append(("add", Ellipsoid((x, y, H + 0.1), (r * 1.2, r, r * 0.7), rot_matrix(0, 0, 40 * x)), 0.15))
    ground = field_from_ops(gops, config.vox(0.145), pad=0.6)
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(ground.grid()[2], ground.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the crown above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/myconid_sovereign.py",
#  "items": [
#   {"id": "detail:myconid_sovereign", "name": "Myconid Sovereign", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/myconid_sovereign.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["caves", "underdark"],
#     "features": ["bracket fungi", "crown of young caps", "fungus", "gills", "mushroom cap", "skull", "spore plume", "toadstools", "torn veil", "two sprouts"],
#     "gear": ["bell-cap lantern", "puffball"],
#     "pose": ["striding, puffball raised in the right hand, staff in the left"],
#     "race": ["myconid"],
#     "role": ["circle leader"],
#     "theme": ["mushroom"],
#     "weapons": ["staff"]}}
#  ]}
# ///
