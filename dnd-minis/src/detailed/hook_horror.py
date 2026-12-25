"""Hook Horror, Large, 50 mm base: a beetle-shelled, vulture-headed climber of the Underdark whose arms end in
great hooks instead of hands.

It stalks forward, hunched, beak open in the clacking call it hunts by. The right hook is raised to strike; the
left has bitten into the top of a stalagmite.

Head: a long skull with bony plates and a swept-back crest, a heavy hooked beak over a gaping lower beak with a
tongue, and bulging faceted eyes. Neck: overlapping rings.
Body: a carapace of overlapping lames (`_lames`, an ellipsoid whose surface steps outward at each plate edge) with a
row of spines, over a segmented belly. Limbs: plated segments with knobbed, spiked joints; three-toed clawed feet.
Hooks: tapered sickles with a raised keel, growth rings (resin) and a knuckled socket.

Base (rocky): the gouged stalagmite, smaller ones, cave mushrooms, loose stones, and a gnawed skull and bones.

No SRD stat block, so the base is engraved with the name only. Size (Large) and habitat (Underdark) are from the
stat block summary at https://www.aidedd.org/monster/hook-horror; the pose and the scene are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Hook Horror", "diam": 50.0, "size": "L", "height": 40.0, "color": (142, 134, 116)}
TAGS = {"category": "monster", "race": "hook horror", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["hooks", "beak"], "gear": [], "armor": "none",
        "features": ["hooked arms", "vulture beak", "beetle carapace", "back spines", "faceted eyes", "clawed feet"],
        "pose": "stalking forward, one hook raised, the other sunk in a stalagmite"}
HEAD_TOP = None


def _taper(r0, r1, n, p=1.6):
    return r0 + (r1 - r0) * np.linspace(0, 1, n) ** p


def _saw(t):
    """0 to 1 over each unit of t, with a short return so that a plate edge is a step and not a cliff."""
    q = t - np.floor(t)
    return np.where(q < 0.86, q / 0.86, (1 - q) / 0.14)


def _lames(c, radii, R, pitch, lift, bow=0.0, phase=0.0):
    """Ellipsoid of overlapping plates: the surface climbs by `lift` toward local -Z over each `pitch`, then steps
    back in. `bow` curves the plate edges downward away from the local YZ plane."""
    c, R = np.asarray(c, float), np.asarray(R, float)

    def fn(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        x = R[0, 0] * dx + R[1, 0] * dy + R[2, 0] * dz
        z = R[0, 2] * dx + R[1, 2] * dy + R[2, 2] * dz
        return -lift * _saw((-z - bow * x * x) / pitch + phase)

    return Displace(Ellipsoid(c, radii, R), fn, lift)


def _plated(a, b, ra, rb, n, lift):
    """Limb segment a-b: a round cone in n overlapping rings, each flaring toward b."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    ax, L = _n(b - a), float(np.linalg.norm(b - a))
    fn = lambda X, Y, Z: -lift * _saw(((X - a[0]) * ax[0] + (Y - a[1]) * ax[1] + (Z - a[2]) * ax[2]) / L * n)  # noqa: E731
    return Displace(Cone(a, b, ra, rb), fn, lift)


def _spike(f, o, d, r, ln, bend=(0, 0, 0), k=0.3, t_max=14.0):
    """Curved spine standing on the surface met from o along d."""
    d = _n(d)
    s = f.surface_point(o, d, t_max=t_max)
    if s is None:
        return
    q = spline([s - d * r * 0.8, s + d * ln * 0.35, s + d * ln * 0.7 + np.asarray(bend, float) * ln * 0.12,
                s + d * ln + np.asarray(bend, float) * ln * 0.35], 5)
    f.add(Tube(q, _taper(r, _tip(0.28), len(q), 1.3)), k)


