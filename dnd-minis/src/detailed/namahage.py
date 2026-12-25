"""Namahage, Medium, 25 mm base: the New Year's Eve ogre-visitors of the Oga Peninsula (Akita), demon-gods who come
down from the mountains in snowy darkness, wearing great red-faced ogre masks and straw capes, stamping into houses
with knives and buckets, roaring "Are there any crybabies here? Any lazy children?" to scare idleness out of the
household. It strides through the snow, a huge deba knife raised in one hand and a wooden bucket in the other,
its shaggy straw cape and leggings bristling.

Built directly as one signed-distance field in the 25 mm frame: a bulky figure in a layered straw kede cape and
skirt of hanging straw bunches, straw leggings and boots, a straw rope belt, arms in straw sleeves, a huge ogre
mask with two horns, bulging eyes, a fanged, gaping mouth, heavy brows and a wild mane of straw hair; a big deba
knife and a wooden bucket with hoops; snow drifts.

Base (rocky): a snowy village path.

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

META = {"name": "Namahage", "diam": 25.0, "size": "M", "height": 19.0, "color": (190, 160, 90)}
TAGS = {"category": "monster", "race": "namahage", "creature_type": "fey", "role": "ogre visitor",
        "weapons": ["deba knife"], "gear": ["wooden bucket"], "armor": "none",
        "features": ["ogre mask", "straw cape", "horns", "fangs"],
        "pose": "striding through snow, knife raised, bucket in hand"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _straw(f, top, n, r, length, z_jit, rf, phase=0.0, out=0.35, sweep=(0, 0), k=0.12, width=0.48):
    """A ring of n hanging straw bunches round `top` (radius r), varied in length, splay and twist; on resin each
    bunch is three fused strands, so fine grooves run down it."""
    rng = np.random.default_rng(int(abs(float(top[0]) * 131 + float(top[1]) * 71 + float(top[2]) * 37 + phase * 997)) % 100000)
    for j in range(n):
        a = phase + j * 2 * math.pi / n + rng.uniform(-0.12, 0.12)
        d = np.array([math.cos(a), math.sin(a), 0])
        sd = np.array([-math.sin(a), math.cos(a), 0])
        p = top + d * r
        L = length * (1 - z_jit + z_jit * ((j * 7) % 5) / 4) * rng.uniform(0.75, 1.3)
        o = out * rng.uniform(0.4, 1.7)
        tw = rng.uniform(-0.3, 0.3)
        tip = p + d * o * L + sd * tw * L + np.array([sweep[0], sweep[1], -L])
        mid = (p + tip) / 2 + d * 0.12 * L
        if config.FDM:
            f.add(Tube(spline([p, mid, tip], 2), np.linspace(max(width, 0.52), 0.47, 5).tolist()), k=k)
        else:
            for sgn in (-1, 0, 1):
                off = sd * sgn * width * 0.62
                f.add(Tube(spline([p + off * 0.8, mid + off, tip + off * (1.2 + 0.3 * sgn * tw)], 2), np.linspace(0.31, 0.28, 5).tolist()), k=k * 0.5)


def build(seed=4141):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), config.vox(0.075))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- snow drifts
    for (x, y, sx_, sy_, sz_) in ((-6.0, 4.5, 3.5, 2.6, 1.3), (6.5, 3.5, 3.0, 2.8, 1.1), (5.5, -6.0, 2.6, 2.0, 0.9), (-6.5, -5.0, 2.2, 2.0, 0.8)):
        f.add(Displace(Ellipsoid(np.array([x, y, G]), (sx_, sy_, sz_)), lambda X, Y, Z: 0.12 * nz(X * 1.2, Y * 1.2, Z), 0.15), k=0.5)
    # ---- striding legs in straw leggings and boots
    c = np.array([0.0, 0.5])
    hip = np.array([c[0], c[1], G + 6.0])
    for (sx, dy) in ((-1, -1.6), (1, 1.3)):
        ft = np.array([c[0] + sx * 1.1, c[1] + dy, G + (1.1 if sx < 0 else 0.0)])  # the front foot raised mid-stamp
        kn = (hip + ft) / 2 + np.array([sx * 0.2, -0.5 if dy < 0 else 0.2, 0.3])
        f.add(Tube([hip + np.array([sx * 0.8, 0, 0]), kn, ft + np.array([0, 0, 1.0])], [1.0, 0.8, 0.75]), k=0.3)
        f.add(Ellipsoid(ft + np.array([0, -0.4, 0.5]), (0.85, 1.3, 0.6)), k=0.2)  # straw boot
        for z in (0.35, 0.65):
            q = ft + (kn - ft) * z + np.array([0, 0, 0.5])
            _straw(f, q, 8, 0.75, 1.2, 0.3, rf, phase=z * 3, out=0.2, k=0.08, width=0.42)  # straw leggings
    # snow bursting up under the stamping foot, kicked-up clumps, and a trail of footprints behind
    sf = np.array([c[0] - 1.1, c[1] - 2.0, G])
    for (o, r_) in (((0, 0, 0.3), 1.1), ((0.6, -0.6, 0.6), 0.75), ((-0.7, -0.4, 0.5), 0.7), ((0.1, -1.0, 0.9), 0.6), ((-0.3, 0.2, 1.0), 0.8)):
        f.add(Displace(Sphere(sf + np.array(o), r_), lambda X, Y, Z: 0.1 * nz(X * 3, Y * 3, Z * 3), 0.12), k=0.4)
    for (o, r_) in (((1.2, -1.6, 1.6), 0.42), ((-1.3, -1.4, 1.9), 0.38), ((0.4, -2.2, 2.3), 0.35)):  # flying clumps on spray stalks
        f.add(Tube([sf + np.array([o[0] * 0.4, o[1] * 0.4, 0.8]), sf + np.array(o)], [fp(0.35, 0.47), fp(0.3, 0.47)]), k=0.2)
        f.add(Displace(Sphere(sf + np.array(o), r_ + 0.1), lambda X, Y, Z: 0.08 * nz(X * 4, Y * 4, Z * 4), 0.1), k=0.15)
    tr_ = np.array([c[0] + 0.6, c[1] + 6.0, G])
    f.add(Displace(Ellipsoid(tr_, (2.2, 3.8, 0.7)), lambda X, Y, Z: 0.08 * nz(X * 1.5, Y * 1.5, Z), 0.1), k=0.5)  # snow trail
    for (dx, dy, sg) in ((-0.6, -2.4, 1), (0.8, -0.6, -1), (-0.5, 1.2, 1), (0.7, 2.9, -1)):
        f.sub(Ellipsoid(tr_ + np.array([dx, dy, 0.65]), (0.6, 0.95, 0.35), rot_matrix(0, 0, 8 * sg)), k=0.06)  # footprints
    # ---- layered straw kede skirt and cape
    f.add(Ellipsoid(np.array([c[0], c[1], G + 7.8]), (2.4, 1.9, 2.4)), k=0.8)  # bulky body
    _straw(f, np.array([c[0], c[1], G + 7.0]), 18, 2.0, 3.6, 0.25, rf, out=0.25, k=0.15, width=0.55)  # skirt
    f.add(Torus(np.array([c[0], c[1], G + 7.1]), (0, 0, 1), 2.1, fp(0.38, 0.48)), k=0.15)  # straw rope belt
    _straw(f, np.array([c[0], c[1] + 0.2, G + 10.6]), 16, 2.0, 3.2, 0.3, rf, phase=0.2, out=0.25, k=0.15, width=0.55)  # cape tier
    # ---- arms in straw sleeves: right raises the deba knife, left swings a bucket
    sh_y = c[1]
    hands = []
    for sx in (-1, 1):
        sh = np.array([c[0] + sx * 2.2, sh_y, G + 10.0])
        if sx < 0:
            el = sh + np.array([-1.2, -0.6, 1.3])
            hd = el + np.array([0.2, -0.6, 2.2])
        else:
            el = sh + np.array([1.0, -0.4, -1.8])
            hd = el + np.array([0.3, -0.6, -1.7])
        f.add(Tube([sh, el, hd], [1.0, 0.8, 0.6]), k=0.4)
        for t in (0.3, 0.75):
            q = sh + (el - sh) * t * 2 if t < 0.5 else el + (hd - el) * (t - 0.5) * 2
            _straw(f, q, 7, 0.8, 1.3, 0.3, rf, phase=t * 4, out=0.25, k=0.08, width=0.42)  # straw sleeve tufts
        f.add(Sphere(hd, 0.6), k=0.15)
        hands.append(hd)
    # deba knife raised high
    kh = hands[0]
    f.add(Tube([kh + np.array([0, 0, -0.9]), kh + np.array([0, 0, 0.9])], [0.4, 0.4]), k=0.05)  # handle
    kb = kh + np.array([0, 0, 0.9])
    f.add(Box(kb + np.array([0, 0, 0.05]), (0.5, 0.5, 0.12), 0.05), k=0.03)  # collar
    ts, te = fp(0.34, 0.47), fp(0.28, 0.47)

    def deba(X, Y, Z):  # broad cleaver facing forward: straight spine, curved belly, a bevel along the edge
        u = X - kb[0]
        z = np.clip(Z - kb[2], 0, 3.8)
        ue = -(1.25 + 0.4 * np.sin(np.pi * z / 4.4)) + 0.25 * np.clip(z - 3.0, 0, None) ** 2
        half = te + (ts - te) * np.clip((u - ue) / 0.45, 0, 1)
        return np.maximum(np.maximum(np.abs(Y - kb[1]) - half, np.maximum(u - 0.35, ue - u)) * 0.85, np.maximum(kb[2] - Z, Z - kb[2] - 3.8))

    f.add(Func(deba, kb - np.array([2.2, 1.0, 0.3]), kb + np.array([1.0, 1.0, 4.2])), k=0.04)
    # wooden bucket in the left hand
    bh = hands[1]
    bc = bh + np.array([0.25, -0.2, -2.7])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - bc[0]) ** 2 + (Y - bc[1]) ** 2) - (1.5 + 0.12 * (Z - bc[2])), np.abs(Z - bc[2]) - 1.3),
               bc - 2.0, bc + 2.0), k=0.05)
    for z in (-0.8, 0.8):
        f.add(Torus(bc + np.array([0, 0, z]), (0, 0, 1), 1.5 + 0.12 * z + 0.05, fp(0.16, 0.3)), k=0.02)  # hoops
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((X - bc[0] - 0.25) ** 2 + (Y - bc[1]) ** 2) - 1.45, np.abs(Z - bc[2] - 1.42) - fp(0.14, 0.47)),
               bc + np.array([-1.6, -1.8, 1.0]), bc + np.array([2.0, 1.8, 2.0])), k=0.04)  # lid, pushed aside
    f.add(Sphere(bc + np.array([0.25, 0, 1.75]), 0.32), k=0.04)  # lid knob
    f.add(Tube([bc + np.array([-1.1, -0.3, 1.0]), bc + np.array([-2.0, -0.6, 2.4])], [fp(0.22, 0.47)] * 2), k=0.04)  # ladle handle
    f.add(Tube(spline([bc + np.array([-1.45, 0, 1.2]), bh + np.array([0, 0, 0.1]), bc + np.array([1.55, 0, 1.2])], 2), [fp(0.3, 0.47)] * 5), k=0.04)  # rope handle
    # ---- the great ogre mask with a wild straw mane
    nk = np.array([c[0], c[1] - 0.2, G + 11.6])
    mc = nk + np.array([0, -0.6, 2.0])
    f.add(Displace(Ellipsoid(mc, (1.9, 1.5, 2.1)), lambda X, Y, Z: 0.07 * nz(X * 5, Y * 5, Z * 5), 0.08), k=0.5)  # lacquered face, pitted
    f.add(Ellipsoid(mc + np.array([0, -1.0, 0.9]), (1.7, 0.6, 0.55)), k=0.3)  # heavy brow
    for sx in (-1, 1):
        f.add(Cone(mc + np.array([sx * 0.9, -0.3, 1.6]), mc + np.array([sx * 1.6, -0.1, 3.6]), 0.55, rf(0.25)), k=0.12)  # horns
        e = mc + np.array([sx * 0.7, -1.15, 0.35])
        f.sub(Ellipsoid(e + np.array([0, -0.35, 0.05]), (0.62, 0.5, 0.52)), k=0.1)  # deep sockets under the brow
        f.add(Sphere(e, 0.42), k=0.05)  # glaring eyes set deep
        f.sub(Sphere(e + np.array([0, -0.38, 0]), 0.2), k=0.02)
        f.add(Sphere(mc + np.array([sx * 0.42, -1.9, -0.25]), 0.36), k=0.12)  # flared nostril wings
        f.sub(Ellipsoid(mc + np.array([sx * 0.3, -2.12, -0.42]), (0.17, 0.2, 0.13)), k=0.03)  # nostrils
        for t in range(3):  # raised wrinkle ridges over brow and cheeks
            f.add(Tube([mc + np.array([sx * 0.25, -1.45 + 0.05 * t, 1.25 + 0.22 * t]), mc + np.array([sx * 1.2, -1.15, 1.1 + 0.25 * t])], [fp(0.13, 0.4)] * 2), k=0.06)
        f.add(Tube([mc + np.array([sx * 0.75, -1.5, -0.35]), mc + np.array([sx * 1.25, -1.2, -0.95]), mc + np.array([sx * 1.2, -1.05, -1.6])], [fp(0.15, 0.42)] * 3), k=0.08)
        f.add(Ellipsoid(mc + np.array([sx * 1.25, -0.9, -0.5]), (0.6, 0.5, 0.55)), k=0.2)  # cheeks
    f.add(Cone(mc + np.array([0, -1.4, 0.4]), mc + np.array([0, -1.9, -0.3]), 0.45, 0.6), k=0.2)  # broad nose
    mo = mc + np.array([0, -1.25, -1.2])
    f.sub(Ellipsoid(mo, (1.15, 0.6, 0.55)), k=0.08)  # gaping mouth
    for sx in (-1, 1):
        f.add(Cone(mo + np.array([sx * 0.75, -0.3, 0.5]), mo + np.array([sx * 0.75, -0.35, -0.3]), fp(0.28, 0.4), rf(0.15)), k=0.03)  # upper fangs
        f.add(Cone(mo + np.array([sx * 0.45, -0.3, -0.55]), mo + np.array([sx * 0.45, -0.35, 0.15]), fp(0.28, 0.4), rf(0.15)), k=0.03)  # lower tusks
    for j in range(16):  # wild mane of straw hair
        a = math.radians(-160 + 320 * j / 15)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = mc + d * 1.6 + np.array([0, 0.4, 1.0 - 0.3 * abs(math.cos(a / 2))])
        L = 2.6 + 0.8 * ((j * 3) % 4) / 3
        f.add(Cone(p, p + d * 1.0 + np.array([0, 0.6, -L]), 0.5, rf(0.28)), k=0.15)
    HEAD_TOP = float(mc[2] + 3.6 - H)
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
    """Top of the mask's horns above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/namahage.py",
#  "items": [
#   {"id": "detail:namahage", "name": "Namahage", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/namahage.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["arctic", "urban"],
#     "features": ["fangs", "horns", "ogre mask", "straw cape"],
#     "gear": ["wooden bucket"],
#     "origin": ["japanese"],
#     "pose": ["striding through snow, knife raised, bucket in hand"],
#     "race": ["namahage"],
#     "role": ["ogre visitor"],
#     "weapons": ["deba knife"]}}
#  ]}
# ///
