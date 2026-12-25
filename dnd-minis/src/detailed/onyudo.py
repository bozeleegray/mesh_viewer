"""Onyudo, Large, 50 mm base: the great priest of Japanese folklore, a gigantic shaven-headed monk who
appears on mountain roads at night, growing taller the longer one looks up at him; looking down at his feet
makes him shrink away. He towers over a tiny frightened traveller on the road, rising out of a bank of
mist, his robe and stole hanging in heavy folds, a ringed priest's staff (shakujo) in one hand and the other
reaching down, his heavy-browed face leaning over to look at the traveller.

Built directly as one signed-distance field in the 50 mm frame: a mist bank at the giant's feet (merged
lobes), a tall robe (Dress) with a kesa stole draped over one shoulder and its ring, huge sleeves, a reaching
hand with thick fingers, a staff with a ringed finial, a big bald head with a heavy brow, deep eyes, broad
nose, a downturned mouth and long earlobes; a tiny traveller (straw hat, cape, walking stick) cowering on
the road.

Base (rocky): a mountain road.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Onyudo", "diam": 50.0, "size": "L", "height": 40.0, "color": (130, 120, 110)}
TAGS = {"category": "monster", "race": "onyudo", "creature_type": "giant", "role": "omen",
        "weapons": ["shakujo staff"], "gear": ["kesa stole"], "armor": "none",
        "features": ["giant monk", "bald head", "mist", "tiny traveller"],
        "pose": "towering over a traveller, leaning down, staff in hand"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _frustum(a, b, ra, rb):
    """A flat-ended truncated cone from a (radius ra) to b (radius rb): no ball caps."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    ax = b - a
    L = float(np.linalg.norm(ax))
    ax = ax / L
    sl = math.atan2(abs(ra - rb), L)

    def fn(X, Y, Z):
        px, py, pz = X - a[0], Y - a[1], Z - a[2]
        h = px * ax[0] + py * ax[1] + pz * ax[2]
        rr = np.sqrt(np.maximum(px ** 2 + py ** 2 + pz ** 2 - h * h, 0.0))
        return np.maximum((rr - (ra + (rb - ra) * h / L)) * math.cos(sl), np.maximum(-h, h - L))
    m = max(ra, rb) + 0.3
    return Func(fn, np.minimum(a, b) - m, np.maximum(a, b) + m)


