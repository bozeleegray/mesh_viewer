"""Kiyohime, Large, 50 mm base: the serpent-demon of the Dojoji legend. Spurned by the monk Anchin, the
girl Kiyohime pursued him, swam a river and turned into a great serpent; Anchin hid under the temple bell of
Dojo-ji, and she coiled round the bell and burned him alive inside it with her fury. A great bronze temple bell
lies on the temple flagstones, its hanging dragon-loop on top; the serpent's coils wrap round it three
times, and from the top rises her upper body with a hannya face: horns, a wide fanged mouth, wild hair and a
kimono torn into scales.

Built directly as one signed-distance field in the 50 mm frame: the bell (a flared bronze shell with a
rounded crown, the dragon-head hanging loop, raised bands, a grid of nipple bosses in panels, two striking
pads), the serpent (a thick scaled body spiralling three turns round the bell and trailing off on the
stones, belly plates), the woman (kimono torso with crossed collar and sleeves, clawed hands gripping the
bell's crown, a hannya head with long horns, glaring eyes, a wide jaw with fangs, wild hair),.

Base (flagstone): a temple courtyard.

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

META = {"name": "Kiyohime", "diam": 50.0, "size": "L", "height": 32.0, "color": (110, 130, 100)}
TAGS = {"category": "monster", "race": "kiyohime", "creature_type": "monstrosity", "role": "avenger",
        "weapons": [], "gear": ["temple bell"], "armor": "none",
        "features": ["serpent body", "scales", "hannya face", "horns", "coiled round a bell"],
        "pose": "coiled three times round a temple bell, rearing from its crown"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _flame(f, root, out, length, r0, rng, rf):
    """A flat, flickering tongue of flame from root along out: a sheet that swells above its root,
    sways side to side and tapers to a point."""
    a = _n(out)
    side = _n(np.cross(a, np.array([0, 1.0, 0.0])) + np.array([1e-6, 0, 0]))
    ph = rng.uniform(0, 6)
    pts = [root] + [root + a * length * t + side * math.sin(ph + 3.5 * t) * 0.32 * length * t for t in (0.25, 0.5, 0.75, 1.0)]
    Q = spline(pts, 3)
    n = len(Q)
    th = config.fdm_pick(0.32, 0.47)
    for i in range(n - 1):
        t = i / (n - 2)
        tg = _n(Q[i + 1] - Q[i])
        pw = _n(np.cross(np.array([0, 1.0, 0]), tg) + np.array([0, 1e-6, 0]))
        if abs(np.dot(pw, tg)) > 0.9:
            pw = _n(np.cross(np.array([1.0, 0, 0]), tg))
        nn = np.cross(tg, pw)
        w = max(th, r0 * 1.5 * (1 - t) ** 0.8 * (0.8 + 0.2 * math.sin(math.pi * min(1.0, t * 1.8))))
        seg = float(np.linalg.norm(Q[i + 1] - Q[i]))
        f.add(Ellipsoid((Q[i] + Q[i + 1]) / 2, (w, th, seg * 0.75 + th), np.stack([pw, nn, tg], 1)), k=0.3 if i == 0 else 0.12)


def build(seed=7007):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 34.0), config.vox(0.125))
    nz = Noise3(0.7, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.3
    # ---- the bronze bell
    bc = np.array([0.0, 2.0])
    BH = 17.0  # bell height
    def bell_r(z):
        t = np.clip((z - G) / BH, 0, 1)
        return 8.2 - 2.2 * t ** 0.6 - 0.6 * np.exp(-((t - 0.04) / 0.04) ** 2) * 0  # slight flare at the lip
    bell = Func(lambda X, Y, Z: np.maximum(np.sqrt((X - bc[0]) ** 2 + (Y - bc[1]) ** 2) - bell_r(Z), np.maximum(G - Z, Z - (G + BH))),
                np.array([bc[0] - 9, bc[1] - 9, G - 0.5]), np.array([bc[0] + 9, bc[1] + 9, G + BH + 0.5]))
    f.add(bell, k=0.2)
    top = np.array([bc[0], bc[1], G + BH])
    f.add(Ellipsoid(top, (6.0, 6.0, 3.0)), k=0.8)  # rounded crown
    f.add(Torus(top + np.array([0, 0, 3.4]), (1.0, 0, 0), 1.6, 0.6), k=0.3)  # dragon-head hanging loop
    for sx in (-1, 1):
        f.add(Ellipsoid(top + np.array([sx * 1.4, 0, 2.6]), (1.0, 0.8, 0.9)), k=0.3)  # its two dragon heads
    for z in (G + 1.2, G + 6.0, G + 12.0):
        f.add(Torus(np.array([bc[0], bc[1], z]), (0, 0, 1.0), float(bell_r(z)) + 0.1, 0.4), k=0.15)  # raised bands
    for k_ in range(4):  # boss panels between the upper bands
        a0 = k_ * math.pi / 2 + math.pi / 4
        for i in range(3):
            for j in range(3):
                z = G + 12.8 + 1.0 * j
                a = a0 + (i - 1) * 0.16
                r = float(bell_r(z))
                f.add(Sphere(np.array([bc[0] + r * math.cos(a), bc[1] + r * math.sin(a), z]), 0.42), k=0.08)
    for a in (math.radians(-90 - 40), math.radians(-90 + 40)):  # striking pads (lotus)
        r = float(bell_r(G + 4.0))
        p = np.array([bc[0] + r * math.cos(a), bc[1] + r * math.sin(a), G + 4.0])
        f.add(Torus(p, _n(np.array([math.cos(a), math.sin(a), 0])), 1.0, 0.3), k=0.1)
    fp = config.fdm_pick
    # ---- the serpent body: two loose turns round the bell, gaps between them so its bands and bosses show
    NT, Z0, ZR = 2.0, G + 1.6, 10.6
    hz = lambda t: Z0 + t * ZR
    hr = lambda t: float(bell_r(hz(t))) + 1.75
    pts = []
    for t in np.linspace(0, 1, 56):
        a_ = -math.pi / 2 + t * NT * 2 * math.pi
        pts.append(np.array([bc[0] + hr(t) * math.cos(a_), bc[1] + hr(t) * math.sin(a_), hz(t)]))
    tail = [np.array([bc[0] - 5.0, bc[1] - 15.5, G + 0.5]), np.array([bc[0] - 3.4, bc[1] - 13.0, G + 0.8]), np.array([bc[0] - 1.2, bc[1] - 11.2, G + 1.2]), pts[0] + np.array([0, -0.5, -0.2])]
    tl = spline(tail, 5)[:-1]
    body = tl + pts
    nb = len(body)
    ntl = len(tl)
    rad = [max(fp(0.32, 0.5), 1.8 * min(1.0, (i / (ntl + 6)) ** 0.8)) for i in range(nb)]  # tapering to a fine tail
    RT = 1.8

    def scales(X, Y, Z):  # overlapping scale rows on the coils, transverse belly plates on the inner underside
        th = np.arctan2(Y - bc[1], X - bc[0])
        rho = np.sqrt((X - bc[0]) ** 2 + (Y - bc[1]) ** 2)
        best_t, best_dz = None, None
        for k_ in range(3):
            t = (th + math.pi / 2 + 2 * math.pi * k_) / (NT * 2 * math.pi)
            dz = np.abs(Z - (Z0 + t * ZR))
            if best_t is None:
                best_t, best_dz = t, dz
            else:
                m_ = dz < best_dz
                best_t = np.where(m_, t, best_t)
                best_dz = np.where(m_, dz, best_dz)
        t = np.clip(best_t, 0, 1)
        zc = Z0 + t * ZR
        rc = bell_r(zc) + 1.75
        phi = np.arctan2(Z - zc, rho - rc)
        s_ = t * 95.0
        v = phi * RT / 0.85
        u = s_ / 0.95 + 0.5 * (np.floor(v) % 2)
        fu, fv = u - np.floor(u), v - np.floor(v)
        scale_h = 0.2 * fu ** 0.8 * (1 - (2 * fv - 1) ** 2) ** 0.5
        belly = np.clip((-np.cos(phi + 0.6) - 0.35) * 3.0, 0, 1)  # inner, lower side
        fs = s_ / 0.75 - np.floor(s_ / 0.75)
        plate_h = 0.2 * fs ** 0.6
        on = (np.abs(rho - rc) < 2.6) & (np.abs(Z - zc) < 2.6) & (best_t > -0.02) & (best_t < 1.02)
        return np.where(on, -(scale_h * (1 - belly) + plate_h * belly), 0.0)
    f.add(Displace(Tube(body, rad), scales, 0.22), k=0.3)
    # ---- flames of her fury rising off the coils and the hot bell
    for j in range(10):
        t = 0.06 + 0.095 * j
        i = ntl + int(t * (len(pts) - 1))
        p = body[i]
        out = _n(np.array([p[0] - bc[0], p[1] - bc[1], 0]))
        if t > 0.5:  # the upper coil: tall tongues straight up
            _flame(f, p + np.array([0, 0, rad[i] * 0.7]) + out * 0.3, np.array([0, 0, 1.0]) + out * 0.35, rng.uniform(3.4, 4.6), 1.05, rng, rf)
            _flame(f, p + np.array([0, 0, rad[i] * 0.7]) - out * 0.4, np.array([0, 0, 1.0]) - out * 0.2, rng.uniform(2.0, 2.8), 0.75, rng, rf)  # a lesser tongue beside it
        else:  # the lower coil: tongues leaning out, clear of the coil above
            _flame(f, p + out * rad[i] * 0.8 + np.array([0, 0, 0.5]), out * 1.0 + np.array([0, 0, 0.75]), rng.uniform(2.2, 3.0), 0.9, rng, rf)
    for j in range(6):  # flames licking off the bell's shoulder between the coils
        a_ = j * 2 * math.pi / 6 + 0.5
        z = G + 13.5
        r_ = float(bell_r(z))
        p = np.array([bc[0] + r_ * math.cos(a_), bc[1] + r_ * math.sin(a_), z])
        _flame(f, p, np.array([math.cos(a_) * 0.5, math.sin(a_) * 0.5, 1.0]), rng.uniform(3.0, 3.8), 0.95, rng, rf)
    # ---- the woman rising from the crown: torn kimono with folds, tatters turning to scales at the waist
    wb = top + np.array([0, -1.0, 1.4])
    tg_end = _n(pts[-1] - pts[-2])
    rise = spline([pts[-1], pts[-1] + tg_end * 2.5 + np.array([0, 0, 1.6]), wb + np.array([0, -1.0, -0.6]), wb], 4)
    rr_ = [1.8 + 0.25 * i / (len(rise) - 1) for i in range(len(rise))]
    f.add(Tube(rise, rr_), k=0.6)  # the serpent body climbing over the crown to her waist
    for i in range(1, len(rise) - 2):  # its scale rows as overlapping rings
        for h_ in (0.0, 0.5):
            q0 = rise[i] + (rise[i + 1] - rise[i]) * h_
            f.add(Torus(q0, _n(rise[i + 1] - rise[i]), rr_[i] - 0.05, fp(0.14, 0.22)), k=0.05)
    ch = wb + np.array([0, -0.8, 4.2])
    f.add(Ellipsoid(ch, (2.4, 1.8, 2.4)), k=0.8)  # torso in the torn kimono
    f.add(Cone(wb + np.array([0, -0.2, 0.3]), ch + np.array([0, 0, -1.2]), 2.1, 2.2), k=0.6)

    def onbod(x, z, lift=0.0):
        q = 1 - (x / 2.4) ** 2 - (z / 2.4) ** 2
        return ch + np.array([x, -1.8 * math.sqrt(max(q, 0.0)) - lift, z])
    for sx in (-1, 1):
        f.add(Tube([onbod(sx * 1.0, 1.8, 0.1), onbod(sx * 0.5, 0.5, 0.15), onbod(-sx * 0.15, -1.4, 0.1)], [0.36] * 3), k=0.12)  # crossed collar
        for (x0, x1) in ((1.6, 1.1), (2.05, 1.75)):  # kimono folds
            f.add(Tube([onbod(sx * x0, 1.4, -0.1), onbod(sx * (x0 + x1) / 2, 0.0, -0.1), onbod(sx * x1, -1.8, -0.15)], [fp(0.22, 0.34)] * 3), k=0.25)
    for j in range(9):  # tatters at the waist, turning to scales as they hang over the serpent
        a_ = math.radians(-160 + 40 * j)
        d = np.array([math.cos(a_), math.sin(a_) * 0.8, 0])
        r0 = wb + np.array([0, 0, 1.4]) + d * 2.0
        tip = r0 + d * 0.9 + np.array([0, 0, -rng.uniform(1.4, 2.2)])
        u_ = _n(tip - r0)
        w_ = _n(np.cross(u_, d))
        f.add(Ellipsoid((r0 + tip) / 2, (float(np.linalg.norm(tip - r0)) * 0.55, 0.5, fp(0.3, 0.46)), np.column_stack([u_, w_, np.cross(u_, w_)])), k=0.2)  # ragged strip
        f.add(Ellipsoid(tip + d * 0.1, (0.45, 0.4, fp(0.3, 0.46)), np.column_stack([u_, w_, np.cross(u_, w_)])), k=0.1)  # scale at its tip
    for sx in (-1, 1):
        sh = ch + np.array([sx * 2.2, 0, 1.2])
        el = sh + np.array([sx * 2.0, -1.4, -2.2])
        hd = top + np.array([sx * 4.6, -3.0, 0.4])
        f.add(Tube([sh, el, hd], [0.85, 0.7, 0.55]), k=0.35)
        f.add(Displace(Ellipsoid(el + np.array([sx * 0.2, 0.4, -1.4]), (1.0, 1.4, 1.9)), lambda X, Y, Z: 0.1 * nz(X * 2, Y * 2, Z * 2), 0.12), k=0.35)  # torn sleeve
        f.add(Ellipsoid(hd, (0.6, 0.65, 0.4)), k=0.12)
        for j in range(4):  # clawed fingers gripping the crown
            d = _n(np.array([-sx * 0.2 + 0.25 * (j - 1.5), -0.6, -0.8]))
            f.add(Tube([hd + d * 0.4, hd + d * 1.1, hd + d * 1.5 + np.array([0, 0.2, -0.3])], [fp(0.26, 0.46), fp(0.24, 0.44), rf(0.22)]), k=0.05)
    # ---- the hannya head, enlarged: golden staring eyes, a gaping jaw, horns curving back
    hc = ch + np.array([0, -1.2, 4.7])
    SH = 1.35
    Hp = lambda v: hc + SH * np.asarray(v, float)
    f.add(Cone(ch + np.array([0, -0.2, 1.8]), Hp((0, 0.3, -1.3)), 0.95, 0.95), k=0.4)
    f.add(Ellipsoid(hc, np.array([1.85, 1.85, 2.1]) * SH), k=0.3)
    f.add(Ellipsoid(Hp((0, -0.6, -1.75)), np.array([1.75, 1.45, 1.1]) * SH), k=0.5)  # wide, heavy jaw
    fy = -1.85
    f.add(Ellipsoid(Hp((0, fy + 0.45, 0.85)), np.array([1.6, 0.45, 0.42]) * SH, rot_matrix(-10, 0, 0)), k=0.25)  # knotted brow
    for sx in (-1, 1):
        f.add(Ellipsoid(Hp((sx * 0.45, fy + 0.3, 1.05)), np.array([0.5, 0.3, 0.32]) * SH, rot_matrix(0, sx * 30, 0)), k=0.12)  # brow knot
        e = Hp((sx * 0.72, fy + 0.25, 0.25))
        f.add(Sphere(e, 0.5 * SH), k=0.05)  # bulging golden eye
        f.add(Torus(e + np.array([0, -0.38 * SH, 0]), (0, 1.0, 0), 0.3 * SH, fp(0.12, 0.2)), k=0.03)  # iris ring
        f.sub(Sphere(e + np.array([0, -0.6 * SH, 0]), 0.18 * SH), k=0.02)  # pupil
        f.add(Ellipsoid(e + np.array([sx * 0.2, 0.05, 0.55]) * np.array([1, 1, SH]), np.array([0.62, 0.22, 0.2]) * SH, rot_matrix(0, -sx * 30, 0)), k=0.06)  # slanted lid
        f.add(Ellipsoid(Hp((sx * 1.05, fy + 0.6, -0.55)), np.array([0.5, 0.35, 0.4]) * SH), k=0.2)  # sharp cheekbone
        horn = spline([Hp((sx * 0.9, 0.2, 1.6)), Hp((sx * 1.5, 0.9, 2.6)), Hp((sx * 1.6, 2.1, 3.1)), Hp((sx * 1.2, 3.0, 2.6))], 4)
        nh = len(horn)
        f.add(Tube(horn, [max(0.55 * (1 - 0.8 * i / (nh - 1)), rf(0.24)) * SH for i in range(nh)]), k=0.15)  # horn sweeping back
        for k_ in range(3):
            f.add(Torus(horn[2 + 2 * k_], _n(horn[3 + 2 * k_] - horn[1 + 2 * k_]), 0.42 * SH * (1 - 0.18 * k_), fp(0.1, 0.18)), k=0.03)  # horn rings
    f.add(Cone(Hp((0, fy + 0.15, 0.3)), Hp((0, fy - 0.15, -0.35)), 0.3 * SH, 0.4 * SH), k=0.15)  # nose
    mc = Hp((0, fy + 0.2, -1.4))
    f.sub(Ellipsoid(mc, np.array([1.35, 0.95, 0.8]) * SH), k=0.1)  # gaping mouth
    f.sub(Ellipsoid(mc + np.array([0, 0.6, -0.1]) * SH, np.array([0.9, 0.7, 0.6]) * SH), k=0.1)  # deep throat
    for sx in (-1, 1):
        for dz in (0.6, -0.6):
            f.add(Cone(mc + np.array([sx * 0.95, 0.25, dz]) * SH, mc + np.array([sx * 0.88, 0.15, dz - math.copysign(0.75, dz)]) * SH, 0.3 * SH, rf(0.2)), k=0.03)  # fangs
    for j in range(14):  # wild hair streaming back
        a_ = math.radians(-120 + 240 * j / 13 + 90)
        d = np.array([math.cos(a_), math.sin(a_), 0])
        if d[1] < -0.5:
            continue
        p0 = Hp((d[0] * 1.4, d[1] * 1.4, 1.0))
        p1 = p0 + np.array([d[0] * 1.6, d[1] * 1.2 + 1.0, -0.4])
        p2 = p1 + np.array([d[0] * 1.2, 1.2, rng.uniform(-1.8, -0.4)])
        f.add(Tube(spline([p0, p1, p2], 3), [max(r, fp(0.3, 0.52)) for r in (0.55, 0.5, 0.46, 0.42, 0.38, 0.35, 0.3)]), k=0.15)
    HEAD_TOP = float(max(hc[2] + 3.4 * SH, max(q[2] for q in horn) + 0.6) - H)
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
    """Top of the horns above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kiyohime.py",
#  "items": [
#   {"id": "detail:kiyohime", "name": "Kiyohime", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/kiyohime.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["temple"],
#     "features": ["coiled round a bell", "hannya face", "horns", "scales", "serpent body"],
#     "gear": ["temple bell"],
#     "origin": ["japanese"],
#     "pose": ["coiled three times round a temple bell, rearing from its crown"],
#     "race": ["kiyohime"],
#     "role": ["avenger"]}}
#  ]}
# ///
