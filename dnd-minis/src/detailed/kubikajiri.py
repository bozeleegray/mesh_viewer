"""Kubikajiri, Medium, 25 mm base: the head-gnawer of Japanese folklore, a yokai said to be the restless ghost of one
buried without a head, which roams graveyards at night digging up the dead in search of its own head and gnawing on
the skulls it finds. A gaunt, hunched figure in a torn white burial kimono crouches on a dug-up grave mound
beside a toppled gravestone, an inscribed grave marker and sotoba planks, a skull clutched to its mouth in long bony
fingers, its eyes wild under lank, tangled hair.

Built directly as one signed-distance field in the 25 mm frame: a dug-up grave mound with spilled earth and a hole;
the kubikajiri: a gaunt crouching figure with a bony spine and ribs, long thin arms with long fingers holding a
skull to its mouth, knobbly knees and long feet; a torn burial kimono (katabira) thickened over the back and the
left shoulder and sleeve, slipped off the right shoulder, falling behind the haunches to a hem torn into tongues;
the head thrust forward, pitched down and rolled to its right so the hollow-cheeked face with wild eyes and a gaping
mouth shows above the skull whose crown it gnaws; lank, tangled strands of hair parted on the crown and hanging
straight down; a toppled stone gravestone, a grave marker (haka) behind the dug hole with a carved inscription
(山田之墓), leaning sotoba planks, a stone toro lantern (base, ringed pole, platform, firebox with fire windows,
roof with upturned corners, jewel) and scattered bones.

Base (rocky): a night graveyard.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix, smin
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Kubikajiri", "diam": 25.0, "size": "M", "height": 13.0, "color": (190, 185, 170)}
TAGS = {"category": "monster", "race": "kubikajiri", "creature_type": "undead", "role": "graveyard ghoul",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["gaunt ghoul", "torn burial kimono", "lank tangled hair", "gnawing a skull", "graveyard", "inscribed grave marker", "stone lantern"],
        "pose": "crouched on a dug-up grave gnawing a skull"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _tube(pts, r0, r1=None):
    r1 = r0 if r1 is None else r1
    return Tube(pts, list(np.linspace(r0, r1, len(pts))))


def _skull(f, c, fwd, s, rf):
    fwd = _n(fwd)
    side = _n(np.cross(fwd, np.array([0, 0, 1.0])))
    up = _n(np.cross(side, fwd))
    f.add(Sphere(c, 0.75 * s), k=0.1)
    f.add(Ellipsoid(c + fwd * 0.4 * s - up * 0.45 * s, (0.45 * s, 0.4 * s, 0.3 * s), np.stack([side, fwd, up], 1)), k=0.08)  # jaw
    for sx in (-1, 1):
        f.sub(Sphere(c + fwd * 0.62 * s + side * sx * 0.34 * s + up * 0.08 * s, max(0.2 * s, 0.17)), k=0.03)  # sockets


# carved inscription on the grave marker, one column read top to bottom: 山 田 之 墓 ("grave of Yamada"),
# strokes as (x0, z0, x1, z1) in a character cell of half-size 1
GLYPHS = (
    ((0, 0.9, 0, -0.8), (-0.8, 0.35, -0.8, -0.8), (0.8, 0.35, 0.8, -0.8), (-0.8, -0.8, 0.8, -0.8)),  # 山
    ((-0.8, 0.8, 0.8, 0.8), (0.8, 0.8, 0.8, -0.8), (0.8, -0.8, -0.8, -0.8), (-0.8, -0.8, -0.8, 0.8),
     (0, 0.8, 0, -0.8), (-0.8, 0, 0.8, 0)),  # 田
    ((-0.05, 0.95, 0.2, 0.62), (-0.7, 0.35, 0.65, 0.35), (0.65, 0.35, -0.55, -0.45), (-0.55, -0.45, 0.95, -0.8)),  # 之
    ((-0.9, 0.7, 0.9, 0.7), (-0.4, 0.95, -0.4, 0.45), (0.4, 0.95, 0.4, 0.45), (-0.55, 0.3, 0.55, 0.3),
     (0.55, 0.3, 0.55, -0.2), (-0.55, -0.2, 0.55, -0.2), (-0.55, 0.3, -0.55, -0.2), (0, -0.2, 0, -0.9),
     (-0.9, -0.9, 0.9, -0.9)),  # 墓 (simplified)
)


def build(seed=11111):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 14.0), config.vox(0.07))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- dug-up grave mound with spilled earth and a hole
    gm = np.array([0.0, 1.5, G])
    f.add(Displace(Ellipsoid(gm, (5.0, 4.0, 2.0)), lambda X, Y, Z: 0.25 * nz(X * 1.5, Y * 1.5, Z * 1.5), 0.3), k=0.3)
    hole = gm + np.array([3.0, 1.4, 1.45])
    f.sub(Ellipsoid(hole, (1.3, 1.1, 0.9)), k=0.3)  # the dug hole
    for (x, y, s) in ((4.0, -3.0, 1.2), (-4.5, -2.0, 1.0)):
        f.add(Displace(Ellipsoid(np.array([x, y, G]), (s * 1.4, s, s * 0.6)), lambda X, Y, Z: 0.15 * nz(X * 3, Y * 3, Z * 3), 0.18), k=0.3)  # spilled earth
    # ---- the kubikajiri crouched on the mound
    T = G + 1.8
    c = np.array([-0.5, 0.5])
    hip = np.array([c[0], c[1] + 0.8, T + 1.6])
    for sx in (-1, 1):  # crouched legs, knobbly knees up, long feet
        kn = np.array([c[0] + sx * 1.6, c[1] - 1.2, T + 2.6])
        ft = np.array([c[0] + sx * 1.3, c[1] - 1.4, T + 0.1])
        f.add(Tube([hip + np.array([sx * 0.6, 0, 0]), kn, ft + np.array([0, 0.3, 0.3])], [0.75, 0.45, 0.4]), k=0.2)
        f.add(Sphere(kn, 0.5), k=0.12)
        f.add(Ellipsoid(ft + np.array([0, -0.6, 0.12]), (0.48, 1.0, 0.36)), k=0.1)
    sp = spline([hip, hip + np.array([0, -0.4, 2.0]), hip + np.array([0, -1.6, 3.3])], 3)
    f.add(Tube(sp, [0.95, 0.9, 0.9, 0.95, 1.0, 1.0, 0.95]), k=0.4)  # hunched, bony torso
    for i in range(len(sp)):  # knobbly spine
        f.add(Sphere(sp[i] + np.array([0, 0.85, 0.2]), 0.32), k=0.08)
    ch = sp[-2]
    for j in range(4):  # ribs
        z = -0.2 - 0.45 * j
        f.add(Tube([ch + np.array([-0.9, 0.2, z]), ch + np.array([0, -0.9, z - 0.2]), ch + np.array([0.9, 0.2, z])], [0.18 if rf(0.18) == 0.18 else 0.22] * 3), k=0.05)
    top = sp[-1]
    # ---- torn burial kimono (katabira): the torso's own surface thickened by a layer of cloth over the back and the
    # left shoulder (off the right shoulder), falling behind the haunches to a ragged, torn hem on the mound
    ax = [hip + np.array([0, 0.9, -2.6]), hip + np.array([0, 0.7, -1.6]), hip] + [sp[i] for i in (2, 4, len(sp) - 1)]
    ax = [np.asarray(p, float) for p in ax]
    cx = c[0]
    ztop = top[2]
    t_c = 0.34
    win = f._window(np.array([cx - 2.8, -2.8, T - 0.6]), np.array([cx + 2.8, hip[1] + 3.2, ztop + 1.0]))
    i0, i1 = win
    sl_ = tuple(slice(a, b) for a, b in zip(i0, i1))
    X, Y, Z = np.broadcast_arrays(*f.grid(i0, i1))
    D = f.d[sl_].astype(float)  # the bare torso, spine and ribs
    Xs = cx + (X - cx) / 1.25
    best = np.full(X.shape, 1e9)
    vy = np.zeros(X.shape)
    for a, b in zip(ax[:-1], ax[1:]):
        e = b - a
        t = np.clip(((Xs - a[0]) * e[0] + (Y - a[1]) * e[1] + (Z - a[2]) * e[2]) / (e @ e), 0, 1)
        qx, qy, qz = a[0] + t * e[0], a[1] + t * e[1], a[2] + t * e[2]
        dd = np.sqrt((Xs - qx) ** 2 + (Y - qy) ** 2 + (Z - qz) ** 2)
        m_ = dd < best
        best = np.where(m_, dd, best)
        vy = np.where(m_, Y - qy, vy)
    u = X - cx
    ang = np.arctan2(u, vy + 1e-6)
    low = np.clip((hip[2] + 0.4 - Z) / 2.0, 0, 1)
    folds = (0.05 + 0.1 * low) * np.sin(ang * 7 + 1.2 * nz(X, Y, Z * 0.3))  # hanging folds
    skirt = np.maximum(best - (1.25 + 0.4 * low), Z - (hip[2] + 0.9)) * 0.8  # the fall of cloth behind the haunches
    cloth = smin(D - t_c, skirt, 0.5) - folds
    region = np.minimum(-(vy + 0.1), np.maximum(0.45 + 0.2 * np.clip(ztop - Z, 0, 3) - u, hip[2] + 0.6 - Z))  # the back, and the left breast
    c_top = Z - (ztop + 0.6 - 1.0 * np.maximum(0, -u - 0.2))  # slipped off the right shoulder
    saw = np.abs(((ang * 0.8 + 0.3) % 1.0) - 0.5) * 2
    zh = T - 0.6 + 1.6 * np.maximum(saw, 0.25) if not config.FDM else T - 0.5 + 1.2 * np.maximum(saw, 0.45) # torn hem, its tongues trailing into the earth: tongues of cloth with V rips between them
    v = np.maximum(np.maximum(cloth, region * 0.8), np.maximum(c_top, zh - Z) * 0.8)
    f.d[sl_] = smin(f.d[sl_], v.astype(np.float32), 0.08).astype(np.float32)
    f.add(Displace(Ellipsoid(np.array([cx, hip[1] + 0.6, T - 0.1]), (1.9, 2.0, 1.15)), lambda X, Y, Z: 0.12 * nz(X * 3, Y * 3, Z * 3), 0.15), k=0.3)  # earth heaped under the haunches
    # ---- head: thrust forward off the hunched shoulders, pitched down and rolled to its right so the face shows
    # above the skull it gnaws
    fwd = _n(np.array([-0.42, -0.85, -0.3]))
    side0 = _n(np.cross(fwd, np.array([0, 0, 1.0])))  # its right
    up0 = _n(np.cross(side0, fwd))
    roll = math.radians(18)
    up = _n(up0 * math.cos(roll) + side0 * math.sin(roll))
    side = _n(np.cross(fwd, up))
    Rh = np.stack([side, fwd, up], 1)
    hc = top + np.array([-0.15, -0.95, 1.05])

    def hp(a, b, cc):
        return hc + side * a + fwd * b + up * cc
    f.add(Tube([top + np.array([0, 0.2, -0.1]), hp(0, -0.3, -0.55)], [0.5, 0.42]), k=0.2)  # scrawny neck
    f.add(Ellipsoid(hp(0, -0.1, 0.12), (0.85, 0.95, 0.95), Rh), k=0.2)  # cranium
    f.add(Ellipsoid(hp(0, 0.45, -0.5), (0.55, 0.55, 0.42), Rh), k=0.25)  # gaunt jaw and muzzle
    f.add(Ellipsoid(hp(0, 0.66, 0.38), (0.72, 0.24, 0.17), Rh), k=0.12)  # heavy brow ridge
    for sx in (-1, 1):
        f.add(Sphere(hp(sx * 0.55, 0.55, -0.02), 0.22), k=0.08)  # sharp cheekbones
        f.sub(Ellipsoid(hp(sx * 0.5, 0.72, -0.38), (0.17, 0.2, 0.2), Rh), k=0.05)  # hollow cheeks
        f.sub(Sphere(hp(sx * 0.35, 0.92, 0.17), 0.27), k=0.04)  # deep sockets
        f.add(Sphere(hp(sx * 0.35, 0.74, 0.17), 0.24), k=0.03)  # wild, bulging eyes
        f.sub(Sphere(hp(sx * 0.35, 0.99, 0.17), fp(0.09, 0.12)), k=0.01)  # pupils
    f.add(Cone(hp(0, 0.8, 0.22), hp(0, 1.02, -0.12), 0.15, 0.13), k=0.06)  # hooked nose
    mp = hp(0, 0.9, -0.55)
    f.sub(Ellipsoid(mp + fwd * 0.08, (0.36, 0.3, 0.19), Rh), k=0.04)  # gaping, gnawing mouth
    if not config.FDM:
        for t in np.linspace(-0.24, 0.24, 5):  # bared teeth
            f.add(Sphere(hp(t, 0.86, -0.42), 0.1), k=0.01)
            f.add(Sphere(hp(t * 0.9, 0.86, -0.68), 0.09), k=0.01)
    # the skull it gnaws, its crown in the mouth, held out by long fingers
    sk = mp + _n(fwd + np.array([0, 0, -0.75])) * 0.72
    skf = _n(np.array([-0.25, -1.0, 0.35]))
    _skull(f, sk, skf, 0.85, rf)
    sks = _n(np.cross(skf, np.array([0, 0, 1.0])))
    # ---- lank, tangled strands of hair: parted on the crown, lying over the scalp, then hanging straight down
    nh = 15
    for j in range(nh):
        th = math.radians(-150 + 300 * j / (nh - 1)) + rng.uniform(-0.08, 0.08)
        if abs(th) > math.radians(115):  # leave the face clear
            continue
        dr = side * math.sin(th) - fwd * math.cos(th)
        p0 = hp(0, -0.15, 1.04) + dr * 0.15
        p1 = hp(0, -0.15, 0.78) + dr * 0.72
        p2 = hp(0, -0.1, 0.05) + dr * 1.0
        L = rng.uniform(0.9, 1.9) * (1.0 if abs(th) < math.radians(80) else 0.6)  # shorter at the sides
        jx, jy = rng.uniform(-0.35, 0.35, 2)
        p3 = p2 + dr * 0.15 + np.array([jx * 0.5, jy * 0.5, -0.7])
        p4 = p3 + np.array([jx, jy, -L])  # strands wander and cross (tangles)
        f.add(_tube(spline([p0, p1, p2, p3, p4], 3), fp(0.36, 0.32), fp(0.34, 0.3)), k=0.05)
    # ---- long thin arms, long fingers curled round the skull
    for sx in (-1, 1):
        sh = top + np.array([sx * 1.1, 0.1, -0.1])
        hd = sk + sks * sx * 0.7 - skf * 0.25 + np.array([0, 0, -0.15])
        el = sh + np.array([sx * 1.05, -0.8, -1.5])
        f.add(Tube([sh, el, hd], [0.45, 0.34, 0.3]), k=0.12)
        f.add(Sphere(el, 0.36), k=0.08)
        for k_ in range(3):
            q = sk + _n((hd - sk) * 0.9 - skf * 0.5 + np.array([0, 0, 0.5 * (k_ - 1)])) * 0.7  # round the back of the
            q2 = sk + _n((hd - sk) * 0.15 - skf * 1.0 + np.array([0, 0, 0.45 * (k_ - 1)])) * 0.66  # skull, its face clear
            f.add(_tube(spline([hd, q, q2], 2), fp(0.33, 0.3)), k=0.03)
        if sx == 1:
            f.add(Cone(sh, el, 0.62, 0.55), k=0.12)  # the kimono's sleeve over the left arm
            for t in (-0.35, 0.0, 0.35):  # its torn, hanging end
                b = el + np.array([t * 0.8, 0.25 + t * 0.3, -0.1])
                f.add(Cone(b, b + np.array([0.15 * t, 0.25, -0.55 - 0.25 * abs(t)]), 0.33, fp(0.3, 0.3)), k=0.08)
    HEAD_TOP = float(hp(0, -0.1, 1.07)[2] + 0.35 - H)
    # ---- toppled gravestone, leaning sotoba, a stone lantern, scattered bones
    f.add(Box(np.array([6.0, 1.0, G + 0.7]), (0.8, 2.2, 0.75), 0.15, rot_matrix(0, 0, 70)), k=0.05)  # toppled stone
    for j, (x, y, tilt) in enumerate(((-6.0, 4.5, 8), (-5.0, 5.5, -10), (-3.8, 6.2, 14))):
        f.add(Box(np.array([x, y, G + 2.6]), (0.35, 0.32, 3.2), 0.05, rot_matrix(tilt, tilt * 0.5, 0)), k=0.02)
        f.add(Cone(np.array([x + tilt * 0.03, y - tilt * 0.05, G + 5.7]), np.array([x + tilt * 0.035, y - tilt * 0.055, G + 6.3]), 0.35, rf(0.2)), k=0.02)
    # stone toro: base, pole with rings, platform, firebox with fire windows, flared roof with upturned corners, jewel
    sl = np.array([6.5, -4.0, G])
    f.add(Box(sl + np.array([0, 0, 0.35]), (1.2, 1.2, 0.4), 0.15), k=0.05)  # kiso
    f.add(Tube([sl + np.array([0, 0, 0.7]), sl + np.array([0, 0, 2.7])], [0.55, 0.5]), k=0.08)  # sao
    for z in ((1.0, 2.4) if not config.FDM else ()):
        f.add(Torus(sl + np.array([0, 0, z]), (0, 0, 1), 0.55, 0.12), k=0.04)  # rings
    f.add(Box(sl + np.array([0, 0, 2.95]), (0.95, 0.95, fp(0.3, 0.47)), 0.1), k=0.05)  # chudai
    f.add(Box(sl + np.array([0, 0, 3.8]), (0.8, 0.8, 0.6), 0.08), k=0.05)  # hibukuro
    for d in ((0, -1), (0, 1), (-1, 0), (1, 0)) if not config.FDM else ((0, -1), (0, 1)):
        wo = fp(0.8, 0.95)
        ww = fp(0.3, 0.4)
        dp = fp(0.2, 0.25)
        f.sub(Box(sl + np.array([d[0] * wo, d[1] * wo, 3.85]), (ww if d[0] == 0 else dp, dp if d[0] == 0 else ww, fp(0.33, 0.36)), 0.05), k=0.02)  # fire windows
    ez = fp(0.62, 0.95)

    def kasa(X, Y, Z):
        m = np.maximum(np.abs(X - sl[0]), np.abs(Y - sl[1]))
        corner = np.clip((np.minimum(np.abs(X - sl[0]), np.abs(Y - sl[1])) - 0.7) / 0.9, 0, 1)
        z0 = sl[2] + 4.35 + 0.3 * corner  # eaves turned up at the corners
        hw = 1.6 + 0.2 * corner - 0.95 * np.clip((Z - z0 - ez) / 0.7, 0, 1)
        return np.maximum(m - hw, np.maximum(Z - (sl[2] + 5.45), z0 - Z)) * 0.8
    f.add(Func(kasa, sl + np.array([-2.2, -2.2, 3.9]), sl + np.array([2.2, 2.2, 5.6])), k=0.05)  # kasa
    f.add(Sphere(sl + np.array([0, 0, 5.8]), fp(0.42, 0.52)), k=0.1)  # hoju
    f.add(Cone(sl + np.array([0, 0, 6.05]), sl + np.array([0, 0, 6.6]), fp(0.3, 0.47), rf(0.15)), k=0.06)
    # grave marker (haka) standing behind the dug hole: two-step plinth, pillar with a pointed top
    mk = np.array([4.0, 5.6, G])
    Rm = rot_matrix(5, 0, -22)

    def mw(x, y, z):
        return mk + Rm @ np.array([x, y, z], float)
    f.add(Box(mw(0, 0, 0.35), (1.6, 1.25, 0.5), 0.12, Rm), k=0.05)
    f.add(Box(mw(0, 0, 1.05), (1.3, 1.0, 0.25), 0.08, Rm), k=0.04)
    f.add(Box(mw(0, 0, 4.4), (1.0, 0.75, 3.1), 0.08, Rm), k=0.04)
    f.add(Cone(mw(0, 0, 7.45), mw(0, 0, 7.95), 0.95, 0.35), k=0.04)
    f.add(Box(mw(0, -0.98, 1.52), (0.45, 0.27, 0.25), 0.05, Rm), k=0.03)  # offering ledge
    for (x, y, a) in ((-3.0, -6.0, 20), (2.0, -7.5, -40), (-6.5, -2.0, 70)):
        r = math.radians(a)
        d = np.array([math.cos(r), math.sin(r), 0])
        b = np.array([x, y, G - 0.05])
        f.add(Tube([b - d * 0.9, b + d * 0.9], [0.3, 0.3]), k=0.03)
        for e in (-1, 1):
            f.add(Sphere(b + d * e * 1.0, 0.4), k=0.05)  # knobbed bone ends
    _skull(f, np.array([3.5, -5.5, G + 0.6]), np.array([0.5, -1.0, 0.1]), 0.9, rf)
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
    # carved inscription, cut after the FDM growth so the grooves keep their width
    yf = -0.75 - fp(0.0, 0.2)
    sg, rs, dg = 0.64, fp(0.1, 0.2), fp(0.1, 0.13)  # groove radius, depth
    for i, g in enumerate(GLYPHS):
        zc = 6.75 - 1.42 * i
        for (x0, z0, x1, z1) in g:
            f.sub(Cone(mw(x0 * sg, yf - rs + dg, zc + z0 * sg), mw(x1 * sg, yf - rs + dg, zc + z1 * sg), rs, rs), k=0.0)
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
        big = [p for p in parts if p.volume() > 0.3]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kubikajiri.py",
#  "items": [
#   {"id": "detail:kubikajiri", "name": "Kubikajiri", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/kubikajiri.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["tomb"],
#     "features": ["gaunt ghoul", "gnawing a skull", "graveyard", "inscribed grave marker", "lank tangled hair", "stone lantern", "torn burial kimono"],
#     "origin": ["japanese"],
#     "pose": ["crouched on a dug-up grave gnawing a skull"],
#     "race": ["kubikajiri"],
#     "role": ["graveyard ghoul"]}}
#  ]}
# ///
