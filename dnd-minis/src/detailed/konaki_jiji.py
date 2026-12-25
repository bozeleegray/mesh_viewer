"""Konaki-jiji, Small, 25 mm base: the old man who cries like a baby, from the folklore of Tokushima. A
creature with the body of an infant and the wrinkled face of an old man sits crying by a mountain path;
whoever picks it up finds it growing heavier and heavier until it crushes them. It sits on the path in a
red bib (haragake) with its arms held up to be lifted, mouth open in a wail, its wrinkled old face screwed up
with tears, a few wisps of white hair and a straggly beard; beside it a traveller's dropped bundle and a
stone that shows how heavy it will become.

Built directly as one signed-distance field in the 25 mm frame: a chubby infant body (round belly, fat rolls
with creases at the neck, elbows, wrists, knees and ankles, fat feet with toes) in a red bib whose cloth edge is a
hem printed with an ichimatsu checker and a running stitch, tied with a cord round the back of the neck and a
waist tie ending in a bow; arms held up and out with open little hands, clear of the face; a large old man's head
(bald and liver-spotted with a few long wisps, deep forehead wrinkles, knitted brows, crow's feet, bags under
squeezed-shut eyes with tear tracks, nasolabial folds, sagging jowls, a bulbous nose, a toothless wailing mouth,
long-lobed ears, a straggly beard), sitting on a cushion of moss; a flat, heavy stone sunk into the path and a
furoshiki-wrapped bundle with printed vine scrolls, folds and a two-eared knot.

Base (rocky): a mountain path.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Konaki-jiji", "diam": 25.0, "size": "S", "height": 11.0, "color": (206, 170, 150)}
TAGS = {"category": "monster", "race": "konaki-jiji", "creature_type": "fey", "role": "trickster",
        "weapons": [], "gear": ["bib", "furoshiki bundle", "stone"], "armor": "none",
        "features": ["infant body", "old man's face", "crying", "grows heavy", "baby fat creases", "liver spots", "sagging jowls"],
        "pose": "sitting on a mountain path, arms up to be lifted, wailing"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=2525):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 13.5), config.vox(0.06))
    nz = Noise3(0.5, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.3
    gr = fp(0.075, 0.16)  # groove radius for creases and wrinkles
    # ---- moss cushion it sits on
    f.add(Displace(Ellipsoid(np.array([0, 0.5, H - 0.35]), (3.7, 3.3, 1.6)), lambda X, Y, Z: 0.12 * nz(X * 1.6, Y * 1.6, Z * 1.6), 0.13), k=0.4)
    S0 = G + 0.8
    # ---- chubby infant body: sitting, legs out front, fat feet
    pel = np.array([0, 0.6, S0 + 1.2])
    f.add(Ellipsoid(pel, (2.3, 2.0, 1.4)), k=0.5)  # bottom and hips
    f.add(Ellipsoid(pel + np.array([0, -0.4, 1.9]), (2.2, 1.9, 2.1)), k=0.8)  # round belly
    f.add(Ellipsoid(pel + np.array([0, 0.0, 3.5]), (1.8, 1.5, 1.2)), k=0.8)  # chest
    for sx in (-1, 1):
        hip = pel + np.array([sx * 1.2, -0.6, -0.3])
        kn = hip + np.array([sx * 0.7, -2.0, 0.2])
        an = kn + np.array([sx * 0.2, -1.6, -0.3])
        f.add(Tube(spline([hip, kn, an], 3), [1.05, 1.02, 0.98, 0.95, 0.88, 0.74, 0.6]), k=0.4)  # chubby leg
        f.add(Ellipsoid(kn + np.array([0, 0.25, 0.3]), (0.95, 0.75, 0.75)), k=0.3)  # fat thigh roll above the knee
        f.sub(Torus(kn + np.array([0, -0.15, 0]), _n(an - kn), 0.93, gr), k=0.04)  # crease below the roll
        ft = an + np.array([0, -0.7, 0.1])
        f.add(Ellipsoid(ft, (0.72, 0.88, 0.62), rot_matrix(-30, 0, 0)), k=0.25)  # fat foot sole up
        f.sub(Torus(an + np.array([0, -0.12, 0.0]), _n(an - kn), 0.6, gr), k=0.03)  # ankle crease
        for j, x in enumerate((-0.45, -0.15, 0.15, 0.42)):
            f.add(Sphere(ft + np.array([x, -0.62, 0.35 - 0.05 * j]), rf(0.22)), k=0.06)  # toes
    # ---- red bib (haragake) over the belly: cloth with a hemmed, patterned edge, tied round the neck and back
    belly_c = pel + np.array([0, -0.4, 1.9])
    hem = fp(0.12, 0.16)

    def bib_fn(X, Y, Z):
        dx, dy, dz = (X - belly_c[0]) / 2.35, (Y - belly_c[1]) / 2.05, (Z - belly_c[2]) / 2.25
        shell = (np.sqrt(dx * dx + dy * dy + dz * dz) - 1.0) * 2.1
        front = (Y - (belly_c[1] - 0.9))  # only the front of the belly
        ex, ez = (X - belly_c[0]) / 1.85, (Z - (belly_c[2] + 0.35)) / 2.15
        span = np.sqrt(ex * ex + ez * ez) - 1.0
        band = np.clip((span + 0.24) / 0.04, 0.0, 1.0)  # hem band round the edge
        th = np.arctan2(ez, ex)
        row = np.sin((span + 0.12) * math.pi / 0.12)  # two rows across the band
        chk = np.clip(np.sin(th * 18) * np.sign(row) * 4.0, 0.0, 1.0)  # ichimatsu checker printed on the hem
        stitch = np.clip(1.0 - np.abs(span + 0.32) / 0.025, 0.0, 1.0) * (np.sin(th * 60) > 0)  # running stitch
        raise_ = band * (hem + fp(0.05, 0.08) * chk) - fp(0.04, 0.0) * stitch
        return np.maximum(np.maximum(shell - raise_, front), span * 1.5)
    f.add(Func(bib_fn, belly_c - np.array([2.7, 2.5, 2.7]), belly_c + np.array([2.7, 0.5, 2.7])), k=0.1)
    tr = fp(0.15, 0.3)  # tie radius
    # neck tie: from the top corners of the bib up round the back of the neck
    nk = pel + np.array([0, 0.05, 4.55])
    top_z = belly_c[2] + 0.35 + 2.0
    loop = [np.array([nk[0] + 1.25 * math.sin(a), nk[1] + 1.05 * math.cos(a), nk[2] + 0.1 * math.cos(a)]) for a in np.linspace(-1.9, 1.9, 9)]
    f.add(Tube(spline([np.array([-0.75, belly_c[1] - 1.55, top_z])] + loop + [np.array([0.75, belly_c[1] - 1.55, top_z])], 3), [tr] * 31), k=0.05)
    # waist tie: from the sides of the bib round the back to a bow
    wz = belly_c[2] + 0.2
    wl = [np.array([2.12 * math.sin(a), belly_c[1] + 1.82 * math.cos(a), wz]) for a in np.linspace(-1.9, 1.9, 11)]
    pass
    f.add(Tube(spline(wl, 3), [tr] * 31), k=0.05)
    bk = np.array([0, belly_c[1] + 2.05, wz])
    f.add(Ellipsoid(bk, (0.3, 0.22, 0.25)), k=0.05)  # knot
    for sx in (-1, 1):
        f.add(Ellipsoid(bk + np.array([sx * 0.55, 0.05, 0.12]), (0.5, fp(0.27, 0.35), 0.3), rot_matrix(0, sx * 20, 0)), k=0.06)  # bow loop
        f.add(Tube([bk, bk + np.array([sx * 0.2, 0.12, -0.6]), bk + np.array([sx * 0.35, 0.05, -1.05])], [tr, tr, tr * 0.95]), k=0.05)  # tail
    # ---- arms held up and out to be lifted (clear of the face), wrist creases, little open hands
    tops = []
    for sx in (-1, 1):
        sh = pel + np.array([sx * 1.65, -0.1, 3.55])
        el = sh + np.array([sx * 1.55, -0.45, 0.8])
        wr = el + np.array([sx * 0.95, -0.35, 1.55])
        f.add(Tube(spline([sh, el, wr], 3), [0.88, 0.86, 0.82, 0.76, 0.72, 0.66, 0.56]), k=0.35)
        d = _n(wr - el)
        f.add(Ellipsoid(el + d * 0.55, (0.72, 0.72, 0.62), np.array(frame_r(d))), k=0.25)  # chubby forearm
        f.sub(Torus(el - _n(el - sh) * 0.05, _n(wr - sh), 0.74, gr * 0.9), k=0.03)  # elbow crease
        f.sub(Torus(wr - d * 0.05, d, 0.55, gr), k=0.03)  # wrist crease
        hd = wr + d * 0.5
        side = _n(np.cross(d, (0, -1, 0)))
        f.add(Ellipsoid(hd, (0.6, 0.42, 0.55), np.column_stack([side, _n(np.cross(d, side)), d])), k=0.15)  # palm
        for j in range(4):
            a = (j - 1.5) * 0.22
            p0 = hd + d * 0.35 + side * a
            f.add(Cone(p0, p0 + d * 0.55 + side * a * 0.9 - np.array([0, 0.06, 0]), rf(0.2), rf(0.18)), k=0.05)  # fingers
        f.add(Cone(hd + side * 0.45, hd + side * 0.8 + d * 0.3, rf(0.2), rf(0.19)), k=0.05)  # thumb
        tops.append(hd[2] + 1.0)
    # ---- neck: fat roll and crease under the big head
    f.add(Torus(nk + np.array([0, -0.05, -0.15]), (0, 0, 1), 1.15, 0.38), k=0.15)
    f.sub(Torus(nk + np.array([0, -0.05, 0.22]), (0, 0, 1), 1.38, gr), k=0.03)
    # ---- the old man's head, now large: bald and liver-spotted, wrinkles, crow's feet, sagging jowls
    HR = np.array([2.35, 2.2, 2.3])
    hc = pel + np.array([0, -0.55, 6.55])
    f.add(Ellipsoid(hc, HR), k=0.45)

    def surf(x, z, off=0.0):
        """Point on the front of the head at (x, z) from its centre, and the outward normal there."""
        u, w = x / HR[0], z / HR[2]
        v = -math.sqrt(max(1 - u * u - w * w, 0.02))
        p = hc + HR * np.array([u, v, w])
        nrm = _n(np.array([u, v, w]) / HR)
        return p + nrm * off, nrm

    def groove(pts, r, depth=0.01):
        f.sub(Tube([surf(x, z, -depth)[0] for x, z in pts], [r] * len(pts)), k=0.025)

    for j in range(4):  # deep forehead wrinkles
        z = 0.95 + 0.27 * j
        w = 1.25 - 0.12 * j
        groove([(-w, z + 0.06 * (j % 2)), (-w * 0.5, z - 0.07), (0, z + 0.03), (w * 0.5, z - 0.05), (w, z + 0.08)], gr)
    groove([(-0.18, 0.55), (-0.12, 0.9)], gr * 0.9)  # frown lines
    groove([(0.18, 0.55), (0.12, 0.9)], gr * 0.9)
    for sx in (-1, 1):
        e, en = surf(sx * 0.82, 0.3)
        f.add(Ellipsoid(e + en * -0.08 + np.array([0, 0, 0.2]), (0.55, 0.24, 0.22), rot_matrix(0, sx * 18, 0)), k=0.06)  # squeezed upper lid
        f.add(Ellipsoid(e + en * -0.06 + np.array([0, 0.0, -0.22]), (0.52, 0.24, 0.24), rot_matrix(0, -sx * 12, 0)), k=0.06)  # bag under the eye
        f.add(Ellipsoid(e + en * -0.1 + np.array([sx * 0.05, 0.0, -0.55]), (0.5, 0.2, 0.2), rot_matrix(0, -sx * 8, 0)), k=0.05)  # second bag
        b, bn = surf(sx * 0.8, 0.68)
        f.add(Ellipsoid(b + bn * 0.02, (0.6, 0.18, 0.15), rot_matrix(0, -sx * 22, 0)), k=0.05)  # brows knitted up in the middle
        for a in (-30, -5, 22):  # crow's feet
            t = math.radians(a)
            x0, z0 = sx * 1.32, 0.3
            groove([(x0, z0), (x0 + sx * 0.32 * math.cos(t), z0 + 0.32 * math.sin(t)), (x0 + sx * 0.62 * math.cos(t), z0 + 0.62 * math.sin(t) - 0.04)], gr * 0.85)
        t0, _ = surf(sx * 0.95, 0.05, 0.05)
        t1, _ = surf(sx * 1.2, -0.7, 0.05)
        t2, _ = surf(sx * 1.35, -1.3, 0.04)
        f.add(Tube([t0, t1, t2], [fp(0.13, 0.22), fp(0.14, 0.24), fp(0.16, 0.26)]), k=0.04)  # tear track
        groove([(sx * 0.6, -0.15), (sx * 0.85, -0.65), (sx * 0.98, -1.25)], gr)  # nasolabial fold
        j0, jn = surf(sx * 1.25, -1.45, -0.45)
        f.add(Ellipsoid(j0 + np.array([0, 0.0, -0.35]), (0.75, 0.62, 0.9), rot_matrix(0, sx * 12, 0)), k=0.25)  # sagging jowl
        f.add(Ellipsoid(hc + np.array([sx * 2.3, 0.15, -0.2]), (0.32, 0.6, 0.95), rot_matrix(0, sx * 10, 0)), k=0.15)  # big old ear, long lobe
        for k_ in range(3):  # a few long white wisps over the ears and behind them
            a0 = 0.2 + 0.45 * k_ + rng.uniform(-0.08, 0.08)
            z0 = 0.45 + rng.uniform(-0.1, 0.15)
            p0 = hc + HR * 0.93 * np.array([sx * math.cos(a0) * math.sqrt(1 - z0 * z0), math.sin(a0) * math.sqrt(1 - z0 * z0), z0])
            z1 = -0.1 - rng.uniform(0, 0.25)
            a1 = a0 + rng.uniform(-0.15, 0.2)
            p1 = hc + HR * 0.98 * np.array([sx * math.cos(a1) * math.sqrt(1 - z1 * z1), math.sin(a1) * math.sqrt(1 - z1 * z1), z1])
            pm = hc + HR * 0.99 * _n(((p0 + p1) / 2 - hc) / HR)
            f.add(Tube(spline([p0, pm, p1], 3), [rf(0.17)] * 6 + [rf(0.15)]), k=0.05)  # thin wisp of white hair
    for i in range(10):  # liver spots: flat raised blotches on the scalp
        th = rng.uniform(0, 2 * math.pi)
        ph = rng.uniform(0.15, 0.85)
        u = np.array([math.sin(ph) * math.cos(th), math.sin(ph) * math.sin(th), math.cos(ph)])
        p = hc + HR * u
        nrm = _n(u / HR)
        r = rng.uniform(0.2, 0.32)
        f.add(Ellipsoid(p - nrm * fp(0.04, 0.06), (r, r * 0.8, 0.09), np.array(frame_r(nrm))), k=0.03)
    nose, nn = surf(0, -0.25)
    f.add(Ellipsoid(nose + nn * 0.05, (0.6, 0.5, 0.58)), k=0.15)  # big bulbous nose
    for sx in (-1, 1):
        f.add(Sphere(nose + np.array([sx * 0.42, 0.15, -0.2]), 0.26), k=0.08)  # nostril wings
    mc, mn = surf(0, -1.3, 0.1)
    f.sub(Ellipsoid(mc, (0.8, 0.55, 0.5)), k=0.08)  # toothless wailing mouth
    f.add(Ellipsoid(mc + np.array([0, 0.3, -0.45]), (0.62, 0.32, 0.2)), k=0.14)  # lower lip
    for j in range(8):  # straggly beard from the chin
        x = -0.7 + 0.2 * j
        p0, _ = surf(x, -1.95, -0.2)
        ln = 1.0 + 0.4 * (1 - abs(x) / 0.7) + rng.uniform(-0.15, 0.15)
        f.add(Cone(p0, p0 + np.array([x * 0.35 + rng.uniform(-0.1, 0.1), -0.3, -ln]), rf(0.2), rf(0.18)), k=0.06)
    HEAD_TOP = float(max(tops + [hc[2] + HR[2]]) - H)
    # ---- a flat, heavy stone (what the creature becomes) with a bedding line, sunk into the path
    sc = np.array([5.9, -3.3, G + 0.55])
    sR = rot_matrix(4, -3, 25)
    slab = Box(sc, (2.4, 1.85, 0.8), 0.45, sR)
    f.add(Displace(slab, lambda X, Y, Z: 0.06 * nz(X * 0.8, Y * 0.8, Z * 0.8), 0.07), k=0.3)
    f.add(Box(np.array([sc[0], sc[1], H - 0.2]), (2.3, 1.75, 0.5), 0.15, rot_matrix(0, 0, 25)), k=0.35)  # bedded in the path
    for zz in (-0.2,):
        def strata(X, Y, Z, zz=zz):
            lz = sR[0, 2] * (X - sc[0]) + sR[1, 2] * (Y - sc[1]) + sR[2, 2] * (Z - sc[2])
            return np.maximum(np.abs(lz - zz - 0.04 * np.sin(3 * X)) - fp(0.05, 0.14), np.abs(slab(X, Y, Z)) - fp(0.12, 0.2))
        f.sub(Func(strata, sc - 2.6, sc + 2.6), k=0.03)
    # ---- the traveller's dropped bundle: a furoshiki-wrapped box with karakusa scrolls and a top knot
    bc = np.array([-5.6, -3.4, G + 0.6])
    bR = rot_matrix(0, 0, -18)
    pkg = Box(bc, (1.7, 1.3, 0.85), 0.5, bR)
    pkg = Displace(pkg, lambda X, Y, Z: 0.04 * nz(X * 2, Y * 2, Z * 2) + 0.06 * np.clip(Z - bc[2], 0, 1), 0.11)
    f.add(pkg, k=0.25)

    def karakusa(X, Y, Z):
        lx = bR[0, 0] * (X - bc[0]) + bR[1, 0] * (Y - bc[1])
        ly = bR[0, 1] * (X - bc[0]) + bR[1, 1] * (Y - bc[1])
        lz = Z - bc[2]
        q = 3.2 * (lx - ly) + 1.6 * lz
        ph = 2.6 * (lx + ly) + 1.2 * np.sin(q) + 1.2 * lz  # wavy vine lines at ph = 2 pi n
        cq = np.cos(q)
        grad = np.sqrt((2.6 + 3.84 * cq) ** 2 + (2.6 - 3.84 * cq) ** 2 + (1.2 + 1.92 * cq) ** 2)
        ln = np.abs(ph - math.pi * np.round(ph / math.pi)) / grad  # distance to the nearest vine line
        g = np.sqrt(ln * ln + pkg(X, Y, Z) ** 2) - fp(0.12, 0.2)  # a round cord of print lying half in the cloth
        knot = 0.75 - np.sqrt(lx * lx + ly * ly + (lz - 0.9) ** 2)
        return np.maximum(g, knot)
    f.add(Box(np.array([bc[0], bc[1], H - 0.2]), (1.6, 1.2, 0.5), 0.15, bR), k=0.35)  # cloth spreading on the ground
    f.add(Func(karakusa, bc - 2.0, bc + 2.0), k=0.02)  # raised printed scrolls
    kt = bc + np.array([0, 0, 1.05])
    for sx in (-1, 1):  # diagonal folds running up to the knot
        for sy in (-1, 1):
            c0 = bc + bR @ np.array([sx * 1.35, sy * 1.0, 0.65])
            f.add(Tube([c0, (c0 + kt) / 2 + np.array([0, 0, 0.02]), kt], [fp(0.2, 0.26), fp(0.2, 0.26), 0.22]), k=0.2)
    f.add(Ellipsoid(kt + np.array([0, 0, 0.12]), (0.5, 0.4, 0.38)), k=0.1)  # the knot
    for sx in (-1, 1):  # two tied corners sticking up as ears
        ax = bR @ np.array([sx * 1.0, 0.15 * sx, 0.0])
        tip = kt + ax * 0.6 + np.array([0, 0, 0.55])
        f.add(Ellipsoid((kt + tip) / 2 + np.array([0, 0, 0.12]), (0.58, 0.42, fp(0.24, 0.3)), np.array(frame_r(tip - kt))[:, [2, 0, 1]]), k=0.12)  # tied corner as an ear
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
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
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + m


def frame_r(z):
    """Rotation whose third column is the unit vector z (local x, y perpendicular)."""
    z = _n(z)
    a = np.array([1.0, 0, 0]) if abs(z[0]) < 0.9 else np.array([0, 1.0, 0])
    x = _n(np.cross(a, z))
    return np.column_stack([x, np.cross(z, x), z])


def measure_height(m):
    """Top of the raised hands or the head, whichever is higher, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/konaki_jiji.py",
#  "items": [
#   {"id": "detail:konaki_jiji", "name": "Konaki-jiji", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 11.0, "preview": "dnd-minis/previews/detail/konaki_jiji.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["mountain"],
#     "features": ["baby fat creases", "crying", "grows heavy", "infant body", "liver spots", "old man's face", "sagging jowls"],
#     "gear": ["bib", "furoshiki bundle", "stone"],
#     "origin": ["japanese"],
#     "pose": ["sitting on a mountain path, arms up to be lifted, wailing"],
#     "race": ["konaki-jiji"],
#     "role": ["trickster"]}}
#  ]}
# ///
