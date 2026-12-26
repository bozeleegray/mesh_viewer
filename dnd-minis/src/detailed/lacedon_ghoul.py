"""Lacedon Ghoul, Medium, 25 mm base: a drowned ghoul of the sea squatting on the keel of a capsized rowing boat, one
webbed claw hooked over the keel between its feet, the other reaching down for whoever is still in the water.

Pose: a gargoyle squat across the hull, knees up and out, the back hunched, the head thrust out past the knees with
the jaw hanging open. The right arm is planted on the keel; the left reaches out and forward, fingers spread.

Anatomy: the swept-section kit of the Ghoul (`ghoul._Seg`, `_foot`, `_head`) and the arm of the Ghast Gravecaller, with
what the sea has done to it: a rayed sail of a fin down the spine, fins on the forearms and calves, a rayed fan in
place of each pointed ear, webbing between the fingers, gill slits on the neck and
barnacles on the shoulder. A net with cork floats is wound round its hips and trails down the strakes, and
strands of kelp hang from the neck.

Base: rippled sea (built here, not one of the textured tops). The boat is clinker-built and lies keel up with a hole
stove in the planking; a drowned sailor's arm reaches out of the water by the bow, and an oar floats alongside.

No SRD stat block: the base carries the name only.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise2, Noise3, OpList, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.ghast_gravecaller import _arm, _left_hand, _sturdy
from detailed.ghoul import _bend_out, _foot, _frame, _hand, _head, _Seg
from detailed.imp import _n, _perp
from detailed.kobold import catmull
from detailed.membrane import membrane_ops, polyline
from detailed.undead import Tube

META = {"name": "Lacedon Ghoul", "diam": 25.0, "size": "M", "height": 17.0, "color": (118, 150, 146)}
TAGS = {"category": "monster", "race": "ghoul", "creature_type": "undead", "role": "monster",
        "weapons": ["claws", "bite"], "gear": ["fishing net", "cork floats", "capsized boat", "oar"], "armor": "none",
        "features": ["bald", "open mouth", "claws", "rot", "hunched", "dorsal fin", "fin ears", "forearm fins",
                     "webbed hands", "gills", "barnacles", "seaweed", "drowned sailor"],
        "pose": "squatting on a capsized boat, reaching down"}
HEAD_TOP = None

W = 0.55          # water level above the base top
KEEL = 4.3        # height of the hull bottom amidships above the base top
HL, HW = 9.6, 4.9  # half length and half beam of the hull


def _half_beam(s):
    """Half beam at the fraction s of the half length: full amidships, drawn in to the stem and stern posts."""
    return np.maximum(HW * (1 - np.clip(s, 0, 1) ** 2.7), 0.45)


def _hull_z(x, y):
    """Height of the upturned hull's skin above the base top (no strakes)."""
    s = np.clip(np.abs(y) / HL, 0, 1)
    w = _half_beam(s)
    top = KEEL * (1 - 0.34 * s ** 3)
    q = np.clip(np.abs(x) / w, 0, 3.0)
    return top - (top + 0.8) * q ** 2.6


def _hull():
    """Upturned clinker hull: a solid with lapped strakes, each overlapping the one toward the gunwale."""
    n = 5

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        s = np.clip(np.abs(Y) / HL, 0, 1.2)
        w = _half_beam(s)
        q = np.abs(X) / w
        lap = (q * n) % 1.0  # 0 at the keel-side edge of a strake, 1 at its lower edge
        step = 0.24 * (np.where(lap < 0.78, lap / 0.78, (1 - lap) / 0.22) - 0.5)  # rises to the lap, then drops in a short ramp
        # fade the laps out below the gunwale and where the hull draws in and they would be finer than a voxel
        step = step * np.clip((1.25 - q) * 5, 0, 1) * np.clip((w - 1.3) / 1.2, 0, 1)
        # distance from the gaps to the skin straight up (a) and straight sideways (b): the height of their triangle
        top = KEEL * (1 - 0.34 * np.clip(s, 0, 1) ** 3)
        a = Z - _hull_z(X, Y)
        b = np.abs(X) - w * np.clip((top - Z) / (top + 0.8), 0, None) ** (1 / 2.6)
        d = np.sign(a) * np.abs(a * b) / np.sqrt(a * a + b * b + 1e-9)
        return np.maximum(np.maximum(d, Z - top) - step, np.abs(Y) - HL) * 0.8
    return Func(fn, (-HW - 1.0, -HL - 0.3, -1.0), (HW + 1.0, HL + 0.3, KEEL + 1.0))


