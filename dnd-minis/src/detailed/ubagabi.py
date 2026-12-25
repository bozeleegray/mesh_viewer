"""Ubagabi, Small, 25 mm base: the old woman's fire of Japanese (Kawachi) folklore, the ghost of an old woman who stole
lamp oil from the Hiraoka shrine, who now flies at night as a fireball with her wrinkled face in the flames. A
fireball with an old woman's anguished face flares up from beside the shrine's stone lantern on a twisting trail of
flame, the oil jar she stole tipped over on the worn shrine steps, a villager fleeing from it.

Built directly as one signed-distance field in the 25 mm frame: two worn shrine steps (rounded, weathered slabs
with dished treads, chipped nosings and slab joints) carrying an offering box (saisen-bako) and the tipped oil jar,
and a stone lantern (toro) with a firebox and roof. The fireball is drawn back into a flickering comet's plume ringed
with broad-rooted, fast-tapering tongues of flame that swirl round it as they stream back; it rises on a twisting
flame trail (a flickering core wrapped in three spiralling strands, licks peeling off it and flames licking up where
it meets the flagstones). The old woman's face: an anguished brow with omega-shaped forehead furrows and frown
lines, eyes squeezed shut in sunken sockets with bags and crow's feet, deep nasolabial folds and cheek wrinkles,
sagging jowls, a hooked nose, a lipped mouth wrenched wide open and a dropped chin; wisps of hair stream back into
the flames. A frightened villager (about 7 mm tall, in scale with the lantern) runs off towards the front, arms
flung up, looking back over his shoulder, his paper lantern dropped behind him.

FDM: the field grows by 0.2 mm before the base clip; the face's wrinkles, eye sockets and mouth are cut after the
growth so they survive it.

Base (flagstone): a shrine precinct.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, frame
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Ubagabi", "diam": 25.0, "size": "S", "height": 14.0, "color": (210, 120, 60)}
TAGS = {"category": "monster", "race": "ubagabi", "creature_type": "undead", "role": "fire ghost",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["fireball", "old woman's face", "flame trail", "shrine lantern", "shrine steps", "offering box",
                     "stolen oil", "fleeing villager", "dropped paper lantern"],
        "pose": "flaring up beside a stone lantern"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _cubic(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def lick(f, p0, d0, length, r0, rng, curl, fork=True, n=12, k=0.3, tips=None):
    """A licking flame: a broad root sweeping into a flickering S-curve and tapering fast to a sharp tip, one hard
    union along its length (no beads), with an optional side fork two-thirds of the way up."""
    p0, d0, cu = np.asarray(p0, float), _n(d0), _n(curl)
    cr = np.cross(d0, cu)
    side = _n(cr) if np.linalg.norm(cr) > 1e-3 else np.array([1.0, 0, 0])
    wob = rng.uniform(0.25, 0.45) * (1 if rng.uniform() < 0.5 else -1)
    ctrl = [p0, p0 + d0 * length * 0.35 + side * wob * length * 0.5,
            p0 + _n(d0 * 0.6 + cu * 0.4) * length * 0.7 - side * wob * length * 0.3,
            p0 + _n(d0 * 0.35 + cu * 0.65) * length]
    ts = np.linspace(0, 1, n)
    pts = [_cubic(ctrl, t) for t in ts]
    tip = config.fdm_pick(0.26, 0.32)  # resin: a fine point on the last segment only
    rs = [tip + (r0 - tip) * (1 - t) ** 1.3 for t in ts]
    f.add(Tube(pts, rs), k=k)
    if tips is not None:
        tips.append(pts[-1])
    if fork and length > 2.0:
        j = int(n * 0.55)
        fd = _n((pts[j + 1] - pts[j]) + side * (0.9 if wob < 0 else -0.9))
        lick(f, pts[j], fd, length * 0.42, rs[j] * 0.95, rng, curl, fork=False, n=8, k=0.15, tips=tips)


def build(seed=11515):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rng = np.random.default_rng(seed)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), config.vox(0.065))
    G = H + 0.2
    up = np.array([0, 0, 1.0])
    # ---- worn shrine steps: rounded, weathered slabs with dished treads, chipped nosings and joints
    steps = [(np.array([0, 5.5, G + 0.3]), (6.0, 2.4, 0.35)), (np.array([0, 7.1, G + 0.9]), (6.0, 1.6, 0.95))]
    wear = Noise3(0.9, seed + 3)
    for c, e in steps:
        f.add(Displace(Box(c, e, 0.32), lambda X, Y, Z: 0.07 * wear(X, Y, Z), 0.08), k=0.03)
    for c, e in steps:
        top, front = c[2] + e[2], c[1] - e[1]
        f.sub(Ellipsoid(np.array([0.3, front + 1.3, top + 0.55]), (3.6, 1.0, 0.62)), k=0.3)  # tread dished by feet
        for x in (-4.6, -2.6, 0.9, 3.9, 5.3):  # chipped nosing
            x = x + rng.uniform(-0.4, 0.4)
            f.sub(Sphere(np.array([x, front + 0.05, top + 0.05]), rng.uniform(0.28, 0.42)), k=0.06)
    for x in (-1.5, 2.7):  # joints between the slabs: across the lower tread and down its riser
        f.sub(Box(np.array([x, 4.3, G + 0.67]), (0.07, 1.2, 0.14)), k=0.02)
        f.sub(Box(np.array([x, 3.1, G + 0.3]), (0.07, 0.14, 0.32)), k=0.02)
    for x in (-2.4, 3.3):  # and across the upper tread and its riser
        f.sub(Box(np.array([x, 7.1, G + 1.87]), (0.07, 1.6, 0.14)), k=0.02)
        f.sub(Box(np.array([x, 5.5, G + 1.25]), (0.07, 0.14, 0.6)), k=0.02)
    # ---- offering box (saisen-bako) on the upper step: slatted top, rim, banded front, iron corner plates
    ob = np.array([0.9, 7.1, G + 1.85])
    f.add(Box(ob + np.array([0, 0, 0.62]), (1.25, 0.8, 0.62), 0.08), k=0.03)
    f.add(Box(ob + np.array([0, 0, 1.12]), (1.33, 0.88, 0.22), 0.06), k=0.04)  # top rim
    f.sub(Box(ob + np.array([0, 0, 1.34]), (1.05, config.fdm_pick(0.17, 0.3), 0.2)), k=0.02)  # the coin slot between two broad slats
    f.add(Box(ob + np.array([0, -0.8, 0.62]), (1.27, 0.08, 0.12), 0.03), k=0.02)  # front band
    for sx in (-1, 1):
        f.add(Box(ob + np.array([sx * 1.1, -0.8, 0.62]), (0.18, 0.1, 0.58), 0.03), k=0.02)  # corner plates
    # ---- stone lantern
    sl = np.array([4.5, 2.0, G])
    f.add(Box(sl + np.array([0, 0, 0.4]), (1.3, 1.3, 0.45), 0.1), k=0.05)
    f.add(Tube([sl + np.array([0, 0, 0.8]), sl + np.array([0, 0, 4.2])], [0.6, 0.5]), k=0.05)
    f.add(Box(sl + np.array([0, 0, 4.45]), (1.0, 1.0, 0.33), 0.05), k=0.05)
    f.add(Box(sl + np.array([0, 0, 5.3]), (0.85, 0.85, 0.7), 0.1), k=0.05)  # firebox
    f.sub(Box(sl + np.array([0, -0.7, 5.3]), (0.3, 0.4, 0.42), 0.05), k=0.02)  # light window
    f.add(Func(lambda X, Y, Z: np.maximum(np.maximum(np.abs(X - sl[0]), np.abs(Y - sl[1])) - (1.6 - 1.2 * np.clip((Z - sl[2] - 6.6) / 0.6, 0, 1)),
                                          np.maximum(sl[2] + 5.95 - Z, Z - sl[2] - 7.2)),
               sl + np.array([-1.8, -1.8, 5.85]), sl + np.array([1.8, 1.8, 7.3])), k=0.05)  # roof
    f.add(Sphere(sl + np.array([0, 0, 7.5]), 0.4), k=0.05)  # finial
    # ---- tipped oil jar and spilt oil on the step
    oj = np.array([-3.5, 5.0, G + 1.3])
    ax = _n(np.array([1.0, -0.4, 0.1]))
    f.add(Tube([oj - ax * 0.8, oj + ax * 0.6], [0.8, 0.7]), k=0.2)
    f.add(Tube([oj + ax * 0.6, oj + ax * 1.2], [0.45, 0.5]), k=0.1)
    f.add(Ellipsoid(oj + ax * 2.0 + np.array([0, 0, -0.55]), (1.3, 0.9, 0.4)), k=0.1)  # spilt oil
    # ---- the fireball, flying forward, its flames streaming back and up
    fc = np.array([-2.0, -2.0, G + 9.0])
    back = _n(np.array([0, 1.0, 0.45]))
    tips = []
    flick = Noise3(0.8, seed + 5)
    f.add(Displace(Sphere(fc, 2.2), lambda X, Y, Z: 0.12 * flick(X, Y, Z), 0.15), k=0.5)
    plume = 3.4  # the ball drawn back into a comet's plume of fire
    pfl = Noise3(0.55, seed + 9)
    f.add(Displace(Cone(fc + back * 0.6, fc + back * plume, 1.85, 0.75), lambda X, Y, Z: 0.22 * pfl(X, Y, Z), 0.26), k=0.6)
    # ---- the flame trail: a twisting, flickering tail from the flagstones up into the back of the ball
    tb = np.array([2.2, 0.6, G - 0.3])
    T1 = fc + _n(np.array([0, 1.0, -0.75])) * 1.4
    T = spline([tb, tb + np.array([-0.3, -0.6, 1.9]), np.array([1.3, -1.5, G + 3.7]), np.array([0.2, -0.8, G + 5.5]),
                np.array([-1.2, -0.6, G + 6.9]), T1], 6)
    nT = len(T)
    rT = [0.6 + 0.9 * (i / (nT - 1)) ** 1.3 for i in range(nT)]
    tflick = Noise3(0.6, seed + 7)
    f.add(Displace(Tube(T, rT), lambda X, Y, Z: 0.16 * tflick(X, Y, Z), 0.2), k=0.4)
    for s in range(3):  # three strands of fire twisting round the trail
        pts, rs = [], []
        for i in range(1, nT - 1):
            u = i / (nT - 1)
            tg = _n(T[i + 1] - T[i - 1])
            a1, a2, _w = frame(tg)
            a = 2 * math.pi * s / 3 + 3.2 * math.pi * u
            pts.append(T[i] + (math.cos(a) * a1 + math.sin(a) * a2) * rT[i] * 0.8)
            rs.append(0.3 + 0.32 * u)
        f.add(Tube(pts, rs), k=0.2)
    for j, u in enumerate((0.18, 0.3, 0.42, 0.55, 0.66, 0.78, 0.88)):  # licks peeling up and back off the trail
        i = int(u * (nT - 1))
        a1, a2, _w = frame(_n(T[i + 1] - T[i - 1]))
        a = 2.4 * j + 0.5
        e = math.cos(a) * a1 + math.sin(a) * a2
        lick(f, T[i] + e * rT[i] * 0.7, _n(e + up * 0.8 + back * 0.4), rng.uniform(1.3, 2.2) * (0.7 + 0.6 * u),
             0.35 + 0.35 * u, rng, curl=back * 0.6 + up, fork=False, n=9, k=0.2)
    for j in range(5):  # flames licking up where the trail touches the flagstones
        a = 2 * math.pi * j / 5 + 0.4
        d = np.array([math.cos(a), math.sin(a), 0.0])
        lick(f, tb + d * 0.6 + up * 0.5, d * 0.5 + up, rng.uniform(1.0, 1.6), 0.4, rng, curl=d * 0.4 + up, fork=False, n=8, k=0.25)
    # ---- flame tongues sweeping back off the ball: a ring behind the face and a crown over it
    xa = np.array([1.0, 0, 0])
    za = _n(np.cross(back, xa))
    for j in range(14):  # broad-rooted tongues of different lengths, fanning off the plume and flickering back
        u = 0.08 + 0.7 * ((j * 0.618) % 1.0)
        a = 2 * math.pi * j / 14 * 3 + rng.uniform(-0.3, 0.3)
        e = math.cos(a) * xa + math.sin(a) * za
        rad = 2.05 + (0.75 - 2.05) * u
        root = fc + back * plume * u + e * rad * 0.8
        ln = rng.uniform(1.5, 2.9) * (1.15 if math.sin(a) > 0 else 0.85)
        tw = np.cross(back, e)  # swirl: each tongue twists round the plume as it streams back
        lick(f, root, _n(e * 0.9 + back * 0.45), ln, 0.75 + 0.5 * (1 - u), rng, curl=_n(back * 0.6 + up * 0.45 + tw * 0.65), k=0.25, tips=tips)
    lick(f, fc + back * (plume - 0.6), back, 2.6, 0.75, rng, curl=_n(back + up * 0.8), k=0.3, tips=tips)  # the plume's tip
    for j in range(3):  # flames rising off the crown
        a = math.radians(-35 + 35 * j)
        e = _n(np.array([math.sin(a), 0.6, math.cos(a)]))
        lick(f, fc + e * 1.8, _n(e * 0.4 + up * 0.5 + back * 0.7), rng.uniform(2.0, 2.8), 0.8, rng, curl=_n(back + up * 0.5), k=0.25, tips=tips)
    # ---- the old woman's face: aged and anguished
    fa = fc + np.array([0, -1.75, -0.1])
    rx, ry, rz = 1.45, 0.75, 1.6
    f.add(Ellipsoid(fa, (rx, ry, rz)), k=0.35)

    def fs(x, z, d=0.0):
        """Point on the front of the face at (x, z) from its centre, d inward."""
        t = max(1.0 - (x / rx) ** 2 - (z / rz) ** 2, 0.03)
        return fa + np.array([x, -ry * math.sqrt(t) + d, z])

    late = []  # the face's cuts go in after the FDM growth, so the wrinkles and the mouth survive it

    def groove(xz, r, d=0.03, k=0.035):
        d = d - config.fdm_pick(0.0, 0.2)  # cut from the grown surface
        late.append((Tube([fs(x, z, d) for x, z in xz], [r] * len(xz)), k))

    gr = config.fdm_pick(0.085, 0.11)
    for z0 in (0.98, 1.32):  # forehead furrows, pulled up in the middle by the anguished brow
        groove([(x, z0 + 0.12 * math.cos(math.pi * x / 1.9) - 0.04 * x * x) for x in np.linspace(-0.95, 0.95, 9)], gr)
    for sx in (-1, 1):
        groove([(sx * 0.12, 0.5), (sx * 0.15, 0.68), (sx * 0.1, 0.88)], gr * 0.9)  # furrows between the brows
        f.add(Tube([fs(sx * 0.12, 0.7, -0.1), fs(sx * 0.5, 0.6, -0.12), fs(sx * 0.95, 0.38, -0.08)],
                   [0.17, 0.16, 0.13]), k=0.06)  # brow ridge, the inner end drawn up
        late.append((Ellipsoid(fs(sx * 0.52, 0.3, config.fdm_pick(0.02, -0.15)), (0.34, 0.24, 0.21)), 0.06))  # sunken eye socket
        groove([(sx * 0.27, 0.33), (sx * 0.5, 0.27), (sx * 0.76, 0.31)], gr, d=0.08)  # eye squeezed shut
        groove([(sx * 0.3, 0.06), (sx * 0.52, 0.0), (sx * 0.78, 0.08)], gr * 0.85)  # bag under the eye
        for dz in (-0.12, 0.05, 0.22):  # crow's feet
            groove([(sx * 0.88, 0.28 + dz * 0.5), (sx * 1.15, 0.28 + dz * 1.3)], gr * 0.85)
        groove([(sx * 0.27, -0.08), (sx * 0.52, -0.45), (sx * 0.62, -0.85), (sx * 0.55, -1.2)], gr * 1.1)  # nasolabial fold
        groove([(sx * 0.85, -0.15), (sx * 1.0, -0.5), (sx * 1.02, -0.85)], gr * 0.9)  # cheek wrinkle
        f.add(Ellipsoid(fs(sx * 0.78, -1.05, 0.15), (0.32, 0.25, 0.4)), k=0.15)  # sagging jowl
        f.add(Ellipsoid(fs(sx * 0.17, -0.2, -0.05), (0.14, 0.13, 0.12)), k=0.06)  # nostril wing
    f.add(Tube(spline([fs(0, 0.45, -0.05), fs(0, 0.05, -0.42), fs(0, -0.22, -0.32)], 3), [0.2, 0.22, 0.25, 0.26, 0.24, 0.22, 0.2]), k=0.06)  # hooked nose
    # the gaping mouth: a lipped oval wrenched open, deep into the fire
    mc = fs(0, -0.75)
    f.add(Torus(mc + np.array([0, 0.05, 0]), (0, 1, 0), 0.47, config.fdm_pick(0.13, 0.15)), k=0.08)  # lips
    late.append((Ellipsoid(mc + np.array([0, 0.25, 0]), (0.4, 0.75, 0.5)), 0.06))
    late.append((Sphere(mc + np.array([0, 0.85, -0.05]), 0.35), 0.1))  # throat
    f.add(Ellipsoid(fs(0, -1.42, -0.05), (0.42, 0.3, 0.3)), k=0.12)  # dropped, pointed chin
    groove([(-0.3, -1.25), (0, -1.3), (0.3, -1.25)], gr * 0.8)  # crease under the lip
    for j in range(6):  # wisps of hair streaming back off the brow into the flames
        a = math.radians(-70 + 28 * j)
        p = fa + np.array([1.15 * math.sin(a), 0.25, 1.05 * math.cos(a) * 0.95])
        f.add(Tube(spline([p, p + np.array([0.45 * math.sin(a), 1.0, 0.55]), p + np.array([0.7 * math.sin(a), 2.0, 0.75])], 3),
                   [0.3, 0.29, 0.28, 0.27, 0.26, 0.25, config.fdm_pick(0.22, 0.25)]), k=0.08)
    # ---- a frightened villager fleeing from it, looking back over his shoulder (for scale)
    v0 = np.array([5.7, -5.9, G - 0.25])
    fw = _n(np.array([0.55, -0.85, 0]))
    L = np.cross(up, fw)
    lean = _n(up + fw * 0.35)
    P = v0 + up * 3.25 + fw * 0.15  # hips
    C = P + lean * 2.0  # chest
    N = C + lean * 0.55
    hd = N + up * 0.55 + fw * 0.05
    rl = config.fdm_pick(0.34, 0.34)
    for side, A, toe, K in ((1, v0 + fw * 1.55 + L * 0.35 + up * 0.55, v0 + fw * 2.25 + L * 0.35 + up * 0.25, None),
                            (-1, v0 - fw * 1.45 - L * 0.35 + up * 0.75, v0 - fw * 1.0 - L * 0.35 + up * 0.25, None)):
        Hp = P + L * side * 0.38
        if side == 1:  # leading leg: knee up and forward
            K = Hp + fw * 1.35 - up * 1.1
        else:  # trailing leg pushing off: knee back, heel raised
            K = Hp - fw * 0.75 - up * 1.45
        f.add(Tube([Hp, K, A], [0.46, 0.37, rl]), k=0.08)
        f.add(Tube([A - fw * 0.15, toe], [0.3, 0.26]), k=0.06)  # foot
    f.add(Cone(P - up * 0.6, C, 0.78, 0.82), k=0.2)  # body in a short work coat
    f.add(Torus(P + lean * 0.5, lean, 0.62, 0.2), k=0.06)  # sash
    f.add(Cone(P + lean * 0.1, P - up * 1.05 - fw * 0.2, 0.86, 1.0), k=0.15)  # coat skirt flaring as he runs
    f.add(Tube([C + lean * 0.2, hd], [0.32, 0.32]), k=0.1)  # neck
    for side in (1, -1):
        S = C + L * side * 0.75 + lean * 0.15
        if side == 1:  # left arm flung forward as he runs
            E, W = S + fw * 0.9 + up * 0.2 + L * 0.2, S + fw * 1.8 + up * 0.75 + L * 0.25
        else:  # right arm thrown up and back against the fire
            E, W = S - fw * 0.5 + up * 0.85 - L * 0.4, S - fw * 0.45 + up * 1.9 - L * 0.3
        f.add(Tube([S, E, W], [0.36, rl, rl]), k=0.1)
        f.add(Sphere(W + _n(W - E) * 0.25, 0.32), k=0.06)  # hand
    fd = _n(-fw * 0.55 - L * 0.85 + up * 0.15)  # face turned back toward the fireball
    f.add(Sphere(hd, 0.62), k=0.1)
    f.add(Ellipsoid(hd + fd * 0.55 - up * 0.08, (0.12, 0.12, 0.16)), k=0.05)  # nose
    f.sub(Sphere(hd + fd * 0.62 - up * 0.32, config.fdm_pick(0.14, 0.18)), k=0.03)  # mouth open in a cry
    f.add(Tube([hd + up * 0.5 - fd * 0.4, hd + up * 0.66 + fd * 0.12], [0.18, 0.17]), k=0.05)  # topknot folded forward on the crown
    # his paper lantern, dropped behind him
    dl = v0 - fw * 2.7 + L * 1.25 + np.array([0, 0, 0.55])
    lax = _n(L + fw * 0.3)
    lw = _n(np.cross(up, lax))
    f.add(Ellipsoid(dl, (0.65, 0.48, 0.48), np.column_stack([lax, lw, np.cross(lax, lw)])), k=0.05)
    for t in (-0.42, 0.42):
        f.add(Tube([dl + lax * t, dl + lax * t * 1.25], [0.36, 0.36]), k=0.02)  # rims
    HEAD_TOP = float(max(p[2] for p in tips) - H)
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
    for prim, k in late:
        f.sub(prim, k=k)
    # ---- clip to the base
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 0.3]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the fireball's flames above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ubagabi.py",
#  "items": [
#   {"id": "detail:ubagabi", "name": "Ubagabi", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 14.0, "preview": "dnd-minis/previews/detail/ubagabi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["temple"],
#     "features": ["dropped paper lantern", "fireball", "flame trail", "fleeing villager", "offering box", "old woman's face", "shrine lantern", "shrine steps", "stolen oil"],
#     "origin": ["japanese"],
#     "pose": ["flaring up beside a stone lantern"],
#     "race": ["ubagabi"],
#     "role": ["fire ghost"]}}
#  ]}
# ///