def _hook(f, wr, d, curl, ln, r):
    """Sickle in place of a hand: leaves the wrist along d and sweeps round toward curl."""
    d = _n(d)
    c = _n(np.asarray(curl, float) - d * float(np.dot(curl, d)))
    ang = np.linspace(0, math.radians(150), 9)
    R = ln / math.radians(150)
    q = [wr + d * 0.8 + d * R * 1.15 * math.sin(a) + c * R * (1 - math.cos(a)) for a in ang]
    Q = spline(q, 5)
    rs = _taper(r, _tip(0.32), len(Q), 1.25)
    f.add(Cone(wr - d * 1.0, wr + d * 0.8, r * 1.25, r * 1.4), 0.5)
    sd = np.cross(d, c)
    for j in range(8):  # knuckled socket the hook grows from
        a = 2 * math.pi * j / 8
        f.add(Sphere(wr + d * 0.9 + (c * math.cos(a) + sd * math.sin(a)) * r * 1.15, r * 0.42), 0.18)
    f.add(Tube(Q, rs), 0.12)
    keel = []  # raised keel on the outer curve
    for i, p in enumerate(Q[4:-8]):
        o = _n(p - (wr + d * 0.8 + c * R))
        keel.append(p + o * rs[i + 4] * 0.86)
    f.add(Tube(keel, _taper(0.45, 0.28, len(keel))), 0.2)
    if not config.FDM:
        for i in range(5, 21, 3):
            t = _n(Q[i + 1] - Q[i - 1])
            f.sub(Torus(Q[i], t, rs[i] + 0.06, 0.15), 0.08)
    return Q[-1]


def _foot(f, hock, ball, fwd):
    """Plated shank foot with three long clawed toes and a back spur."""
    fd = _n([fwd[0], fwd[1], 0])
    sd = np.array([-fd[1], fd[0], 0.0])
    up = np.array([0, 0, 1.0])
    f.add(_plated(hock, ball + up * 0.4, 1.55, 1.75, 3, 0.35), 0.4)
    f.add(Ellipsoid(ball, (2.6, 2.2, 1.5), np.stack([sd, fd, up], 1)), 0.6)
    for a in (-1, 0, 1):
        d = _n(fd + sd * a * 0.55)
        p = ball + sd * a * 1.35
        k1, k2 = p + d * 2.5 + up * 0.75, p + d * 4.5 - up * 0.05
        f.add(Cone(p + up * 0.2, k1, 1.2, 1.1), 0.25)
        f.add(Ellipsoid(k1 + up * 0.25, (1.2, 1.3, 1.05), np.stack([np.cross(up, d) * -1, d, up], 1)), 0.12)
        f.add(Cone(k1, k2, 1.05, 0.95), 0.15)
        q = spline([k2 - d * 0.2 + up * 0.2, k2 + d * 1.1 + up * 0.35, k2 + d * 2.1 - up * 0.1, k2 + d * 2.8 - up * 0.9], 5)
        f.add(Tube(q, _taper(0.88, _tip(0.28), len(q))), 0.08)
    q = spline([ball - fd * 1.2, ball - fd * 2.7 + up * 0.5, ball - fd * 3.8 - up * 0.5], 5)
    f.add(Tube(q, _taper(1.0, _tip(0.32), len(q))), 0.3)


