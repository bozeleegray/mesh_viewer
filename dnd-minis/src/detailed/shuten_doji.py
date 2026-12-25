"""Shuten-doji, Medium, 25 mm base: the sake-drinking oni king of Mount Oe in Japanese legend, the most feared of the
oni, who with his band raided the capital until Minamoto no Raiko's band, disguised as mountain monks, plied him with
poisoned sake and beheaded him. He sits cross-legged on a bear-fur rug in his mountain fortress, a huge, red-faced
oni lord with long wild hair and five horns, wearing a rich robe open at the chest, lifting a huge sake dish in one
hand, a great iron kanabo club leaning beside him and a sake cask at his side.

Built directly as one signed-distance field in the 25 mm frame: a seated, burly oni with a muscular chest (pectorals,
ridged abdomen, deltoids) showing in the open V of a patterned robe (raised roundel crests, a collar band, a knotted
sash), wide hanging sleeves with deep folds, the robe skirt draped in folds over his crossed legs; a large head with a
heavy brow, bulging eyes, a broad nose, a grinning mouth with tusks, five curved horns of different lengths growing out
of the hairline and a mane of long wild hair; a sakazuki sake dish (a shallow bowl on a foot ring, brimming with sake,
a drip running over the rim) raised in his right hand; an octagonal iron kanabo with rows of pyramidal studs and an
iron collar, its round grip in his left hand; a bear-fur rug; a sake cask (taru) with hoops and a ladle; and the
helmet (kabuto) of a samurai he has defeated lying on the floor before him.

Base (rocky): a mountain fortress floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, frame, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Shuten-doji", "diam": 25.0, "size": "M", "height": 17.0, "color": (170, 60, 50)}
TAGS = {"category": "monster", "race": "shuten_doji", "creature_type": "fiend", "role": "oni king",
        "weapons": ["kanabo"], "gear": ["sake dish", "sake cask", "samurai helmet"], "armor": "none",
        "features": ["oni king", "five horns", "curved horns", "red face", "patterned robe", "muscular chest",
                     "sake", "defeated samurai's kabuto"],
        "pose": "seated cross-legged, raising a sake dish"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _dir(az, el):
    """Unit vector at azimuth az (degrees, 0 = -Y front, 90 = +X his left) and elevation el (degrees)."""
    a, e = math.radians(az), math.radians(el)
    return np.array([math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e)])


def _ray_path(f, o, dirs, t_max=6.0, inset=0.0):
    """Surface points hit from o along each direction (None if any ray misses), pulled inset back toward o."""
    pts = []
    for d in dirs:
        p = f.surface_point(o, d, t_max)
        if p is None:
            return None
        pts.append(p - _n(d) * inset)
    return pts


def _octagon(a, b, r0, r1):
    """Distance (approximate) to an octagonal prism from a (apothem r0) to b (apothem r1), with a bevelled top."""
    u, v, w = frame(b - a)
    L = float(np.linalg.norm(b - a))

    def fn(X, Y, Z):
        px, py, pz = X - a[0], Y - a[1], Z - a[2]
        s = px * w[0] + py * w[1] + pz * w[2]
        qu = px * u[0] + py * u[1] + pz * u[2]
        qv = px * v[0] + py * v[1] + pz * v[2]
        r = r0 + (r1 - r0) * np.clip(s / L, 0, 1)
        d = None
        for k in range(8):
            t = k * math.pi / 4
            dk = qu * math.cos(t) + qv * math.sin(t) - r
            d = dk if d is None else np.maximum(d, dk)
        d = np.maximum(d, np.maximum(-s, s - L))
        return np.maximum(d, (d + s - L) * 0.7071 + 0.18)  # bevelled top
    rr = max(r0, r1) * 1.09
    lo = np.minimum(a, b) - rr
    hi = np.maximum(a, b) + rr
    return Func(fn, lo, hi), (u, v, w, L)


def _pyramid(c, n, t, b, h):
    """Square pyramid standing on c with apex along n (height h, tip blunted), base half-width b, a base edge along t."""
    n, t = _n(n), _n(t)
    s = np.cross(n, t)
    k = 1.0 / math.sqrt(1.0 + (b / h) ** 2)

    def fn(X, Y, Z):
        px, py, pz = X - c[0], Y - c[1], Z - c[2]
        qn = px * n[0] + py * n[1] + pz * n[2]
        qt = np.abs(px * t[0] + py * t[1] + pz * t[2])
        qs = np.abs(px * s[0] + py * s[1] + pz * s[2])
        side = (np.maximum(qt, qs) - b * (1.0 - qn / h)) * k
        return np.maximum(np.maximum(side, -qn - 0.3), qn - 0.88 * h)
    e = b + h + 0.3
    return Func(fn, c - e, c + e)


def _local(fn, c, R, ext):
    """Func of fn(x, y, z) evaluated in the frame at c with local-to-world rotation R, inside a cube of half size ext."""
    c, R = np.asarray(c, float), np.asarray(R, float)

    def g(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        x = R[0, 0] * dx + R[1, 0] * dy + R[2, 0] * dz
        y = R[0, 1] * dx + R[1, 1] * dy + R[2, 1] * dz
        z = R[0, 2] * dx + R[1, 2] * dy + R[2, 2] * dz
        return fn(x, y, z)
    return Func(g, c - ext, c + ext)


def build(seed=9595):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    pick = config.fdm_pick
    rng = np.random.default_rng(seed)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.0), config.vox(0.072))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- bear-fur rug
    f.add(Displace(Ellipsoid(np.array([0, 0.5, H - 0.5]), (7.0, 6.0, 1.6)), lambda X, Y, Z: 0.15 * nz(X * 3, Y * 3, Z * 3), 0.2), k=0.2)
    for (x, y) in ((-6.0, -3.5), (6.0, -3.5), (-5.5, 5.0), (5.5, 5.0)):
        f.add(Ellipsoid(np.array([x * 0.95, y * 0.95, H - 0.05]), (1.3, 1.0, 0.6)), k=0.6)  # paws
    T = G + 0.6
    tc = np.array([0, 0.6, T + 5.2])
    zs = T + 2.8  # sash
    # ---- crossed legs under the robe skirt, bare feet
    lap = np.array([0, -0.3, T + 1.3])
    f.add(Ellipsoid(lap, (4.3, 3.0, 1.5)), k=0.6)
    for sx in (-1, 1):
        f.add(Ellipsoid(np.array([sx * 2.3, -1.8, T + 0.9]), (1.9, 1.5, 0.95), rot_matrix(0, 0, sx * 30)), k=0.4)  # knees
        ft = np.array([-sx * 1.1, -2.5, T + 0.6])
        f.add(Ellipsoid(ft, (1.0, 0.6, 0.5), rot_matrix(0, 0, sx * 70)), k=0.2)  # bare feet
        for j in range(3):  # toes
            f.add(Sphere(ft + rot_matrix(0, 0, sx * 70) @ np.array([-sx * (0.78 + 0.05 * j), -0.3 + 0.3 * j, -0.05]), 0.3), k=0.1)
    # ---- the muscular body: chest, pectorals, ridged abdomen
    f.add(Ellipsoid(tc + np.array([0, -0.05, 0.9]), (2.5, 1.65, 1.9)), k=0.6)  # chest
    f.add(Ellipsoid(tc + np.array([0, -0.1, -1.0]), (2.2, 1.55, 1.9)), k=0.6)  # belly
    for sx in (-1, 1):
        f.add(Ellipsoid(tc + np.array([sx * 0.95, -1.05, 1.05]), (1.1, 0.55, 0.78), rot_matrix(0, 0, sx * 12)), k=0.35)  # pectorals
        for z in (-0.15, -0.85, -1.5):
            f.add(Ellipsoid(tc + np.array([sx * 0.42, -1.15, z]), (0.4, 0.3, 0.3)), k=0.18)  # abdominal ridges
    f.sub(Cone(tc + np.array([0, -1.75, 1.6]), tc + np.array([0, -1.75, 0.4]), 0.12), k=0.15)  # sternum furrow
    # ---- the robe: a full body with a V opening at the chest, lapels and a raised collar band
    rc = tc + np.array([0, 0.15, -0.3])
    ra = np.array([3.0, 2.2, 3.0])

    def robe_ell(X, Y, Z):
        qx, qy, qz = (X - rc[0]) / ra[0], (Y - rc[1]) / ra[1], (Z - rc[2]) / ra[2]
        k = np.sqrt(qx * qx + qy * qy + qz * qz)
        return (k - 1.0) * 2.2

    def vw(z):
        return 0.45 + 0.36 * np.maximum(z - (zs + 0.2), 0.0)

    def robe(X, Y, Z):
        cut = np.maximum((np.abs(X) - vw(Z)) * 0.85, Y - (tc[1] - 0.25))
        return np.maximum(robe_ell(X, Y, Z), -cut)
    f.add(Func(robe, rc - ra - 0.2, rc + ra + 0.2), k=0.25)

    def robe_y(x, z):
        q = 1.0 - (x / ra[0]) ** 2 - ((z - rc[2]) / ra[2]) ** 2
        return rc[1] - ra[1] * math.sqrt(max(q, 0.0))
    for sx in (-1, 1):  # lapels (the collar band) up both edges of the V and round behind the neck
        Q = []
        for z in np.linspace(zs + 0.5, rc[2] + 2.55, 7):
            x = sx * float(vw(z))
            Q.append(np.array([x, robe_y(x, z) + 0.15, z]))
        Q.append(np.array([sx * 1.6, rc[1] + 0.6, rc[2] + 2.95]))
        Q.append(np.array([sx * 0.6, rc[1] + 1.5, rc[2] + 3.1]))
        Q.append(np.array([0, rc[1] + 1.7, rc[2] + 3.15]))
        S = spline(Q, 3)
        f.add(Tube(S, [0.34] * len(S)), k=0.12)
    # robe skirt over the lap: fold ridges fanning out from the sash over the knees, with grooves between them
    lo_c = np.array([0, 0.2, T + 1.6])
    for j, az in enumerate(np.linspace(-72, 72, 7)):
        dirs = [_dir(az * 0.7, 42), _dir(az * 0.85, 28), _dir(az, 12), _dir(az, -5)]
        P = _ray_path(f, lo_c, dirs, 7.0, inset=0.12)
        if P is None:
            continue
        S = spline(P, 3)
        if j % 2 == 0:
            f.add(Tube(S, [0.3] * len(S)), k=0.15)
        else:
            f.sub(Tube(S, [0.24] * len(S)), k=0.15)
    # sash, knotted at the front with two hanging ends
    f.add(Func(lambda X, Y, Z: np.maximum(robe_ell(X, Y, Z) - 0.28, np.abs(Z - zs) - 0.45), rc - ra - 0.6, rc + ra + 0.6), k=0.2)
    kn = np.array([0.7, robe_y(0.7, zs) - 0.15, zs])
    f.add(Ellipsoid(kn, (0.55, 0.4, 0.5)), k=0.1)
    for (dx, L) in ((-0.25, 1.5), (0.35, 1.2)):
        f.add(Box(kn + np.array([dx, -0.15, -0.4 - L / 2]), (0.32, 0.28, L / 2), 0.14, rot_matrix(-10, 0, dx * 30)), k=0.08)
    # robe pattern: raised roundel crests (each a disc with a raised boss) scattered over the robe
    cen = rc + np.array([0, 0.3, 0.2])
    for i, el in enumerate(np.linspace(-34, 50, 5)):
        for az in np.arange(-180, 180, 36) + (18 if i % 2 else 0):
            d = _dir(az, el)
            p = f.surface_point(cen, d, 5.0)
            if p is None or p[2] < zs + 0.7:
                continue
            if abs(p[0]) < float(vw(p[2])) + 0.6 and p[1] < tc[1]:
                continue  # inside the open V or on the lapels
            nrm = _n(np.array([(p[0] - rc[0]) / ra[0] ** 2, (p[1] - rc[1]) / ra[1] ** 2, (p[2] - rc[2]) / ra[2] ** 2]))
            u, v, w = frame(nrm)
            f.add(Ellipsoid(p, (0.56, 0.56, 0.14), np.column_stack([u, v, w])), k=0.06)  # crest disc
            f.add(Ellipsoid(p + nrm * 0.1, (0.26, 0.26, 0.12), np.column_stack([u, v, w])), k=0.06)  # its boss
    # ---- arms in wide hanging sleeves: right raises the sake dish, left grips the kanabo
    sh_r = tc + np.array([-2.7, 0, 1.9])
    el_r = sh_r + np.array([-1.2, -1.6, -1.0])
    hd_r = el_r + np.array([0.4, -1.0, 2.0])
    sh_l = tc + np.array([2.7, 0, 1.9])
    el_l = sh_l + np.array([1.2, -1.2, -1.6])
    hd_l = el_l + np.array([0.6, -0.8, 0.6])
    for sx, sh, el in ((-1, sh_r, el_r), (1, sh_l, el_l)):
        f.add(Sphere(sh + np.array([-sx * 0.3, -0.1, -0.1]), 1.25), k=0.5)  # shoulder (deltoid) under the robe
        f.add(Tube([sh, el], [1.25, 1.15]), k=0.4)  # upper sleeve
        sc = el + np.array([sx * 0.15, 0.5, -1.25])
        f.add(Ellipsoid(sc, (1.05, 1.65, 2.05), rot_matrix(sx * 6, 0, 0)), k=0.45)  # the hanging sleeve
        # deep folds hanging down the sleeve: grooves over its outer and front faces
        for az in np.linspace(sx * 35, sx * 155, pick(4, 3)):
            P = _ray_path(f, sc, [_dir(az, e) for e in (55, 25, -5, -35)], 4.0)
            if P is not None:
                S = spline(P, 3)
                f.sub(Tube(S, [pick(0.3, 0.45)] * len(S)), k=0.15)
        # a few roundel crests on the sleeve
        for (az, e) in ((sx * 75, 10), (sx * 110, -25), (sx * 140, 20)):
            p = f.surface_point(sc, _dir(az, e), 4.0)
            if p is not None:
                u, v, w = frame(_n(p - sc))
                f.add(Ellipsoid(p, (0.5, 0.5, 0.14), np.column_stack([u, v, w])), k=0.06)
    # bare forearms and fists
    for el, hd in ((el_r, hd_r), (el_l, hd_l)):
        f.add(Tube([el + (hd - el) * 0.1, hd], [0.9, 0.72]), k=0.3)
        f.add(Ellipsoid(el + (hd - el) * 0.4, (0.85, 0.85, 0.85)), k=0.3)  # forearm muscle
        f.add(Sphere(hd, 0.75), k=0.15)
    # ---- sakazuki: a shallow bowl on a foot ring, brimming with sake, a drip over the rim
    sd = hd_r + np.array([0.0, -0.5, 0.95])  # centre of the bowl's bottom
    rr, hh = 2.15, 0.95
    Rs = (rr * rr + hh * hh) / (2 * hh)
    C = sd + np.array([0, 0, Rs])
    tw = pick(0.62, 0.7)
    rim = sd[2] + hh

    def bowl(X, Y, Z):
        L = np.sqrt((X - C[0]) ** 2 + (Y - C[1]) ** 2 + (Z - C[2]) ** 2)
        return np.maximum(np.maximum(L - Rs, (Rs - tw) - L), Z - rim)
    box = (sd - np.array([rr + 0.5, rr + 0.5, 0.6]), sd + np.array([rr + 0.5, rr + 0.5, hh + 0.5]))
    f.add(Func(bowl, *box), k=0.05)
    rim_r = math.sqrt(Rs * Rs - (Rs - hh) ** 2)
    f.add(Torus(np.array([sd[0], sd[1], rim]), (0, 0, 1), rim_r - tw * 0.45, tw * 0.55), k=0.06)  # rolled lip
    lz = rim - 0.1
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - C[0]) ** 2 + (Y - C[1]) ** 2 + (Z - C[2]) ** 2) - (Rs - tw * 0.5), Z - lz), *box), k=0.12)  # the sake
    if not config.FDM:
        for rq in (0.55, 1.15):  # rings of ripples spreading over the sake
            f.add(Torus(np.array([sd[0] + 0.2, sd[1] - 0.1, lz - 0.04]), (0, 0, 1), rq, 0.1), k=0.05)
    f.add(Func(lambda X, Y, Z: np.maximum(np.abs(np.sqrt((X - sd[0]) ** 2 + (Y - sd[1]) ** 2) - 0.9) - pick(0.2, 0.3), np.abs(Z - (sd[2] - 0.05)) - 0.3),
               sd - np.array([1.5, 1.5, 0.5]), sd + np.array([1.5, 1.5, 0.5])), k=0.05)  # foot ring (kodai)
    ph0 = math.asin(rim_r / Rs)
    dr = []
    for ph in np.linspace(ph0, 0.75 * ph0, 4):  # drip running down the front
        dr.append(C + np.array([0.35 * math.sin(ph) * Rs, -0.94 * math.sin(ph) * Rs, -math.cos(ph) * Rs]) + np.array([0.35, -0.94, 0]) * 0.05)
    f.add(Tube(dr, [rf(0.3)] * 4), k=0.08)
    f.add(Sphere(dr[-1] + np.array([0, 0, -0.15]), pick(0.36, 0.45)), k=0.08)  # the drop
    for j in range(3):  # fingers curled up round the foot ring
        a = math.radians(-60 + 60 * j)
        q = np.array([sd[0] + 1.05 * math.cos(a), sd[1] + 1.05 * math.sin(a), sd[2] - 0.1])
        f.add(Tube([hd_r + np.array([0.3 * math.cos(a), 0.3 * math.sin(a), 0.3]), q], [0.36, 0.33]), k=0.12)
    f.add(Tube([hd_r + np.array([-0.3, -0.2, 0.2]), sd + np.array([-1.0, -0.6, 0.0])], [0.36, 0.33]), k=0.12)  # thumb
    # ---- octagonal kanabo with pyramidal iron studs, an iron collar and a round grip
    kb0 = np.array([hd_l[0] + 0.6, hd_l[1] - 0.9, T - 0.3])
    ka = hd_l + np.array([0.05, -0.15, 0.95])  # the head starts just above the fist
    kb1 = hd_l + np.array([0.3, 0.6, 4.7])
    gdir = _n(ka - kb0)
    f.add(Tube([kb0, hd_l - gdir * 0.3, ka], [0.5, 0.45, 0.48]), k=0.05)  # round grip
    f.add(Sphere(kb0 + gdir * 0.2, 0.62), k=0.05)  # pommel
    for t in (0.2, 0.4, 0.6):  # cord wraps on the grip
        q = kb0 + (hd_l - kb0) * t
        f.add(Cone(q - gdir * 0.3, q + gdir * 0.3, 0.56), k=0.08)
    oct_f, (ou, ov, ow, oL) = _octagon(ka, kb1, 0.6, 0.95)
    f.add(oct_f, k=0.04)
    f.add(_octagon(ka - ow * 0.05, ka + ow * 0.4, 0.72, 0.75)[0], k=0.03)  # iron collar
    nrow = 6
    for i in range(pick(nrow, nrow - 1)):  # FDM: no top row next to the bevel
        s = 0.75 + (oL - 1.35) * i / (nrow - 1)
        r = 0.6 + 0.35 * s / oL
        for kf in range(8):
            if (kf + i) % 2:
                continue
            th = kf * math.pi / 4
            nk = ou * math.cos(th) + ov * math.sin(th)
            f.add(_pyramid(ka + ow * s + nk * (r - 0.02), nk, ow, pick(0.27, 0.32), pick(0.36, 0.42)), k=0.015)
    # ---- the head: heavy brow, bulging eyes, tusks
    hc = tc + np.array([0, -0.6, 4.0])
    f.add(Tube([tc + np.array([0, -0.2, 2.6]), hc + np.array([0, 0.4, -1.0])], [1.35, 1.2]), k=0.5)  # bull neck
    for sx in (-1, 1):
        f.add(Tube([hc + np.array([sx * 0.7, -0.6, -1.2]), tc + np.array([sx * 0.4, -1.1, 2.3])], [0.32, 0.3]), k=0.25)  # neck tendons
    f.add(Ellipsoid(hc, (1.7, 1.6, 1.8)), k=0.4)
    f.add(Ellipsoid(hc + np.array([0, -1.3, 0.75]), (1.5, 0.5, 0.4)), k=0.2)  # heavy brow
    f.sub(Cone(hc + np.array([0, -1.85, 1.15]), hc + np.array([0, -1.7, 0.85]), 0.1), k=0.08)  # scowl furrow
    f.sub(Ellipsoid(hc + np.array([0, -1.45, -0.85]), (1.0, 0.4, 0.3)), k=0.05)  # grin
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.65, -1.45, 0.3])
        f.add(Sphere(e, 0.4), k=0.04)
        f.sub(Sphere(e + np.array([0, -0.33, 0]), 0.18), k=0.02)
        f.add(Cone(hc + np.array([sx * 0.7, -1.3, -1.1]), hc + np.array([sx * 0.8, -1.5, -0.2]), 0.3, rf(0.15)), k=0.03)  # upward tusks
        f.add(Ellipsoid(hc + np.array([sx * 1.65, -0.1, 0.1]), (0.25, 0.5, 0.7), rot_matrix(0, 0, sx * 15)), k=0.15)  # ears
    f.add(Cone(hc + np.array([0, -1.6, 0.3]), hc + np.array([0, -2.1, -0.2]), 0.45, 0.55), k=0.15)  # broad nose
    # hair: a cap from the hairline back, from which the horns grow and the mane falls
    f.add(Ellipsoid(hc + np.array([0, 0.3, 0.45]), (1.85, 1.68, 1.62)), k=0.2)
    hcc = hc + np.array([0, 0.1, 0.2])
    for az in np.linspace(-55, 55, 9):  # strands swept back from the hairline over the crown
        P = _ray_path(f, hcc, [_dir(az, 36), _dir(az * 0.8, 60), _dir(az * 0.5, 82), _dir(180 - az * 1.2, 62), _dir(180 - az * 1.5, 35)], 3.0, inset=0.06)
        if P is not None:
            S = spline(P, 3)
            f.add(Tube(S, [0.22] * len(S)), k=0.1)
    # five curved horns of different length, rising out of the hairline
    tops = []
    horns = (  # azimuth, elevation of the root; length; curl direction; root radius
        (0, 58, 2.5, np.array([0, 1.0, 0.1]), 0.66),
        (-26, 46, 2.2, np.array([-1.0, 0.2, 0.25]), 0.58),
        (29, 48, 1.8, np.array([1.0, 0.35, 0.1]), 0.55),
        (-60, 28, 1.7, np.array([-0.5, -0.8, 0.2]), 0.52),
        (57, 31, 1.5, np.array([0.55, -0.8, 0.35]), 0.5),
    )
    for (az, el, L, cdir, r0) in horns:
        d = _dir(az, el)
        p = f.surface_point(hcc, d, 3.0)
        if p is None:
            p = hcc + d * 1.7
        o = _n(d + np.array([0, 0, 0.6]))
        c = _n(cdir)
        Q = [p - d * 0.35, p + o * 0.35 * L, p + o * 0.65 * L + c * 0.3 * L, p + o * 0.75 * L + c * 0.75 * L]
        S = spline(Q, 4)
        rs = [r0 + (rf(0.14) - r0) * (i / (len(S) - 1)) ** 1.5 for i in range(len(S))]
        f.add(Tube(S, rs), k=0.12)
        if not config.FDM:
            for i in (2, 4):  # growth rings near the root
                f.add(Torus(S[i], _n(S[i + 1] - S[i - 1]), rs[i] - 0.02, 0.07), k=0.03)
        tops.append(max(q[2] + r for q, r in zip(S, rs)))
    # long wild mane: clumps falling from the hair cap over the back and shoulders
    for j in range(24):
        az = 68 + 224 * j / 23 + rng.uniform(-5, 5)
        el = rng.uniform(5, 30)
        d = _dir(az, el)
        p = f.surface_point(hcc, d, 3.0)
        if p is None:
            continue
        dh = _n(np.array([d[0], d[1], 0]))
        L = rng.uniform(3.0, 4.6)
        wig = rng.normal(0, 0.35, (3, 3))
        Q = [p - d * 0.3, p + dh * 0.6 + np.array([0, 0, -0.25]) + wig[0] * 0.4, p + dh * 1.3 + np.array([0, 0.3, -1.3]) + wig[1],
             p + dh * (1.5 + rng.uniform(0, 0.6)) + np.array([0, 0.5, -L]) + wig[2]]
        if any(np.hypot(q[0] - sd[0], q[1] - sd[1]) < rr + 0.6 and q[2] > sd[2] - 1.2 for q in Q):
            continue  # keep clear of the sake dish
        S = spline(Q, 3)
        rs = [0.55 - (0.55 - rf(0.3)) * (i / (len(S) - 1)) for i in range(len(S))]
        f.add(Tube(S, rs), k=0.2)
    HEAD_TOP = float(max(tops) - H)
    # ---- sake cask with hoops and a ladle
    ck = np.array([-6.0, 3.5, T])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - ck[0]) ** 2 + (Y - ck[1]) ** 2) - (1.7 + 0.15 * np.sin(np.clip((Z - ck[2]) / 3.6, 0, 1) * math.pi)), np.maximum(Z - (ck[2] + 3.6), (ck[2] - 0.6) - Z)),
               ck - np.array([2.0, 2.0, 0.7]), ck + np.array([2.0, 2.0, 3.7])), k=0.05)
    for z in (0.7, 2.9):
        f.add(Torus(ck + np.array([0, 0, z]), (0, 0, 1), 1.85, 0.3), k=0.02)
    f.add(Tube([ck + np.array([0.3, 0, 3.6]), ck + np.array([1.6, -1.2, 5.0])], [0.3, 0.3]), k=0.03)  # ladle handle
    f.add(Cone(ck + np.array([0.0, 0.2, 3.5]), ck + np.array([0.0, 0.2, 4.1]), 0.55, 0.6), k=0.03)
    # ---- the defeated samurai's kabuto lying on the floor before him, a little askew
    kc = np.array([-5.6, -6.4, G + 1.0])
    Rk = rot_matrix(6, -10, -35)

    def kabuto(x, y, z):
        out = np.maximum(np.sqrt((x / 1.55) ** 2 + (y / 1.6) ** 2 + (z / 1.3) ** 2) * 1.4 - 1.4, -z - 0.15)  # bowl
        rq = np.sqrt(x * x + y * y)
        for (z0, r0) in ((-0.1, 1.65), (-0.55, 1.85), (-1.0, 2.05)):  # neck-guard lames, open at the face
            lame = np.maximum(rq - (r0 + 0.5 * (z0 - z)), np.abs(z - (z0 - 0.2)) - 0.3)
            lame = np.maximum(lame, -y - 0.4)
            out = np.minimum(out, lame)
        return out
    f.add(_local(kabuto, kc, Rk, 3.2), k=0.05)
    for i in range(12):  # standing ribs (suji) up the bowl
        a = i * math.pi / 6
        P = [kc + Rk @ np.array([1.52 * math.cos(a) * math.cos(t), 1.57 * math.sin(a) * math.cos(t), 1.27 * math.sin(t)]) for t in np.linspace(0.05, 1.25, 5)]
        f.add(Tube(P, [pick(0.13, 0.2)] * 5), k=0.04)
    f.add(Torus(kc + Rk @ np.array([0, 0, 1.25]), Rk @ np.array([0, 0, 1.0]), 0.3, pick(0.13, 0.2)), k=0.04)  # tehen ring
    f.add(Ellipsoid(kc + Rk @ np.array([0, -1.45, -0.05]), (1.2, 0.6, 0.3), Rk @ rot_matrix(-20, 0, 0)), k=0.06)  # visor
    for sx in (-1, 1):
        f.add(Ellipsoid(kc + Rk @ np.array([sx * 1.6, -1.0, -0.15]), (0.32, 0.6, 0.5), Rk @ rot_matrix(0, 0, sx * 40)), k=0.1)  # fukigaeshi turnbacks
        f.add(Tube([kc + Rk @ np.array([sx * 0.3, -1.6, 0.25]), kc + Rk @ np.array([sx * 0.9, -2.0, 1.0]), kc + Rk @ np.array([sx * 1.2, -1.9, 1.8])], [0.3, 0.27, rf(0.24)]), k=0.05)  # kuwagata
    # ---- grow for FDM, then clip to the base
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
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


def measure_height(m):
    """Top of his horns above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shuten_doji.py",
#  "items": [
#   {"id": "detail:shuten_doji", "name": "Shuten-doji", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/shuten_doji.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["mountain"],
#     "features": ["curved horns", "defeated samurai's kabuto", "five horns", "muscular chest", "oni king", "patterned robe", "red face", "sake"],
#     "gear": ["sake cask", "sake dish", "samurai helmet"],
#     "origin": ["japanese"],
#     "pose": ["seated cross-legged, raising a sake dish"],
#     "race": ["shuten_doji"],
#     "role": ["oni king"],
#     "weapons": ["kanabo"]}}
#  ]}
# ///
