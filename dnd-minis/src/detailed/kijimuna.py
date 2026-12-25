"""Kijimuna, Medium, 25 mm base: the banyan-tree sprite of Okinawan folklore, a mischievous child-sized spirit
with a wild mane of red hair, living in old gajumaru (banyan) trees. It loves fishing and eats only the left eye of
each fish, befriends people and brings them luck, but hates octopus and chickens. It stands on a knot of banyan
roots below its tree's curtain of hanging aerial roots, holding up a fish it has just caught in one hand and a
little fishing rod in the other, grinning.

Built directly as one signed-distance field in the 25 mm frame: a banyan with a squat, braided trunk of fused
stems, a canopy limb and a curtain of aerial roots that reach the ground and take root; the Kijimuna is a skinny
child with long arms, a round belly, knobbly knees, bare feet, a huge shaggy mane of hair, a big-eyed grinning
face and a short grass skirt; it holds a fish by the tail and a bent rod with its line.

Base (rocky): a coral-stone shore with banyan roots.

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

META = {"name": "Kijimuna", "diam": 25.0, "size": "M", "height": 20.0, "color": (150, 70, 40)}
TAGS = {"category": "monster", "race": "kijimuna", "creature_type": "fey", "role": "tree sprite",
        "weapons": [], "gear": ["fishing rod", "fish"], "armor": "none",
        "features": ["wild red hair", "child-sized", "banyan tree", "aerial roots"],
        "pose": "standing on banyan roots holding up a fish and a rod"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=2323):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.0), config.vox(config.fdm_pick(0.088, 0.092)))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    fp = config.fdm_pick
    bark = lambda X, Y, Z: 0.1 * nz(X * 2.5, Y * 2.5, Z * 0.7)
    # ---- the banyan: braided trunk of fused stems
    tb = np.array([2.5, 5.0, G - 0.3])
    for j in range(5):  # separate stems twisting round each other, grooved between, with bark
        a0 = j * 2 * math.pi / 5
        P = [tb + np.array([1.85 * math.cos(a0 + 0.55 * z / 4), 1.45 * math.sin(a0 + 0.55 * z / 4), 4.0 * z]) for z in range(5)]
        f.add(Displace(Tube(spline(P, 3), [1.12 - 0.03 * i for i in range(13)]), bark, 0.12), k=0.18)
    f.add(Tube([tb + np.array([0, 0, 0.5]), tb + np.array([0, 0, 15.0])], [1.0, 0.9]), k=0.2)  # the heartwood the stems wrap
    # roots flaring over the ground
    for a in (-160, -120, -70, -20, 30, 90, 150):
        r = math.radians(a)
        d = np.array([math.cos(r), math.sin(r), 0])
        b = tb + np.array([0, 0, 2.2]) + d * 2.0
        f.add(Tube(spline([b, b + d * 2.4 + np.array([0, 0, -1.6]), b + d * 4.0 + np.array([0, 0, -2.3])], 3), [1.0, 0.85, 0.7, 0.6, 0.55, 0.5, 0.5]), k=0.4)
    # canopy limbs
    top = tb + np.array([0, 0, 14.5])
    limbs = []
    for (dx, dy, dz) in ((-8.0, -1.5, 2.6), (6.0, -2.0, 3.2), (-1.0, 3.0, 3.6)):
        e = top + np.array([dx, dy, dz])
        P = spline([top, top + np.array([dx * 0.45, dy * 0.45, dz * 0.9]), e], 3)
        f.add(Tube(P, [1.4, 1.2, 1.0, 0.9, 0.8, 0.75, 0.7]), k=0.4)
        limbs.append(P)
    # leaf clumps
    spray = lambda X, Y, Z: 0.07 * nz(X * 3.0, Y * 3.0, Z * 3.0)
    for P in limbs:  # layered sprays of leaves: flat tiers, offset, along each limb
        for i, p in enumerate(P[2::2]):
            for tier, (dz, sc) in enumerate(((0.5, 1.0), (1.25, 0.75), (1.9, 0.5))):
                off = np.array([0.4 * math.cos(i * 2.1 + tier), 0.4 * math.sin(i * 2.1 + tier), dz])
                f.add(Displace(Ellipsoid(p + off, (2.0 * sc + 0.3, 1.6 * sc + 0.3, fp(0.52, 0.62))), spray, 0.08), k=0.3)
    # curtain of aerial roots hanging from the limbs: wavering, some forking, with thicker rooted bases

    def aerial(p, j):
        q = np.array([p[0] + rng.uniform(-0.4, 0.4), p[1] + rng.uniform(-0.4, 0.4), G - 0.2])
        if math.hypot(q[0], q[1]) > R_top - 1.2:
            return
        h = p[2] - q[2]
        pts = [p] + [p + (q - p) * t + np.array([0.3 * math.sin(7 * t + j), 0.25 * math.cos(5 * t + j), 0]) for t in (0.3, 0.55, 0.8)] + [q]
        f.add(Tube(spline(pts, 2), [fp(0.36, 0.48)] * 8 + [fp(0.42, 0.52), 0.6]), k=0.15)
        f.add(Cone(q + np.array([0, 0, 1.2]), q, fp(0.42, 0.52), 0.85), k=0.3)  # flared, rooted base
        if j % 2 == 0:  # a fork splitting off low down to root beside it
            fk = pts[3]
            q2 = q + np.array([0.9 * math.cos(j), 0.9 * math.sin(j), 0])
            if math.hypot(q2[0], q2[1]) < R_top - 1.2:
                f.add(Tube(spline([fk, (fk + q2) / 2 + np.array([0.2, 0.1, 0.2]), q2], 2), [fp(0.32, 0.46)] * 4 + [0.5]), k=0.12)
                f.add(Cone(q2 + np.array([0, 0, 0.8]), q2, fp(0.38, 0.5), 0.7), k=0.25)
    L0 = limbs[0]
    for i, p in enumerate(L0[2:-1]):
        aerial(p, i)
    for i, p in enumerate(limbs[1][3:-1:2]):
        aerial(p, i + 5)
    # ---- the Kijimuna: a skinny child with a huge red mane
    root = np.array([-1.5, -2.5, G])
    for j in range(5):  # a knot of gnarled roots it stands on, twisting over one another
        a_ = j * 2 * math.pi / 5 + 0.3
        d = np.array([math.cos(a_), math.sin(a_), 0])
        sdv = np.array([-d[1], d[0], 0])
        P = [root + d * -1.6 + sdv * 0.5 + np.array([0, 0.5, 0.2]), root + d * -0.2 + np.array([0, 0.5, 1.0]), root + d * 1.2 - sdv * 0.6 + np.array([0, 0.5, 0.75]), root + d * 2.4 - sdv * 0.3 + np.array([0, 0.5, 0.1])]
        f.add(Displace(Tube(spline(P, 3), [0.55, 0.62, 0.66, 0.62, 0.58, 0.52, 0.48, 0.45, 0.42, 0.4]), bark, 0.1), k=0.25)
    for (dx, dy) in ((0.6, 0.2), (-0.8, 0.9), (0.2, 1.3)):
        f.add(Sphere(root + np.array([dx, dy, 0.95]), 0.55), k=0.2)  # knobs where the roots cross
    hip = root + np.array([0, 0, 5.3])
    for sx in (-1, 1):
        ft = root + np.array([sx * 0.9, -0.2, 1.05])
        kn = hip + np.array([sx * 1.0, -0.5, -2.2])
        f.add(Tube([hip + np.array([sx * 0.5, 0, 0]), kn, ft], [0.55, fp(0.4, 0.52), fp(0.38, 0.5)]), k=0.2)
        f.add(Sphere(kn, 0.48), k=0.15)  # knobbly knee
        f.add(Ellipsoid(ft + np.array([sx * 0.1, -0.5, -0.15]), (0.45, 0.85, 0.32)), k=0.15)  # bare foot
    f.add(Ellipsoid(hip + np.array([0, -0.2, 1.1]), (1.25, 1.1, 1.5)), k=0.5)  # round belly
    ch = hip + np.array([0, 0.1, 2.6])
    f.add(Ellipsoid(ch, (1.2, 0.85, 1.1)), k=0.5)
    for j in range(14):  # short grass skirt
        a = j * 2 * math.pi / 14
        p = hip + np.array([1.2 * math.cos(a), 1.05 * math.sin(a), 0.3])
        f.add(Cone(p, p + np.array([0.6 * math.cos(a), 0.5 * math.sin(a), -1.6]), fp(0.36, 0.5), rf(0.25)), k=0.1)
    # long arms: right holds up a fish, left a little bent rod
    for sx in (-1, 1):
        sh = ch + np.array([sx * 1.15, 0, 0.6])
        if sx < 0:
            el = sh + np.array([-1.2, -0.6, 0.6])
            hd = el + np.array([0.0, -0.6, 2.2])
        else:
            el = sh + np.array([0.9, -0.8, -1.4])
            hd = el + np.array([0.3, -1.4, 0.4])
        f.add(Tube([sh, el, hd], [fp(0.45, 0.55), fp(0.36, 0.52), fp(0.35, 0.5)]), k=0.2)
        f.add(Sphere(hd, 0.45), k=0.12)
        if sx < 0:
            fh = hd + np.array([0, 0, 0.3])  # fish held up by the tail
            f.add(Cone(fh, fh + np.array([-0.2, -0.2, -0.3]), 0.25, rf(0.25)), k=0.05)
            for t, w in ((0.6, 0.35), (1.4, 0.55), (2.2, 0.6), (2.9, 0.45)):
                f.add(Ellipsoid(fh + np.array([-0.2 * t / 3, -0.2, -0.3 - t]), (max(w * 0.55, fp(0.2, 0.48)), max(w, fp(0.3, 0.5)), 0.55)), k=0.25)
            f.add(Cone(fh + np.array([-0.2, -0.2, -0.1]), fh + np.array([-0.2, -0.2, 0.8]), 0.55, rf(0.3)), k=0.08)  # tail fin
            f.sub(Sphere(fh + np.array([-0.3, -0.75, -3.0]), 0.15 if rf(0.15) == 0.15 else 0.18), k=0.02)  # the eye
        else:
            rb = hd + np.array([-0.3, 0.3, -0.6])
            rod = spline([rb, hd + np.array([0.7, -0.8, 1.8]), hd + np.array([1.9, -1.9, 3.5]), hd + np.array([3.4, -2.6, 3.9]), hd + np.array([4.3, -3.0, 3.3])], 3)  # bowed rod, bending over at the tip
            f.add(Tube(rod, [max(0.4 - 0.12 * i / (len(rod) - 1), fp(0.28, 0.46)) for i in range(len(rod))]), k=0.08)
            rt = rod[-1]
            f.add(Sphere(rt, fp(0.33, 0.5)), k=0.04)  # the tip's eye
            wp = np.array([rt[0] + 0.5, rt[1] - 0.6, G + 0.25])
            f.add(Tube([rt, (rt + wp) / 2 + np.array([0.15, -0.1, 0]), wp], [fp(0.31, 0.52)] * 3), k=0.03)  # the line, hanging clear of the rod to the water
            f.add(Ellipsoid(wp + np.array([0, 0, -0.2]), (1.3, 1.1, 0.35)), k=0.2)  # a little pool where it enters the water
            for rr in (0.55, 1.0):
                f.add(Torus(wp + np.array([0, 0, 0.13]), (0, 0, 1.0), rr, fp(0.12, 0.2)), k=0.03)  # ripples
    # head with an enormous shaggy red mane
    hc = ch + np.array([0, -0.2, 2.4])
    f.add(Tube([ch + np.array([0, 0, 0.8]), hc], [0.6, 0.6]), k=0.3)
    f.add(Ellipsoid(hc, (1.25, 1.2, 1.25)), k=0.3)
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.45, -1.0, 0.2])
        f.add(Sphere(e, 0.33), k=0.04)  # big eyes
        f.sub(Sphere(e + np.array([0, -0.25, 0]), 0.16 if rf(0.16) == 0.16 else 0.18), k=0.02)
    f.add(Sphere(hc + np.array([0, -1.2, -0.15]), 0.22), k=0.08)  # nose
    f.sub(Ellipsoid(hc + np.array([0, -1.15, -0.6]), (0.55, 0.3, 0.12 if rf(0.12) == 0.12 else 0.2)), k=0.05)  # grin
    mane = 0
    n_h = fp(60, 38)
    for j in range(n_h):  # Fibonacci-spread shaggy locks, leaving the face clear
        zc = 1 - 2 * (j + 0.5) / n_h
        a = j * math.pi * (3 - math.sqrt(5))
        rr = math.sqrt(1 - zc * zc)
        d = np.array([rr * math.cos(a), rr * math.sin(a), zc])
        if zc < -0.35 or (d[1] < -0.35 and zc < 0.55):
            continue
        p = hc + d * 0.95
        out = _n(d + np.array([0, 0.15, -0.35]))
        L = 1.5 + 0.4 * ((j * 7) % 3) / 2
        f.add(Tube(spline([p, p + out * L * 0.5 + np.array([0, 0, 0.2]), p + out * L], 2), [max(r, fp(0.3, 0.55)) for r in (0.6, 0.55, 0.48, 0.4, 0.32)]), k=fp(0.25, 0.35))
    HEAD_TOP = float(top[2] + 5.2 - H)
    # ---- coral stones on the shore
    for (x, y, s) in ((7.5, -4.5, 1.1), (-7.5, -4.0, 0.9), (4.0, -8.6, 0.85)):
        f.add(Displace(Ellipsoid(np.array([x, y, G + 0.1]), (s * 1.2, s, s * 0.7)), lambda X, Y, Z: 0.12 * nz(X * 5, Y * 5, Z * 5), 0.15), k=0.2)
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
    """Top of the banyan canopy above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kijimuna.py",
#  "items": [
#   {"id": "detail:kijimuna", "name": "Kijimuna", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/kijimuna.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["coast", "forest"],
#     "features": ["aerial roots", "banyan tree", "child-sized", "wild red hair"],
#     "gear": ["fish", "fishing rod"],
#     "origin": ["japanese"],
#     "pose": ["standing on banyan roots holding up a fish and a rod"],
#     "race": ["kijimuna"],
#     "region": ["okinawan"],
#     "role": ["tree sprite"]}}
#  ]}
# ///