def build(seed=9393):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 41.0), config.vox(0.13))
    nz = Noise3(1.5, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.3
    cx, cy = 0.0, 5.0
    fp = config.fdm_pick
    # ---- a rolling, layered mist bank at the giant's feet
    mist = lambda X, Y, Z: 0.22 * nz(X * 0.8, Y * 0.8, Z * 0.8)
    for (n_, rad, z, e, off) in ((16, 11.2, 0.9, (3.4, 2.5, 1.4), 0.0), (14, 9.9, 2.6, (3.1, 2.3, 1.3), 0.25), (12, 8.9, 4.2, (2.8, 2.1, 1.2), 0.5)):
        for j in range(n_):
            a_ = (j + off) * 2 * math.pi / n_
            c = np.array([cx + rad * math.cos(a_), cy + rad * 0.82 * math.sin(a_), G + z + rng.uniform(-0.2, 0.2)])
            f.add(Displace(Ellipsoid(c, e, rot_matrix(0, 0, math.degrees(a_) + 90)), mist, 0.25), k=1.0)  # flat lens of mist
    for (a0, a1, rr) in ((-150, -50, 1.3), (-20, 70, 1.2), (110, 200, 1.4)):  # rolling breakers along the bank's edge, curling over
        pts = []
        for t in np.linspace(a0, a1, 9):
            r_ = math.radians(t)
            pts.append(np.array([cx + 13.4 * math.cos(r_), cy + 12.4 * 0.82 * math.sin(r_), G + 1.0 + 0.4 * math.sin(3 * r_)]))
        f.add(Displace(Tube(pts, [rr * (0.7 + 0.3 * math.sin(math.pi * i / 8)) for i in range(9)]), mist, 0.25), k=0.8)
        tip = pts[-1]
        dd = _n(pts[-1] - pts[-2])
        f.add(Tube(spline([tip, tip + dd * 1.0 + np.array([0, 0, 1.0]), tip + np.array([0, 0, 1.8]) - dd * 0.3], 3), [rr * 0.7, 0.6 * rr, 0.5 * rr, 0.45 * rr, 0.42 * rr, 0.4 * rr, max(0.38 * rr, fp(0.3, 0.5))]), k=0.3)  # curl
    # ---- the towering robe, flowing down into the mist
    drape = lambda X, Y, Z: (0.35 * np.sin(np.arctan2(Y - cy, X - cx) * 5 + 0.7) + 0.25 * np.sin(np.arctan2(Y - cy, X - cx) * 8 + 2.1)) * np.clip((G + 24.0 - Z) / 22.0, 0, 1)
    f.add(Displace(Dress((cx, cy), 4.6, 4.0, G + 24.0, G + 0.5, flare=0.16, folds=(0.32, 11), hem_amp=0.4, bead=0.5, seed=seed), drape, 0.62), k=1.2)
    for j in range(7):  # irregular drapes falling from the waist
        a_ = math.radians(-160 + 50 * j + rng.uniform(-12, 12))
        rt = np.array([cx + 4.4 * math.cos(a_), cy + 3.8 * math.sin(a_), G + 22.0])
        rb = np.array([cx + 7.6 * math.cos(a_ + 0.08), cy + 6.6 * math.sin(a_ + 0.08), G + 4.0])
        mid = (rt + rb) / 2 + np.array([math.cos(a_) * 0.3, math.sin(a_) * 0.3, 0])
        f.add(Tube([rt, mid, rb], [0.6, rng.uniform(0.7, 1.0), rng.uniform(0.8, 1.2)]), k=1.0)
    ch = np.array([cx, cy - 0.6, G + 26.5])
    f.add(Ellipsoid(ch, (5.0, 3.8, 4.0)), k=1.2)  # massive chest and shoulders
    # kesa: a flat patchwork stole over the left shoulder and across the chest: rectangular panels, raised seams and borders
    st = spline([np.array([cx + 4.0, cy - 0.7, G + 29.5]), np.array([cx + 1.0, cy - 4.2, G + 26.5]), np.array([cx - 3.0, cy - 3.8, G + 20.0]),
                 np.array([cx - 4.6, cy - 2.2, G + 15.0])], 4)
    kt = fp(0.3, 0.45)
    for i in range(len(st) - 1):
        d = _n(st[i + 1] - st[i])
        side = _n(np.cross(d, np.array([0, -1.0, 0.2])))
        nn = _n(np.cross(side, d))
        L = float(np.linalg.norm(st[i + 1] - st[i]))
        c0 = (st[i] + st[i + 1]) / 2
        f.add(Box(c0, np.array([1.9, L / 2 + 0.05, kt]), min(0.2, kt * 0.8), np.column_stack([side, d, nn])), k=0.3)  # panel
        f.add(Tube([st[i] - side * 1.9 + nn * kt * 0.5, st[i] + side * 1.9 + nn * kt * 0.5], [fp(0.22, 0.38)] * 2), k=0.06)  # seam between panels
        for sg in (-1, 1):
            f.add(Tube([st[i] + side * sg * 1.9, st[i + 1] + side * sg * 1.9], [fp(0.26, 0.4)] * 2), k=0.08)  # border
        if i % 2 == 0:
            f.add(Tube([c0 + nn * kt * 0.5 - d * L * 0.45, c0 + nn * kt * 0.5 + d * L * 0.45], [fp(0.2, 0.36)] * 2), k=0.06)  # split seam down the panel
    f.add(Torus(st[3] + np.array([0, -0.8, 0]), (0, 1.0, 0.2), 0.8, fp(0.28, 0.42)), k=0.1)  # kesa ring
    # right arm holding the staff; left arm reaching down toward the traveller
    sh = ch + np.array([-4.6, 0.4, 1.0])
    el = sh + np.array([-2.4, -2.2, -6.0])
    hd = el + np.array([0.2, -2.6, 1.2])
    f.add(Tube([sh, el, hd], [2.0, 1.6, 1.2]), k=0.8)
    f.add(Displace(Ellipsoid(el + np.array([-0.4, 0.8, -2.4]), (2.2, 2.4, 3.6), rot_matrix(-10, 0, 0)), lambda X, Y, Z: 0.15 * nz(X, Y, Z), 0.18), k=0.8)  # great sleeve
    f.add(Ellipsoid(hd, (1.0, 1.1, 1.0)), k=0.3)  # fist round the staff
    sb = np.array([hd[0] - 0.2, hd[1] - 0.5, G + 0.5])
    stop = np.array([hd[0] - 0.4, hd[1] - 0.8, G + 34.0])
    f.add(Cone(sb, stop, 0.55, 0.5), k=0.2)  # staff
    fin = stop + np.array([0, 0, 1.6])
    f.add(Torus(fin, (0, 1.0, 0), 1.5, fp(0.3, 0.45)), k=0.1)  # ringed finial
    f.add(Cone(stop, fin + np.array([0, 0, 1.8]), 0.45, rf(0.3)), k=0.1)
    for a in (-60, -20, 20, 60):
        r = math.radians(a)
        f.add(Torus(fin + np.array([1.5 * math.sin(r) * 1.05, 0, -1.5 * math.cos(r) * 0.7]), (1.0, 0, 0), fp(0.5, 0.55), fp(0.18, 0.34)), k=0.04)  # jingle rings
    # left arm reaching down, bent at the elbow, the sleeve slid back from the wrist, the hand cupped over the traveller
    tr = np.array([2.5, -10.5, G - 0.3])
    sh2 = ch + np.array([4.6, 0.4, 1.0])
    el2 = np.array([8.0, -1.0, G + 17.5])
    palm = np.array([2.6, -12.4, G + 9.8])
    fa = _n(palm - el2)
    wr2 = palm - fa * 1.4
    f.add(Tube([sh2, el2], [2.0, 1.55]), k=0.8)  # upper arm
    f.add(Sphere(el2, 1.6), k=0.5)  # elbow
    # great sleeve hanging from the upper arm and elbow, its open mouth fallen back to mid-forearm
    op = el2 + fa * 5.2
    f.add(Displace(_frustum(el2 - fa * 1.2, op, 1.8, 2.55), lambda X, Y, Z: 0.1 * nz(X, Y, Z), 0.12), k=0.6)  # bell of the sleeve
    f.sub(_frustum(op - fa * 2.6, op + fa * 0.4, 1.2, fp(2.0, 1.85)), k=0.15)  # the sleeve's open mouth
    f.add(Displace(Ellipsoid(el2 + fa * 2.2 + np.array([0, 0.6, -1.6]), (1.7, 2.0, 2.2), rot_matrix(-15, 0, 0)), lambda X, Y, Z: 0.12 * nz(X, Y, Z), 0.15), k=0.9)  # cloth sagging under the sleeve
    f.add(Tube([el2, wr2], [1.45, 1.0]), k=0.4)  # forearm
    fu = _n(np.cross(fa, (0, 0, 1)))
    f.add(Ellipsoid(el2 + fa * 3.8 + fu * 0.2, (1.55, 1.45, 3.8), np.column_stack([fu, np.cross(fa, fu), fa])), k=0.6)  # forearm muscle
    # cupped hand, palm down over the traveller, fingers curling down round him
    hu = fu
    hv = _n(np.cross(hu, np.array([0, 0, 1.0])))  # forward
    f.add(Ellipsoid(palm, (1.4, 1.5, 0.75), np.column_stack([hu, -hv, np.array([0, 0, 1.0])])), k=0.4)  # palm
    for j in range(4):
        sp = (j - 1.5) * 0.75
        k0 = palm + hu * sp - hv * 1.25 + np.array([0, 0, 0.15])
        k1 = k0 - hv * 1.1 + np.array([0, 0, -0.4])
        k2 = k1 - hv * 0.5 + np.array([0, 0, -1.2])
        k3 = k2 + hv * 0.35 + np.array([0, 0, -0.8])
        rr = 0.48 - 0.03 * abs(j - 1.5)
        f.add(Tube([k0, k1, k2, k3], [rr, rr * 0.95, rr * 0.88, max(rr * 0.8, fp(0.3, 0.5))]), k=0.15)  # curled finger
    tb = palm - hu * 1.3 + hv * 0.2
    f.add(Tube([tb, tb - hu * 0.9 - hv * 0.6 + np.array([0, 0, -0.6]), tb - hu * 0.9 - hv * 1.3 + np.array([0, 0, -1.6])], [0.55, 0.48, 0.42]), k=0.2)  # thumb
    # ---- the head leaning over
    hc = ch + np.array([0, -3.2, 5.4])
    f.add(Cone(ch + np.array([0, -1.0, 2.6]), hc + np.array([0, 1.0, -2.2]), 2.0, 1.9), k=0.6)  # neck
    Rh = rot_matrix(-15, 0, 0)
    f.add(Ellipsoid(hc + np.array([0, 0.2, 0.3]), (3.1, 3.3, 3.9), Rh), k=0.4)  # tall, domed bald skull
    f.add(Ellipsoid(hc + np.array([0, 1.4, 0.9]), (2.8, 2.4, 2.8), Rh), k=1.0)  # occipital swell
    f.add(Ellipsoid(hc + np.array([0, -1.0, -2.0]), (2.7, 2.4, 2.0)), k=0.8)  # jaw
    fy = hc[1] - 3.1
    f.add(Ellipsoid(np.array([hc[0], fy + 0.75, hc[2] + 1.25]), (2.4, 0.9, 0.75), Rh), k=1.0)  # heavy brow, blended into the skull
    for (dz, w) in ((2.0, 1.4), (2.45, 1.15)):  # furrows across the forehead
        pts = [np.array([hc[0] + x, fy + 0.45 + 0.12 * abs(x) + 0.35 * (dz - 2.1), hc[2] + dz - 0.12 * x * x]) for x in np.linspace(-w, w, 7)]
        f.sub(Tube(pts, [fp(0.2, 0.28)] * 7), k=0.08)
    for sx in (-1, 1):
        f.sub(Tube([np.array([hc[0] + sx * 0.35, fy + 0.15, hc[2] + 1.0]), np.array([hc[0] + sx * 0.45, fy + 0.35, hc[2] + 1.9])], [fp(0.18, 0.26)] * 2), k=0.06)  # scowl furrow
        e = np.array([hc[0] + sx * 1.25, fy + 0.6, hc[2] + 0.4])
        f.sub(Ellipsoid(e, (0.85, 0.6, 0.5)), k=0.2)
        f.add(Sphere(e + np.array([0, 0.25, -0.1]), 0.5), k=0.05)  # deep eye glaring down
        f.add(Ellipsoid(e + np.array([0, -0.15, 0.42]), (0.8, 0.35, 0.22), rot_matrix(0, -sx * 12, 0)), k=0.1)  # hooded lid
        f.add(Ellipsoid(hc + np.array([sx * 1.9, -1.9, -2.3]), (1.0, 0.9, 1.25)), k=0.7)  # heavy jowl
        f.add(Ellipsoid(hc + np.array([sx * 3.0, 0.4, -0.5]), (0.5, 0.95, 1.7), rot_matrix(0, sx * 8, 0)), k=0.35)  # long earlobe, close to the head
        f.sub(Ellipsoid(hc + np.array([sx * 3.3, 0.3, 0.1]), (0.3, 0.5, 0.7)), k=0.1)  # ear hollow
        f.sub(Tube([np.array([hc[0] + sx * 0.95, fy - 0.25, hc[2] - 0.6]), np.array([hc[0] + sx * 1.5, fy + 0.25, hc[2] - 1.9])], [fp(0.18, 0.26)] * 2), k=0.08)  # nasolabial fold
    f.add(Cone(np.array([hc[0], fy + 0.3, hc[2] + 0.5]), np.array([hc[0], fy - 0.6, hc[2] - 0.9]), 0.6, 0.95), k=0.4)  # broad nose
    f.add(Ellipsoid(np.array([hc[0], fy + 0.55, hc[2] - 2.1]), (1.4, 0.5, 0.35)), k=0.3)  # heavy upper lip
    mouth = [np.array([hc[0] + x, fy + 0.65, hc[2] - 2.4 - 0.3 * (abs(x) / 1.3)]) for x in (-1.3, -0.65, 0, 0.65, 1.3)]
    f.sub(Tube(mouth, [fp(0.2, 0.28)] * 5), k=0.05)  # stern mouth, a hard line turned down at the corners
    HEAD_TOP = float(max(hc[2] + 3.7, fin[2] + 1.8) - H)
    # ---- the traveller, fallen back on one hand, looking up, a paper lantern held out
    T0 = tr + np.array([0.0, 0.0, 0.45])
    pel = T0 + np.array([0.0, 0.0, 1.35])
    chs = T0 + np.array([0.0, -1.65, 3.9])
    f.add(Tube([pel, chs], [1.28, 1.12]), k=0.3)  # body leaning back
    f.add(Ellipsoid(pel + np.array([0.0, 0.15, -0.15]), (1.5, 1.35, 1.05)), k=0.3)
    for j in range(12):  # straw rain cape over the shoulders
        a_ = j * 2 * math.pi / 12
        top = chs + np.array([0.75 * math.cos(a_), 0.68 * math.sin(a_), 0.6])
        f.add(Cone(top, top + np.array([1.1 * math.cos(a_), 0.98 * math.sin(a_) - 0.45, -2.4]), 0.42, rf(0.24)), k=0.08)
    hd_t = chs + np.array([0.0, -0.525, 1.875])
    f.add(Cone(chs + np.array([0.0, 0.0, 0.6]), hd_t, 0.5, 0.5), k=0.15)  # neck
    f.add(Ellipsoid(hd_t, (0.93, 0.93, 1.02), rot_matrix(35, 0, 0)), k=0.2)  # head tipped back
    nose = hd_t + np.array([0.0, 0.675, 0.6])
    f.add(Sphere(nose, rf(0.25)), k=0.05)
    f.sub(Ellipsoid(hd_t + np.array([0.0, 0.63, 0.075]), (0.3, 0.18, 0.24)), k=0.03)  # mouth open in fright
    for sx in (-1, 1):
        f.sub(Sphere(hd_t + np.array([sx * 0.25, 0.4, 0.4]), fp(0.19, 0.24)), k=0.02)  # wide eyes, looking up
        kn = pel + np.array([sx * 0.55, 1.7, 0.7])
        ft = pel + np.array([sx * 0.7, 3.1, -0.7])
        f.add(Tube([pel + np.array([sx * 0.45, 0.2, 0]), kn, ft], [0.68, 0.6, 0.5]), k=0.15)  # legs out toward the giant
        f.add(Ellipsoid(ft + np.array([0.0, 0.375, 0.15]), (0.45, 0.75, 0.38)), k=0.08)  # straw sandal
    # left hand propped behind on the road
    shl = chs + np.array([-1.125, 0.0, 0.3])
    hl = T0 + np.array([-1.95, -3.9, 0.15])
    f.add(Tube([shl, shl + np.array([-0.6, -1.35, -1.5]), hl], [0.5, 0.45, 0.42]), k=0.12)
    f.add(Ellipsoid(hl, (0.52, 0.6, 0.3)), k=0.06)
    # right arm holding a paper lantern up on a short pole
    shr = chs + np.array([1.125, 0.0, 0.3])
    hr = shr + np.array([1.35, 0.9, 1.5])
    f.add(Tube([shr, shr + np.array([1.05, 0.0, 0.3]), hr], [0.5, 0.45, 0.42]), k=0.12)
    f.add(Sphere(hr, 0.48), k=0.06)
    ptip = hr + np.array([2.25, 0.6, 0.75])
    f.add(Cone(hr, ptip, rf(0.28), rf(0.26)), k=0.04)  # pole
    lc = ptip + np.array([0.0, 0.0, -1.875])
    f.add(Cone(ptip, lc + np.array([0.0, 0.0, 1.05]), rf(0.15), rf(0.15)), k=0.03)  # cord
    f.add(Ellipsoid(lc, (0.93, 0.93, 1.17)), k=0.05)  # chochin paper lantern
    for dz in (-0.68, -0.23, 0.23, 0.68):
        f.add(Torus(lc + np.array([0, 0, dz]), (0, 0, 1.0), 0.93 * math.sqrt(1 - (dz / 1.17) ** 2), fp(0.16, 0.3)), k=0.03)  # bamboo hoops
    for dz in (-1.17, 1.17):
        f.add(Cone(lc + np.array([0, 0, dz * 0.95]), lc + np.array([0, 0, dz * 1.12]), 0.55, 0.55), k=0.04)  # top and bottom rims
    # his straw hat knocked off behind him, and the dropped walking stick
    hh = T0 + np.array([-0.6, -5.7, 0.15])
    f.add(Cone(hh, hh + np.array([0.45, -0.6, 0.9]), 1.9, 0.3), k=0.1)
    f.add(Cone(T0 + np.array([1.5, 0.45, 0.0]), T0 + np.array([4.8, -2.1, 0.0]), rf(0.32), rf(0.32)), k=0.05)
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


def measure_height(m):
    """Top of the staff finial or the head, whichever is higher, above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/onyudo.py",
#  "items": [
#   {"id": "detail:onyudo", "name": "Onyudo", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.0, "preview": "dnd-minis/previews/detail/onyudo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["mountain"],
#     "features": ["bald head", "giant monk", "mist", "tiny traveller"],
#     "gear": ["kesa stole"],
#     "origin": ["japanese"],
#     "pose": ["towering over a traveller, leaning down, staff in hand"],
#     "race": ["onyudo"],
#     "role": ["omen"],
#     "weapons": ["shakujo staff"]}}
#  ]}
# ///
