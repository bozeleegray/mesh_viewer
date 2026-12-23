"""Ubagabi, Small, 25 mm base: the old woman's fire of Japanese (Kawachi) folklore, the ghost of an old woman who stole
lamp oil from the Hiraoka shrine, who now flies at night as a fireball with her wrinkled face in the flames. A
fireball with an old woman's grimacing face flares up from beside the shrine's stone lantern, a tail of flame
curling behind it, the oil jar she stole tipped over on the shrine steps.

Built directly as one signed-distance field in the 25 mm frame: two worn shrine steps and a stone lantern (tōrō)
with a firebox and roof, an offering box; a fireball rising on a twisting trail of flame shedding licks, ringed
with flat flame licks streaming back, with an old woman's aged, anguished face in front: brows drawn up, deep
furrows, deep-set eyes, hollow cheeks, a hooked nose, a gaping mouth with one tooth and wisps of hair streaming into
the flames; a tipped oil jar with spilt oil; a frightened villager fleeing, his lantern dropped (detail pass, #97).

Base (flagstone): a shrine precinct.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Ubagabi", "diam": 25.0, "size": "S", "height": 14.0, "color": (210, 120, 60)}
TAGS = {"category": "monster", "race": "ubagabi", "creature_type": "undead", "role": "fire ghost",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["fireball", "old woman's face", "shrine lantern", "stolen oil"],
        "pose": "flaring up beside a stone lantern"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _lick(f, root, out, back, length, w0, wdir, rng, k=0.25, wav=0.1):
    """A flat tongue of flame from root: a chain of flattened ellipsoids, broad along wdir (so the flame shows
    its face, not its edge, from that side), rising along out, swept toward back and tapering to a wavering
    point."""
    a, b = _n(out), _n(back)
    side = _n(np.cross(a, b) + 1e-6)
    th = config.fdm_pick(0.34, 0.52)
    ph = rng.uniform(0, 6)
    pts = [root + a * length * t * (1 - 0.25 * t) + b * length * 0.6 * t * t + side * math.sin(ph + 6 * t) * wav * length * t
           for t in np.linspace(0, 1, 14)]
    wdir = np.asarray(wdir, float)
    for i in range(len(pts) - 1):
        t = i / (len(pts) - 2)
        tg = _n(pts[i + 1] - pts[i])
        wd = _n(wdir - np.dot(wdir, tg) * tg + 1e-6)
        nn = np.cross(tg, wd)
        w = max(th, w0 * (1 - t) ** 0.6 * (0.8 + 0.2 * math.sin(math.pi * min(1.0, t * 1.6))))
        seg = float(np.linalg.norm(pts[i + 1] - pts[i]))
        f.add(Ellipsoid((pts[i] + pts[i + 1]) / 2, (w, th, seg * 0.75 + th), np.stack([wd, nn, tg], 1)), k=k if i == 0 else 0.2)
    return pts


def _worn_block(f, c, e, noise, seed, k=0.03):
    """A stone block with rounded, uneven, worn edges, a few chips knocked out of its top edges and a dished,
    foot-worn hollow in the middle of its tread."""
    rng = np.random.default_rng(seed)
    f.add(Displace(Box(c, e, 0.35), lambda X, Y, Z: 0.1 * noise(X, Y, Z), 0.1), k=k)
    for _ in range(0 if config.FDM else 5):  # chips along the front and side edges of the tread
        sx = rng.uniform(-1, 1)
        q = c + np.array([sx * e[0] * 0.9, -e[1] * rng.choice([1.0, -1.0]) * rng.uniform(0.6, 1.0), e[2]])
        f.sub(Sphere(q, rng.uniform(0.25, 0.4)), k=0.06)
    f.sub(Ellipsoid(c + np.array([0, 0, e[2] + 0.2]), (e[0] * 0.55, e[1] * 0.55, 0.32)), k=0.25)  # worn hollow


def _villager(f, base, fwd, look, rf):
    """A frightened villager about 7.5 mm tall fleeing along fwd in a tucked-up kimono, glancing back toward
    look with his mouth open, one arm flung up over his head and the other thrown forward; his paper lantern
    dropped on the ground behind him."""
    up = np.array([0, 0, 1.0])
    fwd = _n(fwd)
    side = np.cross(up, fwd)  # his left

    def L(a, b, c):
        return base + fwd * a + side * b + up * c

    rl, rs = rf(0.4), rf(0.31)
    for sb, (ank, kn, hp) in ((1, (L(1.3, 0.35, 0.4), L(1.0, 0.35, 1.9), L(0.15, 0.35, 3.3))),
                              (-1, (L(-1.35, -0.35, 0.65), L(-0.7, -0.35, 1.85), L(-0.1, -0.35, 3.3)))):
        f.add(Tube([hp, kn, ank], [rl, rs * 1.05, rs]), k=0.1)
        toe = ank + fwd * 0.75 - up * (0.2 if sb > 0 else 0.5)
        f.add(Tube([ank - fwd * 0.1, toe], [rs, rf(0.24)]), k=0.12)  # foot in a straw sandal
    f.add(Tube([L(0.15, 0, 3.0), L(0.7, 0, 5.1)], [0.9, 0.82]), k=0.3)  # body in the kimono, leaning forward
    f.add(Cone(L(0.3, 0, 3.7), L(-0.05, 0, 2.5), 0.92, 1.12), k=0.2)  # tucked-up skirt flaring as he runs
    f.add(Tube([L(0.75, -0.7, 5.15), L(0.4, 0, 3.75)], [rf(0.17), rf(0.17)]), k=0.04)  # crossed collar
    f.add(Tube([L(0.75, 0.7, 5.15), L(0.45, -0.2, 4.4)], [rf(0.17), rf(0.17)]), k=0.04)
    f.add(Tube([L(0.3, 0, 3.45), L(0.45, 0, 4.05)], [0.95, 0.92]), k=0.1)  # obi sash, a wide band round the waist
    hc = L(0.95, -0.1, 6.0)
    f.add(Tube([L(0.75, 0, 5.1), hc - up * 0.35], [rf(0.33), rf(0.3)]), k=0.1)  # neck
    f.add(Sphere(hc, 0.62), k=0.15)
    lk = _n(look)
    f.add(Ellipsoid(hc + lk * 0.6 - up * 0.02, (0.14, 0.14, 0.2)), k=0.05)  # nose
    f.sub(Sphere(hc + lk * 0.58 - up * 0.3, rf(0.15) * 0.9), k=0.03)  # mouth open in a cry
    ls = _n(np.cross(up, lk))
    for sx in (-1, 1):
        f.sub(Sphere(hc + lk * 0.55 + ls * sx * 0.24 + up * 0.12, 0.09), k=0.02)  # wide eyes
    f.add(Tube([hc + up * 0.45 - lk * 0.2, hc + up * 0.75 - lk * 0.55, hc + up * 0.62 - lk * 0.85], [rf(0.2), rf(0.18), rf(0.16)]), k=0.06)  # topknot
    ra = rf(0.27)
    for sh, el, hd in ((L(0.75, -0.78, 5.0), L(0.45, -1.35, 6.0), L(0.7, -1.15, 7.1)),   # right arm flung up
                       (L(0.75, 0.78, 5.0), L(1.45, 1.15, 5.3), L(2.15, 1.0, 6.0))):     # left arm thrown forward
        f.add(Tube([sh, el, hd], [0.36, ra * 1.1, ra]), k=0.1)
        f.add(Ellipsoid((sh + el) / 2 - up * 0.35, (config.fdm_min(0.38, 0.55), config.fdm_min(0.38, 0.55), 0.6)), k=0.15)  # hanging kimono sleeve
        f.add(Sphere(hd + _n(hd - el) * 0.2, rf(0.25)), k=0.06)  # hand
    # the paper lantern he dropped, lying on its side behind him
    lc = L(-2.4, 0.9, 0.62)
    ax = _n(side + fwd * 0.4)
    f.add(Ellipsoid(lc, (0.62, 0.62, 0.62), None), k=0.05)
    f.add(Tube([lc - ax * 0.55, lc + ax * 0.55], [0.55, 0.55]), k=0.25)
    for t in (-0.45, -0.15, 0.15, 0.45):  # bamboo ribs
        f.add(Torus(lc + ax * t, ax, 0.6, rf(0.08)), k=0.02)
    for t in (-0.75, 0.75):  # lacquered rims
        f.add(Torus(lc + ax * t, ax, 0.42, rf(0.14)), k=0.03)


def build(seed=11515):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.0), config.vox(0.065))
    G = H + 0.2
    stone = Noise3(0.7, seed + 1)
    # ---- worn shrine steps with chipped, rounded edges and foot-worn treads
    for j in range(2):
        top, bot = G + 0.65 + 1.2 * j, H - 0.4  # down into the base, so no slab floats over the flagstones
        _worn_block(f, np.array([0, 5.5 + 1.6 * j, (top + bot) / 2]), (6.0, 2.4 - 0.8 * j, (top - bot) / 2), stone, seed + 10 + j)
    # ---- offering box (saisen-bako) on the top step: a slatted top over a coin hopper, iron corner bands
    ob = np.array([-1.0, 6.9, G + 1.85])
    f.add(Box(ob + np.array([0, 0, 0.75]), (1.6, 0.8, 0.75), 0.08), k=0.04)
    f.sub(Box(ob + np.array([0, 0, 1.5]), (1.35, 0.6, 0.3), 0.05), k=0.02)  # hopper under the slats
    for x in np.linspace(-1.05, 1.05, 5):
        f.add(Box(ob + np.array([x, 0, 1.42]), (config.fdm_pick(0.2, 0.45), 0.62, config.fdm_pick(0.2, 0.45)), 0.04, rot_matrix(0, 45, 0)), k=0.01)  # slats, set on edge
    for sx in (-1, 1):
        f.add(Box(ob + np.array([sx * 1.55, 0, 0.75]), (0.1, 0.84, 0.79), 0.03), k=0.01)  # iron end bands
    f.add(Func(lambda X, Y, Z: np.maximum(np.abs(Y - (ob[1] - 0.8)) - 0.05, np.maximum(np.abs(X - ob[0]) - 1.3, np.abs(Z - (ob[2] + 0.75)) - 0.12)),
               ob + np.array([-1.4, -1.0, 0.5]), ob + np.array([1.4, -0.6, 1.0])), k=0.01)  # carved band on the front
    # ---- stone lantern
    sl = np.array([4.5, 2.0, G])
    f.add(Box(sl + np.array([0, 0, 0.4]), (1.3, 1.3, 0.45), 0.1), k=0.05)
    f.add(Tube([sl + np.array([0, 0, 0.8]), sl + np.array([0, 0, 4.2])], [0.6, 0.5]), k=0.05)
    f.add(Box(sl + np.array([0, 0, 4.4]), (1.0, 1.0, config.fdm_min(0.25, 0.5)), 0.05), k=0.05)
    f.add(Box(sl + np.array([0, 0, 5.3]), (0.85, 0.85, 0.7), 0.1), k=0.05)  # firebox
    if config.FDM:
        f.sub(Box(sl + np.array([0, -0.95, 5.3]), (0.4, 0.3, 0.4), 0.05), k=0.02)  # light window, a recess
    else:
        f.sub(Box(sl + np.array([0, -0.7, 5.3]), (0.45, 0.4, 0.45), 0.05), k=0.02)  # light window
    f.add(Func(lambda X, Y, Z: np.maximum(np.maximum(np.abs(X - sl[0]), np.abs(Y - sl[1])) - (1.6 - 1.2 * np.clip((Z - sl[2] - 6.4) / 0.8, 0, 1)),
                                          np.maximum(sl[2] + (5.4 if config.FDM else 6.0) - Z, Z - sl[2] - 7.0)),
               sl + np.array([-1.8, -1.8, 5.9]), sl + np.array([1.8, 1.8, 7.1])), k=0.05)  # roof
    f.add(Sphere(sl + np.array([0, 0, 7.3]), 0.4), k=0.05)  # finial
    # ---- tipped oil jar and spilt oil on the step
    oj = np.array([-3.5, 5.0, G + 1.3])
    ax = _n(np.array([1.0, -0.4, 0.1]))
    f.add(Tube([oj - ax * 0.8, oj + ax * 0.6], [0.8, 0.7]), k=0.2)
    f.add(Tube([oj + ax * 0.6, oj + ax * 1.2], [rf(0.45), rf(0.5)]), k=0.1)
    f.add(Ellipsoid(oj + ax * 2.0 + np.array([0, 0, -0.55]), (1.3, 0.9, 0.4)), k=0.1)  # spilt oil
    # ---- the trail of fire: a thin core twisting up from the ground, wound with three flickering strands that
    # spiral round it and shed licks of flame streaming back as the fireball flies forward (-Y)
    fc = np.array([-2.0, -2.0, G + 9.0])
    tb = np.array([2.0, 0.5, G])
    T = spline([tb, tb + np.array([-0.6, -0.4, 2.0]), tb + np.array([0.4, -0.8, 4.0]), tb + np.array([-0.6, -1.4, 6.0]), fc + np.array([0.3, 0.6, -1.5])], 6)
    n = len(T)
    f.add(Tube(T, [rf(0.35) + 0.45 * (i / (n - 1)) ** 1.5 for i in range(n)]), k=0.3)
    back = np.array([0, 1.0, 0.45])
    for s in range(3):
        P, rs = [], []
        for i in range(n):
            t = i / (n - 1)
            tg = _n(T[min(i + 1, n - 1)] - T[max(i - 1, 0)])
            u = _n(np.cross(tg, np.array([1.0, 0, 0])))
            v = np.cross(tg, u)
            a = 2 * math.pi * (s / 3 + 2.2 * t)
            rr = 0.2 + 0.45 * t
            P.append(T[i] + (u * math.cos(a) + v * math.sin(a)) * rr)
            rs.append(max(rf(0.22), 0.15 + 0.3 * t * (0.8 + 0.2 * math.sin(9 * t + s))))
        f.add(Tube(P, rs), k=0.2)
        for i in range(6, n - 3, 5):  # licks peeling off the strand
            t = i / (n - 1)
            out = _n(P[i] - T[i])
            tg = _n(T[min(i + 1, n - 1)] - T[i - 1])
            _lick(f, P[i], out + back * 0.4, back, 0.8 + 1.2 * t, 0.3 + 0.35 * t, np.cross(tg, out), rng, k=0.15)
    # ---- the fireball, its surface flickering, ringed by tongues of flame sweeping back and up
    flick = Noise3(0.55, seed + 2)
    f.add(Displace(Sphere(fc, 2.0), lambda X, Y, Z: 0.12 * flick(X, Y, Z), 0.12), k=0.5)
    for j in range(14):  # outer ring of broad licks streaming back and up from the rim of the ball
        a = j * 2 * math.pi / 14 + 0.2
        rad = np.array([math.cos(a), 0.0, math.sin(a)])
        tan = np.array([math.sin(a), 0.0, -math.cos(a)])
        root = fc + _n(rad + np.array([0, 0.4, 0])) * 1.7
        up_bias = 0.5 + 0.5 * max(0.0, math.sin(a))  # longer licks over the crown
        L = (1.4 + 1.2 * up_bias) * (0.85 + 0.3 * rng.uniform())
        _lick(f, root, rad * 0.55 + np.array([0, 0.8, 0.25 + 0.3 * up_bias]), back + np.array([0, 0, 0.3 * up_bias]), L, 0.8, tan, rng, k=0.3)
    for j in range(11):  # inner ring of short licks framing the face
        a = j * 2 * math.pi / 11 + 0.5
        rad = np.array([math.cos(a), 0.0, math.sin(a)])
        tan = np.array([math.sin(a), 0.0, -math.cos(a)])
        root = fc + _n(rad * 1.0 + np.array([0, -0.35, 0])) * 1.8
        _lick(f, root, rad * 0.8 + np.array([0, 0.5, 0.2]), back, 0.9 + 0.4 * rng.uniform(), 0.55, tan, rng, k=0.25)
    for j in range(6):  # licks streaming off the back of the ball
        a = j * 2 * math.pi / 6 + 0.3
        rad = np.array([math.cos(a), 0.0, math.sin(a)])
        tan = np.array([math.sin(a), 0.0, -math.cos(a)])
        root = fc + _n(rad * 0.55 + np.array([0, 1.0, 0])) * 1.75
        _lick(f, root, rad * 0.3 + np.array([0, 1.0, 0.35]), back, 1.3 + 0.5 * rng.uniform(), 0.7, tan, rng, k=0.3)
    for j in range(5):  # a crown of tall licks flaring up off the top
        a = math.radians(60 + 15 * j)
        root = fc + np.array([math.cos(a) * 1.5, 0.6, math.sin(a) * 1.5])
        _lick(f, root, np.array([math.cos(a) * 0.5, 0.5, 1.0]), back, 2.3 + 0.6 * rng.uniform(), 0.7, (math.sin(a), 0, -math.cos(a)), rng, k=0.3, wav=0.12)
    # ---- the old woman's face: aged and anguished, brows drawn up in the middle, deep furrows, hollow cheeks,
    # a gaping toothless mouth with one snaggle tooth
    fa = fc + np.array([0, -1.7, 0])
    f.add(Ellipsoid(fa, (1.3, 0.6, 1.45)), k=0.3)
    g = config.fdm_pick(0.08, 0.12)

    def sp(x, z, depth=0.0):
        """Point on the face surface at (x, z) relative to its centre, pushed in by depth."""
        q = f.surface_point(fa + np.array([x, 0.3, z]), (0, -1, 0), 3.0)
        return (q if q is not None else fa + np.array([x, -0.6, z])) + np.array([0, depth, 0])

    for sx in (-1, 1):  # brow ridges drawn up toward the middle in anguish
        f.add(Tube([sp(sx * 0.85, 0.42), sp(sx * 0.45, 0.55), sp(sx * 0.12, 0.72)], [rf(0.14), rf(0.15), rf(0.13)]), k=0.06)
    for z in (0.95, 1.12):  # forehead furrows, bowed up in the middle
        f.sub(Tube(spline([sp(-0.75, z - 0.12, 0.05), sp(0, z + 0.05, 0.05), sp(0.75, z - 0.12, 0.05)], 4), [g] * 9), k=0.02)
    f.sub(Tube([sp(0.1, 0.85, 0.05), sp(0.05, 0.55, 0.05)], [g, g]), k=0.02)  # frown line between the brows
    f.sub(Tube([sp(-0.1, 0.85, 0.05), sp(-0.05, 0.55, 0.05)], [g, g]), k=0.02)
    for sx in (-1, 1):
        f.sub(Sphere(sp(sx * 0.42, 0.28, 0.12), 0.2), k=0.05)  # deep-set eye sockets
        f.add(Tube([sp(sx * 0.25, 0.3, 0.06), sp(sx * 0.42, 0.24, 0.07), sp(sx * 0.6, 0.31, 0.06)], [rf(0.07), rf(0.08), rf(0.07)]), k=0.02)  # screwed-up lids
        for dz in (0.05, 0.22, 0.38):  # crow's feet
            f.sub(Tube([sp(sx * 0.7, 0.28, 0.03), sp(sx * 0.98, 0.28 + dz - 0.2, 0.03)], [g * 0.8, g * 0.8]), k=0.01)
        f.sub(Ellipsoid(sp(sx * 0.62, -0.35, 0.05), (0.26, 0.2, 0.38)), k=0.12)  # hollow cheeks
        f.sub(Tube(spline([sp(sx * 0.22, 0.0, 0.03), sp(sx * 0.48, -0.45, 0.03), sp(sx * 0.5, -0.95, 0.03)], 4), [g] * 9), k=0.02)  # nasolabial folds
        f.add(Ellipsoid(sp(sx * 0.66, 0.08, 0.02), (0.22, 0.12, 0.13)), k=0.08)  # cheekbones
    f.add(Tube(spline([sp(0, 0.35, 0.1), sp(0, 0.05, -0.35), sp(0, -0.25, -0.3)], 2), [rf(0.18), rf(0.24), rf(0.22), rf(0.2), rf(0.18)]), k=0.06)  # hooked nose
    mo = sp(0, -0.68, 0.0)
    f.sub(Ellipsoid(mo + np.array([0, 0.25, 0]), (0.42, 0.45, 0.36)), k=0.05)  # gaping mouth
    for sx in (-1, 1):
        f.sub(Ellipsoid(mo + np.array([sx * 0.38, 0.15, -0.14]), (0.12, 0.25, 0.1)), k=0.03)  # corners dragged down
    f.add(Torus(mo + np.array([0, 0.08, 0]), (0, 1, 0.15), 0.4, rf(0.09)), k=0.04)  # thin, puckered lips
    f.add(Cone(mo + np.array([0.15, 0.08, 0.36]), mo + np.array([0.17, 0.05, 0.08]), rf(0.1), rf(0.06)), k=0.02)  # the one snaggle tooth
    f.add(Ellipsoid(sp(0, -1.2, -0.05), (0.38, 0.25, 0.25)), k=0.1)  # pointed chin
    for j in range(7):  # lank wisps of hair streaming back into the flames
        a = math.radians(-75 + 25 * j)
        p = fa + np.array([1.15 * math.sin(a), 0.25, 1.05 * math.cos(a) * 0.9])
        f.add(Tube(spline([p, p + np.array([0.45 * math.sin(a), 1.0, 0.45]), p + np.array([0.6 * math.sin(a), 2.0, 0.55])], 2), [rf(0.3), rf(0.28), rf(0.26), rf(0.24), rf(0.2)]), k=0.08)
    # ---- a frightened villager fleeing from it toward the front right
    _villager(f, np.array([5.6, -5.4, G]), (0.8, -0.6, 0), (-0.55, -0.75, 0.25), rf)
    HEAD_TOP = float(fc[2] + 4.6 - H)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the fireball's flames above the base top."""
    return HEAD_TOP