def build(seed=1139):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    fp = config.fdm_pick
    f = Field((-R_b - 0.5, -R_b - 0.5, H - 0.7), (R_b + 0.5, R_b + 0.5, H + 50.0), config.vox(0.15))
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    rough, grit = Noise3(3.0, seed), Noise3(1.0, seed + 1)
    stone = lambda X, Y, Z: 0.5 * rough(X, Y, Z) + 0.16 * grit(X, Y, Z)  # noqa: E731

    # ---- trunk: pelvis, segmented belly, carapace
    pel, chest = P(0, 5.0, 17.5), P(0, 0.8, 26.5)
    Mc = rot_matrix(30, 0, 0)
    C = Local(chest, Mc)
    f.add(Ellipsoid(pel, (5.6, 4.6, 4.4), rot_matrix(20, 0, 0)))
    f.add(_lames(C.p((0, -0.6, -2.6)), (5.7, 4.9, 8.6), Mc, 2.1, 0.55, bow=-0.02), 0.5)
    f.add(C.ell((0, 0.2, 3.6), (7.4, 4.9, 4.0)), 1.2)
    f.add(_lames(C.p((0, 2.3, -1.2)), (7.9, 5.2, 10.2), Mc, 3.5, 1.0, bow=0.035, phase=0.3), 0.2)
    f.add(_lames(pel + [0, 0.5, 0.2], (6.0, 5.3, 5.0), rot_matrix(12, 0, 0), 2.7, 0.7, bow=0.03, phase=0.5), 0.3)  # rump plates, over the shell's end
    # ---- legs, right foot forward
    for hip, knee, hock, ball, fwd, sx in (
            (P(-4.0, 4.4, 17.0), P(-8.4, -4.0, 14.6), P(-7.9, 1.8, 6.8), P(-8.4, -3.2, 1.5), (-0.2, -1), -1),
            (P(4.0, 5.4, 17.0), P(9.0, 1.2, 13.2), P(8.5, 10.2, 7.4), P(9.0, 6.6, 1.5), (0.35, -1), 1)):
        f.add(Cone(hip, knee, 3.9, 2.5), 0.9)
        a, b = hip * 0.72 + knee * 0.28, hip * 0.12 + knee * 0.88
        f.add(_plated(a + [sx * 0.7, 0, 0.5], b + [sx * 0.2, 0, 0.2], 3.6, 2.5, 3, 0.55), 0.25)
        f.add(_plated(knee, hock, 2.3, 1.5, 4, 0.45), 0.3)
        f.add(Ellipsoid(knee + _n(knee - (hip + hock) / 2) * 0.6, (2.35, 2.35, 2.6)), 0.25)
        f.add(Sphere(hock, 1.85), 0.3)
        _spike(f, knee, _n(knee - (hip + hock) / 2) + [0, 0, 0.35], 1.0, 2.6)
        _spike(f, hock, [0, 1, 0.3], 0.85, 2.2, (0, 0, 1))
        _foot(f, hock, ball, fwd)
    # ---- stalagmite under the left hook
    st = P(15.4, -10.4, 0)
    for a, b, ra, rb in ((st + [0, 0, -1], st + [-0.3, 0.2, 4.5], 4.4, 3.2), (st + [-0.3, 0.2, 4.0], st + [0.1, 0, 8.4], 3.3, 2.2)):
        f.add(Displace(Cone(a, b, ra, rb), stone, 0.7), 0.6)
    # ---- arms: shoulder, elbow, wrist, then the hook
    arms = {-1: (C.p((-7.0, -0.6, 4.2)), P(-16.0, 1.6, 34.0), P(-17.0, -6.8, 39.5), (0.12, -0.55, 1.0), (0.25, -1.0, -0.4), 17.0),
            1: (C.p((7.0, -0.6, 4.2)), P(16.6, 1.2, 25.6), P(16.4, -5.6, 17.6), (0.05, -1.0, 0.25), (-0.12, 0.1, -1.0), 14.0)}
    for sx, (sh, el, wr, d, curl, ln) in arms.items():
        f.add(Ellipsoid(sh, (3.5, 3.3, 3.3)), 0.8)
        f.add(_lames(sh + [sx * 0.7, 0.2, 0.7], (3.6, 3.6, 3.3), rot_matrix(0, -sx * 35, 0), 2.0, 0.55), 0.15)
        f.add(_plated(sh, el, 2.3, 1.75, 4, 0.45), 0.3)
        f.add(Sphere(el, 2.15), 0.25)
        f.add(_plated(el, wr, 1.9, 1.75, 5, 0.45), 0.25)
        out = _n(el - (sh + wr) / 2)
        _spike(f, el, out, 1.05, 3.4, (0, 0, 0.6))
        for t in (0.35, 0.68):
            _spike(f, el * (1 - t) + wr * t, out, 0.75, 1.8, (0, 0, 0.4))
        _hook(f, wr, d, curl, ln, 1.65)
    # ---- neck and head, turned a little to its right
    hc = P(-0.6, -11.2, 36.2)
    Mh = rot_matrix(6, 0, -14)
    K = Local(hc, Mh)
    nk = spline([C.p((0, 0.6, 5.0)), P(0, -5.4, 34.6), K.p((0, 2.2, -0.2))], 6)
    f.add(Tube(nk, np.linspace(3.9, 2.7, len(nk))), 0.8)
    for i in range(1, len(nk) - 1, 2):
        f.add(Torus(nk[i], _n(nk[i + 1] - nk[i - 1]), 3.75 - 0.1 * i, 0.55), 0.3)
    f.add(K.ell((0, 0.6, 0.2), (3.5, 4.4, 3.2)), 0.5)
    f.add(K.ell((0, -2.6, -0.4), (2.6, 3.0, 2.3)), 0.6)
    f.add(K.ell((0, -0.4, -2.5), (2.6, 3.4, 1.3)), 0.5)
    # beak: hooked upper, gaping lower, tongue
    q = [K.p(p) for p in ((0, -3.6, 0.5), (0, -6.2, 0.65), (0, -8.6, -0.3), (0, -9.9, -2.3), (0, -9.7, -4.5))]
    Q = spline(q, 6)
    f.add(Tube(Q, _taper(2.15, _tip(0.32), len(Q), 1.15)), 0.35)
    f.add(Tube([p + Mh @ np.array([0, -0.25, 1.75 * (1 - i / 16)]) for i, p in enumerate(Q[:14])], _taper(0.55, 0.4, 14)), 0.35)
    f.sub(K.ell((0, -6.0, -2.35), (3.4, 3.7, 1.35), rot_matrix(13, 0, 0)), 0.2)
    q = [K.p(p) for p in ((0, -1.2, -2.7), (0, -3.8, -4.1), (0, -6.0, -5.0), (0, -7.7, -5.1))]
    Q = spline(q, 6)
    f.add(Tube(Q, _taper(1.75, _tip(0.4), len(Q), 1.3)), 0.35)
    q = spline([K.p(p) for p in ((0, -1.6, -2.5), (0, -4.0, -3.0), (0, -5.6, -3.2), (0.2, -6.9, -2.6))], 5)
    f.add(Tube(q, _taper(0.85, fp(0.4, 0.55), len(q))), 0.12)
    for sx in (-1, 1):
        f.sub(K.ell((sx * 1.55, -5.1, 1.2), (0.5, 0.75, 0.38)), 0.1)  # nostril
        ec = K.p((sx * 2.75, -1.6, 0.9))
        f.add(Sphere(ec, 1.5), 0.05)
        en = _n(Mh @ np.array([sx, -0.55, 0.15]))
        u = _n(np.cross(en, (0, 0, 1.0)))
        v = np.cross(u, en)
        for ring, m, r in ((0.0, 1, 0), (0.42, 6, 0), (0.82, 11, 0)):  # facets
            for j in range(m):
                a = 2 * math.pi * j / m
                w = en * math.cos(ring) + (u * math.cos(a) + v * math.sin(a)) * math.sin(ring)
                f.add(Sphere(ec + w * 1.32, 0.36), 0.04)
        f.add(Torus(ec + en * 0.45, en, 1.55, 0.42), 0.2)
        br = spline([K.p(p) for p in ((sx * 1.3, -4.2, 2.0), (sx * 2.9, -2.4, 2.75), (sx * 3.2, 0.4, 3.0), (sx * 3.7, 3.4, 4.2), (sx * 4.1, 6.4, 6.2))], 6)
        f.add(Tube(br, np.interp(np.linspace(0, 1, len(br)), [0, 0.35, 0.65, 1], [0.6, 0.95, 1.1, _tip(0.35)])), 0.3)
        ck = spline([K.p(p) for p in ((sx * 2.3, -2.2, -1.9), (sx * 3.2, 0.4, -1.5), (sx * 3.9, 3.0, -1.3), (sx * 4.7, 5.0, -1.0))], 5)
        f.add(Tube(ck, _taper(0.9, _tip(0.35), len(ck))), 0.3)
    q = spline([K.p(p) for p in ((0, -2.8, 2.3), (0, 0.4, 3.7), (0, 4.0, 5.2), (0, 7.6, 7.6))], 6)
    f.add(Tube(q, np.interp(np.linspace(0, 1, len(q)), [0, 0.4, 1], [0.6, 1.25, _tip(0.35)])), 0.4)
    # ---- shell texture: chitin pits and grain
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(q, f.d.shape)[band] for q in (X, Y, Z))
    n1, n2 = Noise3(1.4, seed + 3), Noise3(0.55, seed + 4)
    f.d[band] += (0.09 * n1(Xb, Yb, Zb) + 0.05 * n2(Xb, Yb, Zb)
                  + 0.22 * np.clip(n1(Yb + 9, Zb, Xb) - 0.42, 0, 0.4)).astype(np.float32)
    # ---- spines: midline and plate edges
    for z, ln in ((6.0, 3.8), (2.8, 4.6), (-0.6, 4.4), (-4.0, 3.7), (-7.2, 2.8)):
        _spike(f, C.p((0, 2.0, z)), Mc @ np.array([0, 1.0, 0.35]), 1.15, ln, (0, 0.2, -0.8))
        for sx in (-1, 1):
            _spike(f, C.p((0, 2.0, z - 0.6)), Mc @ np.array([sx * 1.0, 0.85, 0.1]), 0.8, ln * 0.5, (0, 0.2, -0.6))
    # ---- cave floor
    tip = P(15.4, -10.4, 5.4)
    for dz, a in ((-1.5, 0.2), (0.4, 0.5), (2.0, 0.1)):  # gouges raked across the stalagmite
        f.sub(Cone(tip + [-4.2, -2.6, dz + a], tip + [2.2, -3.0, dz - 1.4], 0.42), 0.15)
    for x, y, r, ht in ((-15.5, 12.5, 2.7, 9.5), (-18.6, 8.8, 1.7, 5.2), (-11.8, 16.2, 1.8, 5.8), (17.8, 9.8, 1.9, 5.6),
                        (19.4, -4.2, 1.5, 3.8), (3.0, 19.4, 1.8, 4.2)):
        f.add(Displace(Cone(P(x, y, -0.6), P(x * 0.985, y * 0.985, ht), r, 0.62), lambda X, Y, Z: 0.55 * stone(X, Y, Z), 0.4), 0.4)
    for x, y, r in ((-17.5, -9.0, 1.9), (-19.3, -5.6, 1.2), (-14.0, -12.4, 1.1), (10.0, -17.5, 1.5), (7.2, -19.0, 0.9),
                    (12.5, 15.4, 1.7), (1.5, 1.5, 1.2), (-3.4, 13.8, 1.3), (20.4, 2.6, 1.2)):
        f.add(Displace(Ellipsoid(P(x, y, 0.1), (r * 1.2, r, r * 0.8), rot_matrix(8, 11, 53 * x)), stone, 0.7), 0.25)
    for x, y, ht, r in ((13.6, 11.8, 4.0, 2.0), (16.2, 13.4, 2.7, 1.5), (11.0, 13.2, 2.2, 1.3)):  # cave mushrooms
        t = P(x + 0.3, y, ht)
        f.add(Tube(spline([P(x, y, -0.4), P(x - 0.2, y, ht * 0.5), t], 5), _taper(r * 0.42, r * 0.34, 11)), 0.3)
        f.add(Func(lambda X, Y, Z, t=t, r=r: np.maximum(Ellipsoid(t, (r, r, r * 0.75))(X, Y, Z), t[2] - Z - 0.25), t - r, t + r), 0.2)
        for j in range(5):
            a = j * 2.4
            f.add(Sphere(t + [r * 0.6 * math.cos(a), r * 0.6 * math.sin(a), r * 0.56], 0.3), 0.08)
    S = Local(P(-3.6, -17.2, 1.25), rot_matrix(-16, 10, 12))  # gnawed skull
    f.add(S.ell((0, 0.4, 0.3), (1.9, 2.2, 1.9)), 0.2)
    f.add(S.ell((0, -1.2, -1.1), (1.25, 1.1, 1.0)), 0.35)
    for sx in (-1, 1):
        f.sub(S.ell((sx * 0.78, -1.75, 0.05), (0.52, 0.7, 0.5)), 0.1)
    f.sub(S.ell((0, -2.2, -0.85), (0.25, 0.5, 0.35)), 0.06)
    for a, b in ((P(1.0, -16.0, 0.75), P(5.4, -13.8, 0.75)), (P(-9.8, -16.4, 0.7), P(-7.2, -13.2, 0.7))):  # long bones
        f.add(Cone(a, b, 0.55), 0.15)
        s = _n(np.cross(b - a, (0, 0, 1.0)))
        for e in (a, b):
            for g in (-1, 1):
                f.add(Sphere(e + s * g * 0.5, 0.68), 0.15)
    # ---- trim to the base
    X, Y, Z = f.grid()
    Zf = np.broadcast_to(Z, f.d.shape)
    rad = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2), f.d.shape)
    f.d = np.maximum(f.d, (H - 0.6) - Zf).astype(np.float32)
    f.d = np.where(Zf < H + 0.4, np.maximum(f.d, rad - (R_top - 0.2)), f.d).astype(np.float32)
    f.d = np.maximum(f.d, rad - (R_b - 0.05)).astype(np.float32)
    HEAD_TOP = float(K.p((0, 0.6, 3.6))[2] - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


def measure_height(m):
    """Top of the skull, without the crest or the raised hook, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hook_horror.py",
#  "items": [
#   {"id": "detail:hook_horror", "name": "Hook Horror", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.0, "preview": "dnd-minis/previews/detail/hook_horror.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves", "underdark"],
#     "features": ["back spines", "beetle carapace", "clawed feet", "faceted eyes", "hooked arms", "vulture beak"],
#     "pose": ["stalking forward, one hook raised, the other sunk in a stalagmite"],
#     "race": ["hook horror"],
#     "role": ["ambusher"],
#     "weapons": ["beak", "hooks"]}}
#  ]}
# ///