def _sea(seed, rings):
    n1, n2 = Noise2(3.0, seed), Noise2(1.0, seed + 1)

    def fn(X, Y, Z):
        r = np.sqrt(X * X + Y * Y)
        h = W + 0.2 * n1(X, Y) + 0.05 * n2(X, Y)
        for x, y, r0, a in rings:
            q = np.sqrt((X - x) ** 2 + (Y - y) ** 2)
            h = h + a * np.cos(2 * np.pi * (q - r0) / 1.6) * np.exp(-np.maximum(q - r0, 0) / 2.2) * np.clip(q / r0, 0, 1)
        # wash heaped along the sides of the hull
        s = np.clip(np.abs(Y) / HL, 0, 1)
        e = np.abs(X) - _half_beam(s)
        h = h + 0.45 * np.exp(-(np.maximum(e, 0) / 0.7) ** 2) * (1 + 0.5 * n2(X, Y))
        h = h + 0.13 * np.cos(2 * np.pi * e / 1.7) * np.exp(-np.maximum(e, 0) / 2.5)
        fade = np.clip((11.4 - r) / 1.3, 0, 1)
        return (Z - ((h + 0.25) * fade * fade * (3 - 2 * fade) - 0.25)) * 0.7
    return Func(fn, (-12, -12, -0.7), (12, 12, 2.6))


def _fan(ops, roots, tips, t, hint, scallop=0.16, r0=0.3, r1=0.17):
    """Fin: webbing between consecutive rays from roots[i] to tips[i], each ray a tapering spine."""
    for i in range(len(tips) - 1):
        ops.ops += membrane_ops(polyline([roots[i], tips[i]]), polyline([roots[i + 1], tips[i + 1]]), t, nu=6, nv=3,
                                scallop=scallop, sag=0.0, hint=hint, k=0.04)
    for a, b in zip(roots, tips):
        a, b = np.asarray(a, float), np.asarray(b, float)
        ops.add(Cone(a, b + _n(b - a) * 0.2, config.fdm_pick(r0, 0.55), config.fdm_pick(r1 + 0.1, 0.5)), 0.08)


def _finger_webs(ops, wrist, fwd, palm_n, s, spread, curl, mirror=False):
    """Webbing to the second knuckle for a hand built with `_hand` (or `_left_hand`) and the same arguments."""
    from detailed.imp import rot_axis
    m = np.array([-1.0, 1.0, 1.0]) if mirror else np.ones(3)
    wrist, f, pn = np.asarray(wrist, float) * m, _n(np.asarray(fwd, float) * m), np.asarray(palm_n, float) * m
    pn = _perp(pn, f)
    sd = _n(np.cross(pn, f))
    pc = wrist + f * 0.75 * s
    lines = []
    for a in (-1.5, -0.5, 0.5, 1.5):
        d = rot_axis(f, pn, a * spread)
        p = pc + f * 0.7 * s + sd * a * 0.32 * s
        ln = (0.95 - 0.13 * abs(a) - (0.08 if a > 1 else 0.0)) * s
        q = p + d * ln
        d2 = _n(rot_axis(d, -sd, curl))
        lines.append([(p - f * 0.2 * s) * m, q * m, (q + d2 * ln * 0.72) * m])
    for a, b in zip(lines[:-1], lines[1:]):
        ops.ops += membrane_ops(polyline(a), polyline(b), config.fdm_pick(0.5, 0.95), nu=5, nv=2, scallop=0.22, k=0.05)


