"""Giant Toad (#1092), Large, 50 mm base: a fat old marsh toad halfway through swallowing an adventurer.

- Pose: sitting square on its haunches, throat swollen, eyes half shut with contentment. A pair of booted legs kicks out of
  the mouth, one bent up, one dangling; an arm has got out at the corner of the lips and gropes for help. The other hand
  is already on the inside: its palm and fingers push the skin of the right flank outward.
- Skin: warts of mixed sizes with pores, crowded on the back and haunches and absent from the belly; kidney-shaped parotoid
  glands behind the eyes, ringed eardrums, heavy lids, bar pupils, folds at the throat, four-fingered hands, webbed hind feet.
- Base: marsh mud with a rippled puddle; the victim's sword stuck upright in the mud, their round shield under the toad's left
  hand, a cluster of toadstools and the skull of an earlier meal at the back.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise2, Noise3, OpList, Sphere, rot_matrix
from detailed.giant_frog import _about, _axis_R, _chain, _n, _normal, _rot2, _smax, _spindle, _torus, _web
from detailed.loft import no_specks

META = {"name": "Giant Toad", "diam": 50.0, "size": "L", "height": 25.6, "color": (138, 134, 88)}
TAGS = {"category": "monster", "race": "giant toad", "creature_type": "beast", "role": "animal", "weapons": [],
        "gear": ["swallowed adventurer", "sword", "round shield", "toadstools", "skull"], "armor": "none",
        "features": ["open mouth", "warts", "parotoid glands", "webbed feet", "bulging eyes"],
        "pose": "sitting, swallowing an adventurer whose legs kick out of its mouth"}

INFO = {}
pick = config.fdm_pick
HINGE = np.array([0.0, -2.2, 15.0])         # jaw hinge
OPEN_U, OPEN_L = 13.0, 15.0                 # degrees the upper and lower jaw are apart from the hinge plane
EYE_R = 2.9


def V(*p):
    return np.array(p, float)


def _gap(X, Y, deg):
    """Distance of a lip from the hinge plane: widest in the middle, closing toward the mouth corners."""
    return math.tan(math.radians(deg)) * np.maximum(HINGE[1] - Y, 0.0) * (1.0 - 0.4 * np.clip(np.abs(X) / 10.0, 0, 1) ** 2)


def _body(f, seed):
    skin, fine = Noise3(3.0, seed + 1), Noise3(1.0, seed + 2)

    def sk(X, Y, Z):
        w = np.clip((Z - 6.0) / 5.0, 0.2, 1.0)
        return w * (0.16 * skin(X, Y, Z) + 0.07 * fine(X, Y, Z))

    def D(c, r, R=None):
        return Displace(Ellipsoid(c, r, R), sk, 0.24)
    ops = OpList()
    ops.add(D((0, 6.0, 10.2), (11.3, 12.6, 8.2), rot_matrix(-24, 0, 0)))
    ops.add(D((0, 3.0, 5.2), (12.2, 11.5, 5.6)), 3.0)                       # belly spread on the mud
    ops.add(D((0, -3.5, 11.0), (9.6, 7.0, 6.8)), 2.5)                       # shoulders
    ops.add(D((0, 11.5, 11.4), (5.2, 4.6, 3.8), rot_matrix(-35, 0, 0)), 3.0)    # sacral hump
    for s in (-1, 1):
        ops.add(D((s * 8.2, 4.0, 7.0), (5.0, 8.5, 5.0)), 2.5)               # sagging flanks
    up, lo = rot_matrix(-OPEN_U * 0.7, 0, 0), rot_matrix(OPEN_L * 0.8, 0, 0)
    c, R = _about((0, -8.0, 17.8), None, HINGE, up)
    ops.add(D(c, (10.0, 8.6, 3.9), R), 2.2)
    c, R = _about((0, -12.6, 17.2), None, HINGE, up)
    ops.add(D(c, (6.6, 4.4, 2.8), R), 1.8)                                  # snout
    ops.add(D((0, -3.4, 17.4), (9.8, 5.0, 4.6)), 2.4)                       # temples
    c, R = _about((0, -8.0, 12.9), None, HINGE, lo)
    ops.add(D(c, (9.8, 8.5, 3.3), R), 2.0)                                  # lower jaw
    ops.add(D((0, -7.4, 7.8), (8.2, 6.2, 5.0)), 2.4)                        # throat, full of adventurer

    def mouth(X, Y, Z):
        top, bot = HINGE[2] + 0.1 + _gap(X, Y, OPEN_U), HINGE[2] - 0.1 - _gap(X, Y, OPEN_L)
        return np.maximum(np.maximum(Z - top, bot - Z), Y - HINGE[1]) * 0.93
    ops.sub(Func(mouth, (-13, -22, 8), (13, HINGE[1] + 0.8, 22)), 0.4)
    c, R = _about((0, -8.2, 15.1), None, HINGE, rot_matrix(-OPEN_U, 0, 0))
    ops.sub(Ellipsoid(c, (7.4, 6.0, 1.3), R), 0.5)                           # palate
    c, R = _about((0, -8.2, 14.9), None, HINGE, rot_matrix(OPEN_L, 0, 0))
    ops.sub(Ellipsoid(c, (7.4, 6.0, 1.2), R), 0.5)                           # mouth floor
    ops.add(Ellipsoid(c + V(0, -0.4, -0.4), (5.2, 6.0, 1.1), R), 0.5)        # tongue
    f.apply_ops(ops.ops)


def _legs(f):
    ops = OpList()
    limbs = {}
    for s in (-1, 1):
        hip, knee, ankle, tars = V(s * 8.2, 11.5, 7.6), V(s * 15.0, 2.6, 8.4), V(s * 12.2, 13.6, 2.7), V(s * 15.6, 6.6, 1.3)
        ops.add(Cone(hip, knee, 4.6, 2.3), 2.0)
        ops.add(_spindle(hip, knee, 0.42, 4.3, 3.7, 0.5, (s * 0.5, 0, 0.2)), 1.5)
        ops.add(Cone(knee, ankle, 2.3, 1.4), 0.8)
        ops.add(_spindle(knee, ankle, 0.35, 2.5, 2.1, 0.34, (s * 0.5, 0, -0.4)), 0.8)
        ops.add(Cone(ankle, tars, 1.5, 1.2), 0.6)
        d = _n((tars - ankle)[:2])
        webs = []
        for j, (L, a) in enumerate(zip((4.6, 6.0, 7.4, 8.6, 6.4), (-50, -26, -4, 16, 40))):
            q = np.append(_rot2(d, a * s), 0.0)
            k1, k2, tip = tars + q * 0.42 * L, tars + q * 0.75 * L, tars + q * L
            k1[2], k2[2], tip[2] = 1.35, 1.15, 0.75
            ops.add(Cone(tars, k1, 1.05, 0.82), 0.5)
            ops.add(Cone(k1, k2, 0.82, 0.68), 0.2)
            ops.add(Cone(k2, tip, 0.68, 0.6), 0.15)
            ops.add(Sphere(k2, 0.84), 0.2)
            ops.add(Ellipsoid(tip, (0.8, 0.95, 0.66), _axis_R(V(0, 0, 1), q)), 0.15)
            webs.append(tars + q * L * 0.84)
        pts = np.array([tars[:2]] + [w[:2] for w in webs])
        x, y = pts.T
        if np.sum(x * np.roll(y, -1) - np.roll(x, -1) * y) < 0:
            pts = pts[::-1]
        notches = []
        for a, b in zip(webs[:-1], webs[1:]):
            m, c = 0.5 * (a + b)[:2], float(np.linalg.norm((a - b)[:2]))
            r = 0.72 * c
            notches.append((*(m + _n(m - tars[:2]) * (r - 0.3 * c)), r))
        ops.add(_web(pts, 0.62, pick(0.42, 0.55), notches), 0.4)
        # foreleg; the left hand stands on the shield
        lift = 1.0 if s > 0 else 0.0
        sh, el, wr = V(s * 8.4, -3.0, 11.5), V(s * 13.8, -2.6, 6.8), V(s * 11.6, -10.0, 2.5 + lift)
        ops.add(Cone(sh, el, 3.2, 2.1), 1.6)
        ops.add(_spindle(sh, el, 0.45, 2.9, 2.6, 0.45), 1.0)
        ops.add(Cone(el, wr, 2.1, 1.3), 0.8)
        ops.add(_spindle(el, wr, 0.32, 2.35, 2.1, 0.36), 0.8)
        palm = wr + V(-s * 0.2, -0.9, -0.8)
        ops.add(Ellipsoid(palm, (1.9, 1.7, 1.0), rot_matrix(0, 0, 20 * s)), 0.7)
        for a, L in ((-62, 3.5), (-28, 4.5), (4, 5.2), (40, 4.3)):
            q = np.append(_rot2(V(0, -1), (a - 16) * s), 0.0)
            kn, tip = palm + q * 0.55 * L, palm + q * L
            kn[2], tip[2] = 1.65 + lift, 0.7 + lift
            ops.add(Cone(palm, kn, 0.95, 0.8), 0.4)
            ops.add(Cone(kn, tip, 0.8, 0.64), 0.12)
            ops.add(Sphere(kn, 0.9), 0.15)
            ops.add(Ellipsoid(tip, (0.86, 0.95, 0.66), _axis_R(V(0, 0, 1), q)), 0.15)
        limbs[s] = (hip, knee, ankle, sh, el, wr)
    f.apply_ops(ops.ops)
    return limbs


def _face(f):
    eyes, ears, glands = [], [], []
    ops = OpList()
    for s in (-1, 1):
        ec, gz = V(s * 6.0, -8.4, 22.7), _n(V(s * 0.72, -0.66, 0.12))
        eyes.append((ec, gz))
        ops.add(Ellipsoid(ec + V(-s * 0.4, 0.5, -2.7), (3.7, 4.1, 2.3)), 1.0)      # turret
        ops.add(Sphere(ec, EYE_R), 0.2)
        for nrm, cut, t in ((_n(V(0, 0, 1) - 0.45 * gz), 0.2, pick(0.5, 0.6)), (_n(V(0, 0, -1) - 0.3 * gz), 0.6, pick(0.4, 0.55))):
            def lid(X, Y, Z, ec=ec, nrm=nrm, cut=cut, t=t):
                x, y, z = X - ec[0], Y - ec[1], Z - ec[2]
                return _smax(np.sqrt(x * x + y * y + z * z) - EYE_R - t, cut * EYE_R - (x * nrm[0] + y * nrm[1] + z * nrm[2]), 0.35)
            e = EYE_R + t + 0.2
            ops.add(Func(lid, ec - e, ec + e), 0.15)
    f.apply_ops(ops.ops)
    ops = OpList()
    for s, (ec, _gz) in zip((-1, 1), eyes):
        # eardrum: ring round a sunk membrane
        n = _n(V(s, 0.15, 0.1))
        p = f.surface_point(V(s * 3, -3.0, 17.6), n)
        ears.append((p, n))
        ops.add(Ellipsoid(p - n * 0.3, (2.0, 2.0, 0.7), _axis_R(n)), 0.4)
        ops.add(_torus(p + n * 0.25, n, 1.75, pick(0.38, 0.52)), 0.15)
        # parotoid gland, from behind the eye down over the shoulder
        for y, x, r in ((-2.6, 5.6, 2.0), (-0.6, 6.3, 2.5), (1.8, 7.0, 2.6), (4.2, 7.4, 1.9)):
            q = f.surface_point(V(s * x * 0.55, y, 13.5), _n(V(s * 0.5, 0, 1)))
            nq = _normal(f, q)
            glands.append((q, nq, r))
            ops.add(Ellipsoid(q - nq * 0.15, (r, r * 1.1, 1.8), _axis_R(nq, (0, 1, 0.01))), 0.6)
        # ridge from eye to nostril, nostril rim
        no = f.surface_point(V(s * 1.9, -12.0, 18.5), _n(V(s * 0.1, -0.75, 0.6)))
        INFO.setdefault("nostril", {})[s] = no
        ops.add(_torus(no, _normal(f, no), 0.62, pick(0.34, 0.5)), 0.25)
        can = []
        for t in np.linspace(0.12, 0.62, 5):
            q = no + (ec + V(-s * 0.6, -2.0, 0) - no) * t
            w = f.surface_point(V(q[0], q[1], 18.6), V(0, 0, 1))
            if w is not None:
                can.append(w - V(0, 0, 0.2))
        _chain(ops, can, 0.55, 0.65, 0.5)
    # rolled lips
    for up in (True, False):
        lip = []
        for a in np.linspace(-88, 88, 45):
            q = V(math.sin(math.radians(a)), -math.cos(math.radians(a)), 0)
            yg = -7.5 + q[1] * 7.5
            xg = q[0] * 9
            z = 15.0 + (_gap(xg, yg, OPEN_U) + 0.75 if up else -_gap(xg, yg, OPEN_L) - 0.75)
            w = f.surface_point(V(0, -7.5, float(z)), q)
            if w is not None:
                lip.append(w - q * 0.3)
        for a, b in zip(lip[:-1], lip[1:]):
            if np.linalg.norm(a - b) < 2.2:
                ops.add(Cone(a, b, pick(0.6, 0.68)), 0.35)
    f.apply_ops(ops.ops)
    return eyes, ears, glands


def _warts(f, eyes, ears, glands, limbs, rng):
    ops, done = OpList(), []

    def put(p, r):
        if p is None or p[2] < 4.5 or np.hypot(p[0], p[1]) > 23:
            return
        n = _normal(f, p)
        if n[2] < -0.05 or (p[1] < -5.5 and p[2] < 19.5 and abs(p[0]) < 11.5) or any(np.linalg.norm(p - e) < 4.1 for e, _ in eyes):
            return
        if any(np.linalg.norm(p - e) < 2.8 for e, _ in ears) or any(np.linalg.norm(p - q) < 0.95 * (r + t) for q, _n0, t in done):
            return
        if p[0] < -8 and np.linalg.norm(p - INFO["palm"]) < 5.4:    # keep the hand under the skin clear
            return
        if any(np.linalg.norm(p - g) < t + 0.7 * r + 0.3 for g, _n1, t in glands):
            return
        if p[1] < -9:
            r = min(r, pick(0.55, 0.62))
        done.append((p, n, r))
        ops.add(Ellipsoid(p - n * 0.2 * r, (r * rng.uniform(1, 1.25), r, r * 0.72), _axis_R(n, rng.normal(size=3))), 0.22)

    big = pick(0.45, 0.6)
    for rlo, rhi, tries in ((1.05, 1.5, 260), (0.7, 1.0, 700), (big, 0.68, pick(1500, 500))):
        for _ in range(tries):
            r = rng.uniform(rlo, rhi)
            u = rng.uniform()
            if u < 0.62:
                q = rng.normal(size=3) * V(1, 1.1, 1)
                q[2] = abs(q[2])
                put(f.surface_point(V(0, 5, 9), _n(q)), r)
            elif u < 0.75:
                put(f.surface_point(V(rng.uniform(-5, 5), rng.uniform(-13, -2), 19), V(0, 0, 1)), min(r, 0.8))
            else:
                a = limbs[rng.choice((-1, 1))]
                i = rng.choice((0, 0, 1, 3, 4))
                c = a[i] + (a[i + 1] - a[i]) * rng.uniform(0.05, 0.9)
                put(f.surface_point(c, _n(V(np.sign(c[0]) * rng.uniform(0, 1), rng.uniform(-0.6, 0.6), rng.uniform(0.1, 1)))), min(r, 0.95))
    f.apply_ops(ops.ops)
    INFO["warts"] = len(done)
    return done


def _hand(ops, c, q, across, n, spread, r):
    """Open hand at the wrist c: fingers along q, fanned over `across`, palm facing -n."""
    R = np.stack([across, q, n], 1)
    ops.add(Ellipsoid(c + q * 1.2, (1.25, 1.4, 0.75), R), 0.4)
    for a, L in zip((-26, -8, 9, 27), (2.0, 2.4, 2.3, 1.9)):
        a = math.radians(a * spread)
        d = _n(q * math.cos(a) + across * math.sin(a))
        o = c + q * 1.6 + across * 1.8 * math.sin(a)
        m = o + d * (L * 0.6 + 0.4) + n * 0.25
        ops.add(Cone(o, m, r * 1.1, r), 0.15)
        ops.add(Cone(m, m + d * L * 0.5 - n * 0.35, r, r * 0.92), 0.08)
    d = _n(q * 0.5 - across)
    ops.add(Cone(c + q * 0.5, c + q * 0.6 + d * 2.0, r * 1.25, r), 0.25)


def _swallowed_hand(f):
    """The other hand, pushing the flank out from the inside."""
    n = _n(V(-1, 0.05, 0.35))
    p = f.surface_point(V(0, 0.4, 9.4), n)
    n = _normal(f, p)
    INFO["palm"] = p
    q = _n(V(0, -0.25, 1) - (V(0, -0.25, 1) @ n) * n)
    side = np.cross(q, n)
    ops = OpList()
    ops.add(Ellipsoid(p - n * 0.2, (3.2, 3.4, 1.2), np.stack([side, q, n], 1)), 1.6)
    _hand(ops, p - q * 2.0 + n * 0.85, q, side, n, 1.35, 0.62)
    f.apply_ops([(o, pr, max(k, 0.35)) for o, pr, k in ops.ops])


def _victim(f, seed):
    cloth = Noise3(1.3, seed + 9)
    ops = OpList()
    ops.add(Ellipsoid((0, -7.0, 14.6), (3.5, 5.0, 2.7)), 0.3)                                    # torso, going down
    ops.add(Ellipsoid((0, -13.4, 14.8), (3.3, 3.0, 2.7)), 0.5)
    legs = ((V(-1.6, -14.2, 14.8), V(-6.9, -18.2, 15.6), V(-12.0, -16.0, 19.2), _n(V(-0.3, -0.6, 0.7))),
            (V(1.6, -14.2, 14.6), V(3.9, -19.4, 12.2), V(4.7, -18.3, 6.0), _n(V(0.45, -0.75, -0.5))))
    for hip, knee, ank, toe in legs:
        def fold(X, Y, Z, k=knee):
            r = np.sqrt((X - k[0]) ** 2 + (Y - k[1]) ** 2 + (Z - k[2]) ** 2)
            return 0.13 * np.sin(4.2 * r + 2.5 * cloth(X, Y, Z)) * np.exp(-(r / 4.0) ** 2) + 0.06 * cloth(X, Y, Z)
        ops.add(Displace(Cone(hip, knee, 2.25, 1.65), fold, 0.2), 0.6)
        ops.add(Displace(Cone(knee, knee + (ank - knee) * 0.5, 1.6, 1.5), fold, 0.2), 0.3)
        w = _n(ank - knee)
        cuff = knee + (ank - knee) * 0.42
        ops.add(Cone(cuff, ank, 1.72, 1.3), 0.08)                                               # boot shaft
        ops.add(_torus(cuff + w * 0.15, w, 1.62, pick(0.42, 0.52)), 0.12)
        ops.add(_torus(ank - w * 0.5, w, 1.32, pick(0.3, 0.5)), 0.08)                             # ankle strap
        toe = _n(toe - (toe @ w) * w)
        x = np.cross(toe, w)
        R = np.stack([x, toe, w], 1)
        ops.add(Ellipsoid(ank + w * 0.5 + toe * 1.3, (1.35, 2.7, 1.15), R), 0.5)
        ops.add(Ellipsoid(ank + w * 0.3 - toe * 0.4, (1.3, 1.5, 1.4), R), 0.4)
        sole = ank + w * 1.45 + toe * 1.0
        ops.add(Box(sole, (1.25, 2.9, 0.4), 0.38, R), 0.1)
        ops.add(Box(sole - toe * 2.0 + w * 0.5, (1.15, 0.85, 0.55), 0.2, R), 0.06)                # heel
    # belt, buckle and a purse
    pel = V(0, -13.6, 14.8)
    for a, b in zip(np.linspace(0, 2 * math.pi, 41)[:-1], np.linspace(0, 2 * math.pi, 41)[1:]):
        g = lambda t: pel + V(3.35 * math.cos(t), 0.9, 2.75 * math.sin(t))  # noqa: E731
        ops.add(Cone(g(a), g(b), pick(0.5, 0.6)), 0.08)
    # free arm out of the mouth corner
    el, wr = V(6.4, -9.5, 14.7), V(8.8, -16.0, 16.4)
    ops.add(Cone(V(4.5, -6.0, 14.4), el, 1.7, 1.5), 0.4)
    ops.add(Displace(Cone(el, wr, 1.5, 1.05), lambda X, Y, Z: 0.08 * cloth(X, Y, Z), 0.09), 0.3)
    d = _n(wr - el)
    ops.add(_torus(wr - d * 0.5, d, 1.15, pick(0.36, 0.52)), 0.12)
    side = _n(np.cross(d, V(0, 0, 1)))
    _hand(ops, wr, _n(d + V(0, 0, 0.35)), -side, _n(np.cross(-side, _n(d + V(0, 0, 0.35)))), 1.5, pick(0.46, 0.58))
    # slime strings between the lips
    for x, y in ((-7.4, -11.4), (-5.4, -13.6), (4.9, -13.9)):
        a, b = V(x, y, 15.2 + float(_gap(x, y, OPEN_U)) + 0.3), V(x * 0.98, y + 0.2, 14.8 - float(_gap(x, y, OPEN_L)) - 0.3)
        m, r = 0.5 * (a + b), pick(0.36, 0.55)
        ops.add(Cone(a, m, r * 1.7, r), 0.3)
        ops.add(Cone(m, b, r, r * 1.6), 0.3)
    f.apply_ops(ops.ops)


def _ground(f, seed):
    big, small = Noise2(5.0, seed + 20), Noise2(1.3, seed + 21)
    pc, R0 = V(-16.0, -8.0), 5.6

    def ground(X, Y, Z):
        X, Y = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        r = np.hypot(X, Y)
        h = 0.42 + 0.26 * big(X, Y) + 0.12 * small(X, Y)
        q = np.hypot(X - pc[0], (Y - pc[1]) * 0.8) + 0.9 * big(X + 9, Y)
        w = np.clip((R0 - q) / 0.9, 0, 1)
        water = 0.05 + 0.11 * np.cos(q * 2 * math.pi / 1.7)
        h = h + 0.28 * np.exp(-((q - R0 - 0.5) / 0.7) ** 2)
        h = h * (1 - w) + water * w
        return (Z - (h * np.clip((23.9 - r) / 1.3, 0, 1) - 0.12)) * 0.85
    f.add(Func(ground, (-24.2, -24.2, -0.7), (24.2, 24.2, 1.6)), 0.35)
    ops = OpList()
    # shield under the left hand
    c, R = V(14.2, -14.0, 0.75), rot_matrix(-3, 4, 25)

    def disc(X, Y, Z, c=c, R=R):
        p = [R[0, i] * (X - c[0]) + R[1, i] * (Y - c[1]) + R[2, i] * (Z - c[2]) for i in range(3)]
        r = np.hypot(p[0], p[1])
        top = 0.45 + 0.28 * np.clip((r - 3.05) / 0.15, 0, 1)
        top = top - 0.16 * np.exp(-((((p[0] + 0.65) % 1.3) - 0.65) / pick(0.12, 0.17)) ** 2) * (r < 3.0)
        return np.maximum(np.maximum(p[2] - top, -p[2] - 1.0), r - 3.75) * 0.9
    ops.add(Func(disc, c - 4.2, c + 4.2), 0.06)
    for a in np.arange(8) * math.pi / 4:
        ops.add(Sphere(c + R @ V(3.4 * math.cos(a), 3.4 * math.sin(a), 0.72), pick(0.36, 0.5)), 0.05)
    # sword, point down in the mud
    b, u = V(-11.6, -18.2, 0.0), _n(V(-0.14, 0.16, 1.0))
    R = _axis_R(u, (0.75, 0.65, 0.0))
    blade = 9.6

    def sword(X, Y, Z, R=R):
        p = [R[0, i] * (X - b[0]) + R[1, i] * (Y - b[1]) + R[2, i] * (Z - b[2]) for i in range(3)]
        th = pick(0.62, 0.72) - 0.34 * np.abs(p[0]) - pick(0.14, 0.0) * np.exp(-(p[0] / 0.22) ** 2)
        return np.maximum(np.maximum(np.abs(p[1]) - th, np.abs(p[0]) - 1.12), np.maximum(p[2] - blade, -p[2] - 0.6)) * 0.9
    ops.add(Func(sword, b - 3, b + V(3, 5, 11)), 0.05)
    P = lambda x, z, R=R: b + R @ V(x, 0, z)  # noqa: E731
    for s in (-1, 1):
        ops.add(Cone(P(0, blade), P(s * 2.5, blade - 0.45), 0.68, 0.55), 0.1)
        ops.add(Sphere(P(s * 2.6, blade - 0.5), 0.75), 0.1)
    ops.add(Cone(P(0, blade), P(0, blade + 3.4), 0.6), 0.08)
    for z in np.arange(0.9, 3.0, 0.62):
        ops.add(_torus(P(0, blade + z), u, 0.5, pick(0.26, 0.3)), 0.05)
    ops.add(Sphere(P(0, blade + 3.9), 1.0), 0.1)
    ops.add(Displace(Ellipsoid((b[0], b[1], 0.1), (2.2, 1.9, 0.9)), lambda X, Y, Z: 0.15 * small(X, Y), 0.16), 0.5)
    # toadstools
    for x, y, h, r, t in ((8.6, 18.4, 7.4, 3.0, -8), (13.0, 16.2, 4.8, 2.2, 12), (4.4, 20.8, 3.4, 1.7, 5), (16.2, 14.6, 2.7, 1.4, 14)):
        top = V(x + 0.05 * t, y, h)
        ops.add(Cone(V(x, y, 0), top, 0.36 * r + 0.25, 0.27 * r + 0.15), 0.5)
        ops.add(Sphere(V(x, y, 0.3), 0.45 * r + 0.2), 0.5)
        Rc = rot_matrix(t, t, 0)

        def cap(X, Y, Z, top=top, r=r, Rc=Rc):
            p = [Rc[0, i] * (X - top[0]) + Rc[1, i] * (Y - top[1]) + Rc[2, i] * (Z - top[2]) for i in range(3)]
            e = (np.sqrt(p[0] ** 2 + p[1] ** 2 + (p[2] / 0.72) ** 2) - r) * 0.75
            gill = 0.12 * np.cos(np.arctan2(p[1], p[0]) * round(5 * r)) if r > 2 and not config.FDM else 0.0
            q = np.sqrt(p[0] ** 2 + p[1] ** 2)
            return _smax(e, -p[2] - 0.35 * (1 - q / r) + gill * np.clip(q / r, 0, 1), 0.3)
        ops.add(Func(cap, top - r - 0.4, top + r + 0.4), 0.25)
        for a, el in ((0.3, 50), (1.5, 35), (2.7, 48), (3.8, 34), (5.1, 46), (0, 88)):
            e = math.radians(el)
            o = V(math.cos(a) * math.cos(e), math.sin(a) * math.cos(e), 0.72 * math.sin(e)) * r
            ops.add(Ellipsoid(top + Rc @ (o * 0.97), (0.17 * r + 0.08, 0.17 * r + 0.08, 0.1 * r + 0.1), Rc), 0.15)
    # skull of an earlier meal
    c, R = V(-9.4, 17.8, 1.7), rot_matrix(0, 0, 205) @ rot_matrix(-14, 12, 0)
    Q = lambda *p: c + R @ V(*p)  # noqa: E731
    ops.add(Ellipsoid(c, (1.9, 2.3, 1.9), R), 0.2)
    ops.add(Box(Q(0, -1.7, -1.1), (1.15, 0.85, 1.0), 0.4, R), 0.5)
    for s in (-1, 1):
        ops.add(Cone(Q(s * 1.25, -1.7, -0.5), Q(s * 1.7, -0.3, -0.6), 0.45), 0.25)
        ops.sub(Sphere(Q(s * 0.8, -2.25, -0.15), 0.6), 0.12)
    ops.sub(Ellipsoid(Q(0, -2.6, -1.0), (0.32, 0.5, 0.42), R), 0.08)
    for x in (-0.6, 0, 0.6):
        ops.sub(Cone(Q(x, -2.65, -1.7), Q(x, -2.65, -2.4), pick(0.1, 0.16)), 0.05)
    f.apply_ops(ops.ops)
    rng = np.random.default_rng(seed + 3)
    for _ in range(26):
        a, q, s = rng.uniform(0, 2 * math.pi), rng.uniform(16, 22), rng.uniform(0.5, 1.0)
        p = V(q * math.cos(a), q * math.sin(a), 0.3)
        if np.hypot(*(p[:2] - pc)) > 6.5 and np.hypot(*(p[:2] - c[:2])) > 3.5:
            f.add(Ellipsoid(p, (s * 1.3, s, s * 0.8), rot_matrix(0, 0, rng.uniform(0, 180))), 0.15)


def _cuts(f, eyes, ears, glands, warts, rng):
    ops = OpList()
    for ec, gz in eyes:
        g = _n(gz + V(0, 0, 0.02))
        u = _n(np.cross((0, 0, 1), g))
        R = np.stack([u, np.cross(g, u), g], 1)
        ops.sub(Ellipsoid(ec + g * EYE_R, (1.35, 0.5, 0.5), R), 0.06)
    for p, n in ears:
        ops.sub(Ellipsoid(p + n * 0.6, (1.45, 1.45, 0.45), _axis_R(n)), 0.1)
    for s in (-1, 1):
        ops.sub(Sphere(INFO["nostril"][s] + V(0, -0.1, 0.25), 0.5), 0.1)
    for bow, z in ((0.7, 7.6), (-0.5, 5.4)):       # throat folds
        g = []
        for a in np.linspace(-62, 62, 17):
            w = f.surface_point(V(0, -4, z + bow * math.cos(math.radians(2 * a))), V(math.sin(math.radians(a)), -math.cos(math.radians(a)), 0))
            if w is not None and w[1] < -6 and np.hypot(w[0], w[1] + 4) < 11.5 and abs(w[0]) < 7.5:
                g.append(w + _n(w - V(0, -4, w[2])) * 0.13)
        for a, b in zip(g[:-1], g[1:]):
            if np.linalg.norm(a - b) < 2.5:
                ops.sub(Cone(a, b, 0.3), 0.7)
    if not config.FDM:
        for p, n, r in glands:
            for _ in range(7):
                q = p + _axis_R(n) @ V(*rng.uniform(-0.65, 0.65, 2) * r, 0)
                w = f.surface_point(q - n * 1.0, n, 4.0)
                if w is not None:
                    ops.sub(Sphere(w + n * 0.05, 0.24), 0.06)
        for p, n, r in warts:
            if r > 0.85:
                ops.sub(Sphere(p + n * r * 0.6, 0.27), 0.08)
    f.apply_ops(ops.ops)


def build(seed=1092):
    _, H, R_top = base_dims(META["diam"])
    INFO.clear()
    rng = np.random.default_rng(seed)
    f = Field((-R_top, -R_top, -0.7), (R_top, R_top, 28.5), config.vox(0.135))
    _body(f, seed)
    limbs = _legs(f)
    eyes, ears, glands = _face(f)
    _swallowed_hand(f)
    warts = _warts(f, eyes, ears, glands, limbs, rng)
    _cuts(f, eyes, ears, glands, warts, rng)
    INFO["top"] = float(eyes[0][0][2] + EYE_R)
    _victim(f, seed)
    _ground(f, seed)
    if config.FDM:
        f.d -= 0.06      # grow every surface a little, as the roster's FDM_GROW does
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, -0.55 - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.12)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    INFO["voids"] = f.fill_voids()
    m = bevel_base(META["diam"]) + f.to_manifold().translate((0, 0, H))
    parts = sorted(m.decompose(), key=lambda q: -q.volume())
    INFO["dropped"] = [(round(q.volume(), 3), [round(x, 1) for x in q.bounding_box()]) for q in parts[1:]]
    print({k: INFO[k] for k in ("warts", "voids", "dropped", "top")})
    if parts[1:] and parts[1].volume() > 0.05 and config.QUALITY == "print":
        raise RuntimeError("detached piece")
    return no_specks(parts[0].simplify(config.vox(0.004)))


def measure_height(m):
    """Top of the eyes above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_toad.py",
#  "items": [
#   {"id": "detail:giant_toad", "name": "Giant Toad", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 25.6, "preview": "dnd-minis/previews/detail/giant_toad.jpg", "hp": 39, "armor_class": 11, "challenge": 1.0, "stat_block": "Giant Toad (SRD 5.1)", "engraved": "HP 39",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "poison"],
#     "environment": ["forest", "jungle", "swamp", "water"],
#     "features": ["bulging eyes", "open mouth", "parotoid glands", "warts", "webbed feet"],
#     "gear": ["round shield", "skull", "swallowed adventurer", "sword", "toadstools"],
#     "pose": ["sitting, swallowing an adventurer whose legs kick out of its mouth"],
#     "race": ["giant toad"],
#     "role": ["animal"]}}
#  ]}
# ///