def _barnacle(ops, cuts, p, n, r):
    n = _n(n)
    ops.add(Cone(p - n * 0.15, p + n * r * 0.75, r, r * 0.62), 0.06)
    cuts.append(("sub", Sphere(p + n * r * 0.95, r * 0.42), 0.03))


def build(seed=1141):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    _, H, R_top = base_dims(D)
    T = H
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.5), config.vox(fp(0.082, 0.088)))
    n1, n2, n3 = Noise3(0.32, seed + 1), Noise3(1.4, seed + 2), Noise3(0.16, seed + 3)

    def skin(X, Y, Z):
        return 0.025 * n3(X, Y, Z) + 0.03 * n1(X, Y, Z)

    V = lambda x, y, z: np.array([x, y, T + z], float)  # noqa: E731
    xa = np.array([1.0, 0, 0])
    deck = lambda x, y, dz=0.0: V(x, y, float(_hull_z(x, y)) + dz)  # noqa: E731

    # --------------------------------------------------------------- hull
    hull = _hull()
    f.add(Func(lambda X, Y, Z: hull(X, Y, Z - T), np.array(hull.bbox()[0]) + (0, 0, T), np.array(hull.bbox()[1]) + (0, 0, T)))
    ops = OpList()
    ys = np.linspace(-HL + 0.5, HL - 0.5, 25)
    for a, c in zip(ys[:-1], ys[1:]):  # keel
        ops.add(Cone(deck(0, a, 0.12), deck(0, c, 0.12), fp(0.42, 0.55)), 0.05)
    for sy in (-1, 1):  # stem and stern post
        ops.add(Cone(deck(0, sy * (HL - 0.6), 0.1), V(0, sy * (HL + 0.2), 0.0), 0.5, 0.55), 0.12)
    f.apply_ops(ops.ops)
    # stove-in hole on the left side toward the bow, with broken plank ends round it
    hx, hy = 2.9, -4.6
    hp = deck(hx, hy)
    hn = _n(np.array([1.0, -0.15, 0.95]))
    f.sub(Displace(Ellipsoid(hp + hn * 0.2, (1.15, 1.5, 1.35), _frame(hn, np.array([0, 1.0, 0]))),
                   lambda X, Y, Z: 0.3 * n2(X, Y, Z), 0.3), k=0.05)
    ops = OpList()
    for y0, dy, ln in ((hy - 1.7, 1, 0.9), (hy + 1.75, -1, 1.1), (hy + 1.6, -1, 0.8)):
        x0 = hx + rng.uniform(-0.7, 0.6)
        p = deck(x0, y0, -0.1)
        ops.add(Box(p + np.array([0, dy * ln * 0.45, 0.1]), (0.42, ln, fp(0.24, 0.42)), 0.08, rot_matrix(dy * 12, 38, rng.uniform(-14, 14))), 0.05)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- trunk: a deep hunch over the knees
    P0, P1, P2, P3, P4 = V(0, 3.4, 7.1), V(0, 3.5, 9.1), V(0, 2.3, 11.2), V(0, 0.5, 12.5), V(0, -0.8, 12.9)
    u = _n(P3 - P1)
    b = _n(np.cross(xa, u))
    M = np.stack([xa, b, u], 1)
    uP = _n(P1 - P0)
    bP = _n(np.cross(xa, uP))
    MP = np.stack([xa, bP, uP], 1)
    ops = OpList()
    rib_c = 0.5 * (P2 + P3) + b * 0.5
    ops.add(Displace(Ellipsoid(rib_c, (2.2, 1.6, 2.3), M), skin, 0.07), 0.0)
    ops.add(Displace(Ellipsoid(P1 + b * 0.2, (1.4, 1.05, 1.6), M), skin, 0.07), 0.6)
    ops.add(Displace(Ellipsoid(P0 + bP * 0.2, (1.85, 1.35, 1.2), MP), skin, 0.07), 0.6)
    for sx in (-1, 1):
        ops.add(Ellipsoid(P0 + xa * sx * 0.9 - bP * 0.75 - uP * 0.4, (0.95, 0.85, 1.0), MP), 0.4)
        ops.add(Ellipsoid(P3 - b * 0.8 + xa * sx * 1.25 - u * 0.5, (0.95, 0.42, 1.15), M @ rot_matrix(0, sx * 12, 0)), 0.35)
    f.apply_ops(ops.ops)
    ops = OpList()
    rr = fp(0.29, 0.45)
    for z in (1.3, 0.7, 0.1, -0.5, -1.05):
        s_ = math.sqrt(1 - (z / 2.35) ** 2)
        for sx in (-1, 1):
            pts = []
            for phi in np.linspace(-52, 62, 12):
                ph = math.radians(phi)
                pts.append(rib_c + M @ np.array([sx * 2.24 * s_ * math.cos(ph), 1.63 * s_ * math.sin(ph), z - 0.45 * (phi + 52) / 114]))
            ops.add(Tube(pts, np.linspace(rr, rr * 0.85, 12)), 0.18)
    st0, st1 = rib_c + M @ np.array([0, 1.57, 1.3]), rib_c + M @ np.array([0, 1.5, -0.9])
    ops.add(Cone(st0, st1, fp(0.27, 0.4)), 0.2)
    sh = {}
    for sx in (-1, 1):
        sh[sx] = P3 + xa * sx * 2.3 + b * 0.15 + u * 0.05
        ops.add(Cone(st0 + u * 0.1, sh[sx] + b * 0.2 + u * 0.1, fp(0.28, 0.42), 0.32), 0.18)
        ops.add(Ellipsoid(sh[sx] + u * 0.15, (0.55, 0.55, 0.4), M), 0.3)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- legs: squatting across the keel
    ops = OpList()
    legs = {1: ((4.5, -1.7, 9.0), (2.6, 1.0), (2.75, -1.0), (0.3, -1.0)),
            -1: ((-4.4, -1.3, 8.6), (-2.6, 1.7), (-2.8, -0.3), (-0.35, -1.0))}
    calf = {}
    for sx, (k_, a_, b_, fw) in legs.items():
        hip = P0 + xa * sx * 1.25 + bP * 0.2 - uP * 0.1
        knee, ball = V(*k_), deck(b_[0], b_[1], 0.45)
        ankle = deck(a_[0], a_[1], 1.35)
        out = _bend_out(hip, knee, ankle)
        th, sd = _n(knee - hip), _n(ankle - knee)
        rmin = fp(0.32, 0.56)
        ops.add(Displace(_Seg(hip, knee, out, [(0.0, 0.95, 0.95, -0.05), (0.28, 0.84, 0.88, 0.06), (0.62, 0.62, 0.64, 0.04),
                                               (0.9, 0.52, 0.5, 0.0), (1.0, 0.58, 0.5, -0.04)], rmin=rmin), skin, 0.06), 0.35)
        ops.add(Ellipsoid(knee + out * 0.4, (0.36, 0.22, 0.42), _frame(_n(th - sd), out)), 0.12)
        ops.add(Displace(_Seg(knee, ankle, out, [(0.0, 0.56, 0.54, 0.0), (0.15, 0.55, 0.57, -0.08), (0.36, 0.52, 0.66, -0.2),
                                                 (0.62, 0.42, 0.46, -0.08), (0.88, 0.36, 0.36, 0.0), (1.0, 0.38, 0.36, 0.0)],
                                 rmin=rmin), skin, 0.05), 0.25)
        fo = _perp(out, sd)
        L = float(np.linalg.norm(ankle - knee))
        ops.add(Cone(knee + sd * 0.8 + fo * 0.42, knee + sd * L * 0.8 + fo * 0.28, fp(0.16, 0.42), fp(0.13, 0.4)), 0.1)
        calf[sx] = (knee, ankle, sd, -fo)
        # the hull falls away outboard: the foot stands on the height under its ball, webs run between the toes
        g = float(ball[2]) - 0.45
        o = OpList()
        _foot(o, ankle, ball, (fw[0], fw[1], 0), g, -sx)
        _sturdy(o.ops, fp(0.2, 0.5))
        ops.ops += o.ops
        fv = _n(np.array([fw[0], fw[1], 0]))
        side = np.array([-fv[1], fv[0], 0])
        ops.add(Ellipsoid(ball + fv * 0.75 - np.array([0, 0, 0.18]), (1.15, 0.85, fp(0.3, 0.5)), np.stack([side, fv, [0, 0, 1.0]], 1)), 0.1)
        ops.add(Displace(Ellipsoid(ball + fv * 0.2 - xa * sx * 0.35 - np.array([0, 0, 0.75]), (1.1, 1.35, 0.6), rot_matrix(0, sx * 22, 0)),
                         lambda X, Y, Z: 0.16 * n2(X, Y, Z), 0.16), 0.35)  # weed the foot has scraped up
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- arms
    ops = OpList()
    wR = deck(-0.55, -4.0, 1.25)
    eR = V(-3.9, -1.6, 8.6) + np.array([-0.4, -1.4, 0])
    eL, wL = V(6.1, -0.9, 12.1), V(5.4, -5.0, 9.9)
    for sx, e, w in ((-1, eR, wR), (1, eL, wL)):
        _arm(ops, sh[sx], e, w, skin, xa * sx + u * 0.6, s=1.05)
    hR = (np.array([0.25, -1.0, -0.35]), np.array([0.0, 0.3, -1.0]))
    hL = (np.array([-0.12, -0.8, -0.5]), np.array([-0.15, 0.4, -1.0]))
    _hand(ops, wR, *hR, s=1.1, spread=15.0, curl=24.0, talon=0.9)
    _finger_webs(ops, wR, *hR, 1.1, 15.0, 24.0)
    _sturdy(ops.ops, fp(0.2, 0.5))
    _left_hand(ops, wL, *hL, s=1.25, spread=19.0, curl=17.0, talon=1.1)
    _finger_webs(ops, wL, *hL, 1.25, 19.0, 17.0, mirror=True)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- fins: spine, forearms, calves
    ft = fp(0.55, 1.0)
    ops = OpList()
    back = catmull([P0 - bP * 1.25, P1 - b * 1.05, P2 - b * 1.15, P3 - b * 0.95, P4 - b * 0.7 + u * 0.1], 5)
    ops.add(Tube(back, [fp(0.34, 0.5)] * len(back)), 0.25)
    ix = np.linspace(1, len(back) - 2, 8).round().astype(int)
    roots, tips = [], []
    for j, i in enumerate(ix):
        t = j / 7
        tn = _n(back[i + 1] - back[i - 1])
        o = _perp(-b, tn)
        ln = 0.7 + 2.5 * math.sin(math.pi * (0.12 + 0.8 * t)) ** 0.8
        roots.append(back[i])
        tips.append(back[i] + o * ln - tn * (0.55 * ln))
    _fan(ops, roots, tips, ft, xa, 0.2)
    for sx, e, w in ((-1, eR, wR), (1, eL, wL)):
        ax = _n(w - e)
        o = _perp(_bend_out(sh[sx], e, w) + xa * sx * 0.5, ax)
        rt = [e + ax * q + o * 0.2 for q in (0.5, 1.4, 2.3, 3.1)]
        _fan(ops, rt, [p + o * ln - ax * bk for p, ln, bk in zip(rt, (1.5, 1.9, 1.6, 0.9), (1.2, 1.0, 0.7, 0.4))], ft, np.cross(ax, o), 0.18)
    for sx, (k_, a_, sd, bk) in calf.items():
        o = _perp(bk + xa * sx * 0.9, sd)
        rt = [k_ + sd * q + o * 0.2 for q in (1.6, 2.4, 3.2)]
        _fan(ops, rt, [p + o * ln - sd * 0.7 for p, ln in zip(rt, (1.4, 1.7, 1.1))], ft, np.cross(sd, o), 0.18)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- neck and head
    hc = V(0.35, -3.6, 14.0)
    hf = _n(np.array([0.32, -1.0, -0.06]))
    hu = _perp(np.array([-0.1, 0, 1.0]), hf)
    hs = _n(np.cross(hf, hu))
    hs = hs if hs[0] > 0 else -hs
    Q = lambda x, y, z: hc + hs * x + hf * y + hu * z  # noqa: E731
    ops = OpList()
    n0, n9 = P4 - b * 0.2 - u * 0.4, hc - hu * 0.9 - hf * 0.6
    ops.add(Displace(_Seg(n0, n9, -b, [(0.0, 1.0, 0.9, 0.0), (0.5, 0.78, 0.78, 0.0), (1.0, 0.75, 0.75, 0.0)]), skin, 0.05), 0.4)
    ops.add(Cone(hc - hu * 1.9, st0 - b * 0.1, 0.58, 0.55), 0.3)
    f.apply_ops(ops.ops)
    hadd, hcut, hdet = _head(hc, hf, hu, skin)
    # the pointed ears are replaced by fins: drop the ops that belong to them (built from the ear root out)
    er = [Q(sx * 1.25, -0.25, 0.0) for sx in (-1, 1)]
    et = [Q(sx * 2.25, -1.75, 0.85) for sx in (-1, 1)]

    def is_ear(p):
        lo, hi = p.bbox()
        c = 0.5 * (np.asarray(lo) + np.asarray(hi))
        for a, z in zip(er, et):
            t = np.clip((c - a) @ (z - a) / ((z - a) @ (z - a)), 0, 1)
            if np.linalg.norm(c - a - t * (z - a)) < 0.02:
                return True
        return False
    f.apply_ops([o for o in hadd.ops if not is_ear(o[1])])
    f.apply_ops([("sub", p, k) for _o, p, k in hcut.ops[2:]])  # cuts 0 and 1 are the ear hollows
    if config.FDM:  # eyes, nasal bridge, tongue and two spaced fangs: a full row of teeth closes the mouth
        hdet.ops = [hdet.ops[i] for i in (0, 1, 2, 13)]
        for sx in (-1, 1):
            hdet.add(Cone(Q(sx * 0.7, 0.95, -1.05), Q(sx * 0.64, 1.0, -1.4), 0.4, 0.38), 0.05)
    f.apply_ops(hdet.ops)
    ops = OpList()
    for sx in (-1, 1):  # fin ears
        rt = [Q(sx * 1.12, -0.25 - 0.1 * j, 0.45 - 0.4 * j) for j in range(4)]
        tp = [Q(sx * 1.9, -1.3, 2.2), Q(sx * 2.75, -1.5, 1.2), Q(sx * 2.85, -1.6, 0.1), Q(sx * 2.2, -1.5, -0.9)]
        _fan(ops, rt, tp, ft, hf, 0.2, r0=0.28)
    cr = [Q(0, y, z) for y, z in ((-0.4, 1.8), (-1.3, 1.55), (-2.0, 1.0))]  # low crest on the skull
    _fan(ops, cr, [p + hu * a - hf * c for p, a, c in zip(cr, (0.5, 0.95, 0.6), (0.8, 1.0, 1.0))], ft, hs, 0.15, r0=0.26)
    f.apply_ops(ops.ops)
    nd = _n(n9 - n0)
    for sx in (-1, 1):  # gill slits
        for q in (0.25, 0.5, 0.75):
            c = n0 + (n9 - n0) * q + hs * sx * 0.86
            f.sub(Cone(c + hu * 0.4 - nd * 0.1, c - hu * 0.45 + nd * 0.1, fp(0.12, 0.16)), k=0.04)
    global HEAD_TOP
    HEAD_TOP = float(hc[2] + 1.9 - H)

    # --------------------------------------------------------------- net round the hips, floats, kelp
    ops = OpList()
    br = fp(0.27, 0.45)
    for k_, (dz, gr) in enumerate(((0.55, 0.0), (-0.05, 0.12))):  # two turns of head rope
        lp = [P0 + uP * (dz + 0.12 * math.sin(2 * a + k_)) + bP * (0.2 + (1.5 + gr) * math.sin(a)) + xa * (2.0 + gr) * math.cos(a)
              for a in np.linspace(0, 2 * math.pi, 33)]
        ops.add(Tube(lp, [br] * 33), 0.08)
    for a in (0.35, 2.0, 3.5, 5.0):
        c = P0 + bP * (0.2 + 1.75 * math.sin(a)) + xa * 2.25 * math.cos(a)
        ops.add(Ellipsoid(c, (0.62, 0.62, 0.42), _frame(np.array([-math.sin(a), 0, 0]) + bP * math.cos(a), uP)), 0.05)  # corks
    f.apply_ops(ops.ops)
    # the rest of the net lies over the strakes behind it: diamond mesh laid on the hull
    ops = OpList()
    nr = fp(0.2, 0.42)
    pitch = fp(1.25, 2.0)

    def net_pt(a, c):
        x, y = a, 4.0 + c
        return deck(np.clip(x, -4.6, 4.6), y, 0.12)
    for g in (-1, 1):
        for c0 in np.arange(-6.0, 12.0, pitch):
            pts = []
            for a in np.linspace(-4.3, 4.3, 26):
                c = c0 + g * a * 0.9
                edge = 4.2 + 0.5 * math.sin(2.1 * a)
                if 0.4 < c < edge and _hull_z(a, 4.0 + c) > 0.3:
                    pts.append(net_pt(a, c))
            if len(pts) > 2:
                ops.add(Tube(pts, [nr] * len(pts)), 0.05)
    # its rope sags from the hip down to the mesh, with a cork on it
    q0 = P0 - bP * 1.5 - xa * 1.2
    rp = catmull([q0, V(-1.9, 5.7, 6.0), V(-1.8, 6.3, 4.9), deck(-1.2, 6.4, 0.1)], 6)
    ops.add(Tube(rp, [fp(0.32, 0.5)] * len(rp)), 0.08)
    ops.add(Ellipsoid(rp[8], (0.6, 0.6, 0.45), _frame(rp[9] - rp[7], xa)), 0.05)
    f.apply_ops(ops.ops)
    kelp = OpList()
    kt = fp(0.3, 0.5)

    def blade(pts, w):
        c = catmull([np.asarray(p, float) for p in pts], 6)
        for i in range(len(c) - 1):
            t = i / (len(c) - 1)
            d = _n(c[i + 1] - c[i])
            wd = max(w * (0.65 + 0.5 * math.sin(math.pi * min(t * 1.1, 1))) * (1 + 0.18 * math.sin(11 * t)), kt)
            kelp.add(Ellipsoid(0.5 * (c[i] + c[i + 1]), (wd, kt, 0.42), _frame(d, b)), 0.1)
    # draped over the shoulders and down the chest
    blade([P3 - b * 1.1 + xa * 1.5, P3 + xa * 1.75 + u * 0.75, st0 + xa * 1.45 + b * 0.35, st1 + xa * 1.5 + b * 0.3,
           st1 + xa * 1.4 + b * 0.35 - np.array([0, 0, 1.6])], 0.42)
    blade([P3 - b * 1.1 - xa * 1.3, P3 - xa * 1.5 + u * 0.8, st0 - xa * 1.1 + b * 0.35, st1 - xa * 0.7 + b * 0.4], 0.42)
    # and hanging in strings from the reaching forearm
    fa = _n(wL - eL)
    for q, ln in ((1.7, 2.6), (3.0, 3.6)):
        p = eL + fa * q
        blade([p + np.array([0, 0, 0.35]), p + np.array([0.1, 0, -0.9]), p + np.array([0.25, 0.1, -ln * 0.6 - 0.3]), p + np.array([0, 0.2, -ln])], 0.36)
    f.apply_ops(kelp.ops)

    # --------------------------------------------------------------- sea, drowned sailor, oar
    ax_, ay_ = 7.6, -5.9
    rings = [(ax_, ay_, 1.1, 0.24), (-7.9, -5.6, 0.8, 0.12)]
    sea = _sea(seed, rings)
    f.add(Func(lambda X, Y, Z: sea(X, Y, Z - T), np.array(sea.bbox()[0]) + (0, 0, T), np.array(sea.bbox()[1]) + (0, 0, T)), k=0.12)
    ops = OpList()
    w1 = V(ax_ + 0.1, ay_ + 0.1, 3.9)  # the sailor's arm, sleeve torn at the forearm, reaching up toward the ghoul's claw
    ops.add(_Seg(V(ax_ + 0.3, ay_ + 0.3, -0.3), w1, np.array([0, -1.0, 0]),
                 [(0.0, 0.85, 0.8, 0.0), (0.45, 0.72, 0.68, 0.0), (1.0, 0.46, 0.4, 0.0)]), 0.1)
    cf = V(ax_ + 0.2, ay_ + 0.2, 2.1)
    ops.add(Torus(cf, (0, 0, 1.0), 0.72, fp(0.3, 0.42)), 0.1)  # cuff
    ops.add(Cone(V(ax_ + 0.3, ay_ + 0.3, -0.2), cf, 1.1, 0.92), 0.08)
    _hand(ops, w1, np.array([-0.15, 0.05, 1.0]), np.array([-0.4, 1.0, 0.0]), s=1.05, spread=17.0, curl=15.0, talon=0.35)
    _sturdy(ops.ops, fp(0.27, 0.5))
    o0, o1 = V(-8.0, 5.6, W + 0.25), V(-7.4, -4.0, W + 0.35)  # oar afloat on the right
    ops.add(Cone(o0, o1, fp(0.42, 0.5)), 0.08)
    od = _n(o1 - o0)
    ops.add(Ellipsoid(o1 + od * 1.1, (0.95, 0.32, 2.0), _frame(od, np.array([0.15, 0, 1.0]))), 0.15)
    ops.add(Sphere(o0, fp(0.55, 0.6)), 0.1)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- barnacles
    ops, cuts = OpList(), []
    spots = [(P3 + xa * 1.9 - b * 0.75 + u * 0.2, -b + xa * 0.5 + u * 0.4, 0.42), (P3 + xa * 2.55 - b * 0.35 - u * 0.2, xa - b * 0.6, 0.36),
             (P3 + xa * 1.35 - b * 1.1 - u * 0.5, -b, 0.34)]
    for x, y, r in ((-2.9, -5.6, 0.5), (-3.5, -4.7, 0.42), (-2.3, -6.5, 0.4), (-3.7, 4.0, 0.45), (3.9, 3.0, 0.5), (3.6, 4.0, 0.4), (1.5, -7.4, 0.42),
                    (-3.6, -6.0, 0.36)):
        g0 = np.array([(_hull_z(x - 0.1, y) - _hull_z(x + 0.1, y)) / 0.2, (_hull_z(x, y - 0.1) - _hull_z(x, y + 0.1)) / 0.2, 1.0])
        spots.append((deck(x, y), g0, r))
    for p, n, r in spots:
        _barnacle(ops, cuts, np.asarray(p), np.asarray(n, float), fp(r, r * 1.15))
    f.apply_ops(ops.ops)
    if not config.FDM:
        f.apply_ops(cuts)

    f.d -= fp(0.035, 0.06)  # grow the skin a little: margin for the thinnest edges
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.12)).astype(np.float32)
    f.fill_voids()
    m = bevel_base(D) + f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the skull above the base top (crest excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lacedon_ghoul.py",
#  "items": [
#   {"id": "detail:lacedon_ghoul", "name": "Lacedon Ghoul", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/lacedon_ghoul.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["coast", "swamp", "water"],
#     "features": ["bald", "barnacles", "claws", "dorsal fin", "drowned sailor", "fin ears", "forearm fins", "gills", "hunched", "open mouth", "rot", "seaweed", "webbed hands"],
#     "gear": ["capsized boat", "cork floats", "fishing net", "oar"],
#     "pose": ["squatting on a capsized boat, reaching down"],
#     "race": ["ghoul"],
#     "role": ["monster"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
