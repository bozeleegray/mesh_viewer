"""Hoko, Medium, 25 mm base: the tree spirit of Japanese folklore (from the Hakutakuzu and the Soushenji), the
spirit of a thousand-year-old camphor tree that looks like a tailless black dog with a human face. Cut the tree
and it bleeds; cook the Hoko and it tastes like dog. It stands at the foot of its ancient, gnarled camphor tree,
half stepping out of a hollow in the trunk between the great buttress roots, its strangely human face turned
to the viewer.

Built directly as one signed-distance field in the 25 mm frame: a massive, twisted camphor trunk with bark
ridges, a dark hollow, flaring buttress roots, a sawn-off stump of a limb weeping sap, and a sacred straw rope
(shimenawa) tied round it; the Hoko is a lean, tailless dog body with a deep chest, ridge
of rough fur along the back, thin legs with paws, and a man's face: brow, deep-set eyes, a nose, a thin mouth,
a beard of fur and small ears.

Base (rocky): a forest floor of roots and stones.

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

META = {"name": "Hoko", "diam": 25.0, "size": "M", "height": 20.0, "color": (70, 55, 40)}
TAGS = {"category": "monster", "race": "hoko", "creature_type": "fey", "role": "tree spirit",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["tailless dog body", "human face", "ancient camphor tree", "shimenawa rope"],
        "pose": "stepping out from between the buttress roots of its tree"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=2121):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 23.6), config.vox(0.085))
    fp = config.fdm_pick
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- the ancient camphor trunk, twisted, with bark ridges
    tc = np.array([1.5, 4.2])
    TOP = G + 20.0

    def trunk(X, Y, Z):
        t = np.clip((Z - G) / 20.0, 0, 1)
        a = 0.9 * t
        cx = tc[0] + 0.8 * np.sin(t * 2.5)
        cy = tc[1] + 0.5 * t
        dx, dy = X - cx, Y - cy
        r = np.sqrt(dx * dx + dy * dy)
        th = np.arctan2(dy, dx)
        rad = 4.2 - 1.3 * t + 1.4 * np.exp(-((Z - G) / 2.0) ** 2) + 0.22 * np.cos(9 * (th + a))
        d = r - rad
        jag = 1.9 * (0.5 + 0.5 * np.sin(5 * th + 1.3)) ** 2 + 0.6 * (0.5 + 0.5 * np.sin(11 * th + 0.4)) ** 3
        crown = TOP - 1.6 + jag * np.clip((r - 0.9) / 1.4, 0, 1)  # a jagged, broken crown: shards round the rim, a lower, rotted centre
        return np.maximum(d, (Z - crown) * 0.7)

    f.add(Displace(Func(trunk, (tc[0] - 8, tc[1] - 8, G - 1), (tc[0] + 8, tc[1] + 8, TOP + 1.5)),
                   lambda X, Y, Z: 0.12 * nz(X * 1.5, Y * 1.5, Z * 0.6), 0.15), k=0.2)
    # dark hollow in the trunk, facing the viewer, where the Hoko lives
    f.sub(Ellipsoid(np.array([0.8, 0.6, G + 4.4]), (1.8, 2.0, 3.3)), k=0.5)
    # buttress roots
    for a in (-150, -110, -60, -20, 30, 80, 140):
        r = math.radians(a)
        d = np.array([math.cos(r), math.sin(r), 0])
        b = np.array([tc[0], tc[1], G + 2.6]) + d * 3.0
        P = spline([b, b + d * 2.2 + np.array([0, 0, -1.6]), b + d * 3.6 + np.array([0, 0, -2.4])], 3)
        f.add(Tube(P, [1.3, 1.1, 0.9, 0.75, 0.6, 0.55, 0.5]), k=0.4)
    # sawn limb stump weeping sap, and a living branch
    lb = np.array([tc[0] - 2.4, tc[1] - 0.5, G + 13.5])
    f.add(Func(lambda X, Y, Z: np.maximum(np.sqrt((Y - lb[1]) ** 2 + (Z - lb[2]) ** 2) - 1.1, np.maximum(X - (lb[0] + 1.0), (lb[0] - 1.6) - X)),
               lb - 2, lb + 2), k=0.3)
    for rr in ((0.35, 0.7) if not config.FDM else (0.55,)):  # growth rings on the sawn face
        f.add(Torus(np.array([lb[0] - 1.6, lb[1], lb[2]]), (1.0, 0, 0), rr, fp(0.1, 0.22)), k=0.03)
    f.add(Torus(np.array([lb[0] - 1.55, lb[1], lb[2]]), (1.0, 0, 0), 1.05, fp(0.14, 0.24)), k=0.04)  # bark lip
    trick = []
    for z in np.linspace(lb[2] - 0.8, G + 2.2, 12):  # red sap bleeding from the cut and trickling down the bark
        t = (z - G) / 20.0
        cx = tc[0] + 0.8 * math.sin(t * 2.5)
        cy = tc[1] + 0.5 * t
        rad = 4.2 - 1.3 * t + 1.4 * math.exp(-((z - G) / 2.0) ** 2)
        a_ = math.pi + 0.25 + 0.12 * math.sin(z * 1.3)
        trick.append(np.array([cx + (rad + 0.05) * math.cos(a_), cy + (rad + 0.05) * math.sin(a_), z]))
    f.add(Tube([lb + np.array([-1.55, -0.3, -0.7])] + trick, [fp(0.3, 0.45)] * (len(trick) + 1)), k=0.15)
    f.add(Ellipsoid(trick[-1] + np.array([-0.9, -0.3, -0.5]), (1.5, 1.1, fp(0.42, 0.6))), k=0.4)  # a pool of it on the root
    br = np.array([tc[0] + 2.2, tc[1] - 0.4, G + 17.0])
    f.add(Tube(spline([br, br + np.array([2.2, -0.8, 1.6]), br + np.array([3.4, -1.6, 2.6])], 3), [1.0, 0.85, 0.7, 0.6, 0.5, 0.45, 0.42]), k=0.3)
    t_ = 1.0
    ctop = np.array([tc[0] + 0.8 * math.sin(2.5), tc[1] + 0.5, TOP])
    for j in range(9):  # splinters standing up round the broken crown
        a_ = j * 2 * math.pi / 9 + 0.3
        q = ctop + np.array([2.6 * math.cos(a_), 2.6 * math.sin(a_), -0.6 + 0.6 * math.sin(5 * a_ + 1.3)])
        f.add(Cone(q, q + np.array([0.2 * math.cos(a_), 0.2 * math.sin(a_), rng.uniform(0.7, 1.5)]), fp(0.35, 0.56), fp(0.3, 0.5)), k=0.1)
    leaf = lambda X, Y, Z: fp(0.1, 0.04) * nz(X * 3.0, Y * 3.0, Z * 3.0)
    br2 = ctop + np.array([-2.0, 0.8, -1.0])
    f.add(Tube(spline([br2, br2 + np.array([-1.6, 0.5, 1.6]), br2 + np.array([-2.6, 0.2, 2.6])], 3), [0.7, 0.6, 0.52, 0.46, 0.42, 0.4, 0.4]), k=0.3)  # a second living branch
    for c in (br + np.array([3.4, -1.6, 2.9]), br + np.array([2.2, -0.8, 2.0]), br2 + np.array([-2.6, 0.2, 2.9]), br2 + np.array([-1.5, 0.5, 2.0])):
        for k_ in range(5):  # camphor leaf clusters: bunches of small glossy leaves
            q = c + np.array([rng.uniform(-0.9, 0.9), rng.uniform(-0.9, 0.9), rng.uniform(-0.3, 0.5)])
            f.add(Displace(Ellipsoid(q, (0.75, 0.6, fp(0.42, 0.55)), rot_matrix(0, rng.uniform(-30, 30), rng.uniform(0, 180))), leaf, 0.18), k=0.2)
    # shimenawa: twisted straw rope round the trunk, with zigzag paper streamers
    zr = G + 9.4
    for i in range(48):
        a = i * 2 * math.pi / 48
        t = (zr - G) / 20.0
        cx = tc[0] + 0.8 * math.sin(t * 2.5)
        cy = tc[1] + 0.5 * t
        rr = 4.2 - 1.3 * t + 0.35
        p = np.array([cx + rr * math.cos(a), cy + rr * math.sin(a), zr + 0.18 * math.sin(3 * a)])
        f.add(Sphere(p, 0.55), k=0.15)
    for a_ in (-2.3, -1.85, -1.4, -0.95):  # zigzag shide paper streamers, thick enough to print
        t = (zr - G) / 20.0
        cx = tc[0] + 0.8 * math.sin(t * 2.5)
        cy = tc[1] + 0.5 * t
        rr = 4.2 - 1.3 * t + 0.75
        out = np.array([math.cos(a_), math.sin(a_), 0])
        tan = np.array([-out[1], out[0], 0])
        z_ = np.array([cx + rr * math.cos(a_), cy + rr * math.sin(a_), zr - 0.3])
        for k_ in range(4):
            a0, b0 = z_, z_ + np.array([0, 0, -0.65]) + tan * (0.5 if k_ % 2 == 0 else -0.5)
            f.add(Box((a0 + b0) / 2, np.array([0.55, fp(0.3, 0.46), 0.38]), 0.05, np.column_stack([tan, out, np.array([0, 0, 1.0])])), k=0.05)
            z_ = b0
    # ---- the Hoko: a lean, tailless black dog with a man's face, scaled up, shaggy and matted
    SD = 1.2
    piv = np.array([-1.6, -3.0, G])
    D = lambda v: piv + SD * (np.asarray(v, float) - piv)
    shag = lambda X, Y, Z: 0.15 * nz(X * 2.6, Y * 2.6, Z * 2.6)
    bc = np.array([-1.6, -3.0, G + 5.2])
    ax = _n(np.array([-0.35, -1.0, -0.05]))
    f.add(Displace(Ellipsoid(D(bc), np.array([1.9, 3.4, 1.9]) * SD, rot_matrix(0, 0, -20)), shag, 0.17), k=0.6)
    f.add(Displace(Ellipsoid(D(bc + ax * 2.2 + np.array([0, 0, 0.3])), np.array([1.9, 1.8, 2.1]) * SD), shag, 0.17), k=0.7)  # deep chest
    f.add(Displace(Ellipsoid(D(bc - ax * 2.4 + np.array([0, 0, 0.2])), np.array([1.6, 1.6, 1.6]) * SD), shag, 0.17), k=0.6)  # haunches, no tail
    sd = _n(np.cross(ax, np.array([0, 0, 1.0])))
    for j in range(8):  # rough fur ridge along the back
        p = D(bc + ax * (2.6 - 0.75 * j) + np.array([0, 0, 1.75 - 0.08 * abs(j - 3)]))
        f.add(Cone(p, p + np.array([0.2 * ((-1) ** j), 0.5, 0.7]) * SD, 0.5, rf(0.25)), k=0.15)
    for j in range(14):  # matted locks hanging from the flanks and belly
        u = -2.6 + 5.2 * (j // 2) / 6
        sx = 1 if j % 2 else -1
        root = D(bc + ax * u + sd * sx * 1.6 + np.array([0, 0, -0.6]))
        tip = root + np.array([0, 0, -rng.uniform(0.9, 1.4)]) + sd * sx * 0.25 - ax * 0.2
        f.add(Cone(root, tip, fp(0.5, 0.56), fp(0.3, 0.5)), k=0.2)
    for (fwd, sx, step) in ((2.4, 1, -0.9), (2.4, -1, 0.5), (-2.3, 1, 0.6), (-2.3, -1, -0.6)):  # legs, mid-stride
        top = bc + ax * fwd + sd * sx * 1.1 + np.array([0, 0, -0.6])
        knee = top + ax * (step + (0.5 if fwd < 0 else 0.1)) + np.array([0, 0, -2.0])
        paw = np.array([top[0] + ax[0] * step * 1.4, top[1] + ax[1] * step * 1.4, G + 0.45])
        f.add(Tube([D(top), D(knee), D(paw)], [0.95 * SD, 0.6 * SD, 0.5 * SD]), k=0.35)
        f.add(Ellipsoid(D(paw + ax * 0.4 + np.array([0, 0, -0.05])), np.array([0.65, 0.85, 0.45]) * SD, rot_matrix(0, 0, -20)), k=0.2)
    # neck and the old man's face, turned toward the viewer: lined, sorrowful, uncanny
    nb = D(bc + ax * 3.4 + np.array([0, 0, 1.0]))
    hc = nb + np.array([-0.5, -1.4, 1.5]) * SD
    Fq = lambda v: hc + SD * np.asarray(v, float)
    f.add(Tube([nb, Fq((0, 0.6, -0.6))], [1.5 * SD, 1.2 * SD]), k=0.5)
    f.add(Ellipsoid(hc, np.array([1.35, 1.45, 1.6]) * SD), k=0.4)  # skull
    fc = Fq((0, -1.15, -0.1))
    Fc = lambda v: fc + SD * np.asarray(v, float)
    f.add(Ellipsoid(fc, np.array([1.1, 0.55, 1.2]) * SD), k=0.4)  # flat human face plane
    for sx in (-1, 1):
        f.add(Ellipsoid(Fc((sx * 0.45, -0.18, 0.62 - 0.08)), np.array([0.5, fp(0.2, 0.3), fp(0.15, 0.28)]) * SD, rot_matrix(0, sx * 18, 0)), k=0.1)  # brows raised at their inner ends: sorrow
        e = Fc((sx * 0.45, -0.25, 0.25))
        f.sub(Sphere(e, 0.3 * SD), k=0.08)  # deep-set sockets
        f.add(Sphere(e + np.array([0, 0.05, 0]) * SD, 0.22 * SD), k=0.03)  # eyes
        f.add(Ellipsoid(e + np.array([0, -0.1, 0.18]) * SD, np.array([0.34, fp(0.16, 0.24), fp(0.12, 0.22)]) * SD, rot_matrix(0, -sx * 18, 0)), k=0.04)  # drooping lid
        f.add(Ellipsoid(e + np.array([0, -0.12, -0.28]) * SD, np.array([0.3, fp(0.14, 0.22), fp(0.12, 0.22)]) * SD), k=0.05)  # bag under the eye
        for k_ in range(fp(2, 0)):  # crow's feet
            f.sub(Tube([e + np.array([sx * 0.32, -0.1, 0.05 - 0.15 * k_]) * SD, e + np.array([sx * 0.62, -0.02, 0.12 - 0.3 * k_]) * SD], [fp(0.07, 0.12) * SD] * 2), k=0.02)
        f.add(Ellipsoid(Fc((sx * 1.05, 0.4, 0.3)), np.array([0.25, 0.35, 0.5]) * SD), k=0.1)  # human ears, long-lobed
        f.add(Ellipsoid(Fc((sx * 0.55, -0.2, -0.25)), np.array([0.35, 0.3, 0.3]) * SD), k=0.12)  # cheekbones
        f.add(Ellipsoid(Fc((sx * 0.62, -0.05, -0.85)), np.array([0.32, 0.3, 0.38]) * SD), k=0.15)  # sagging jowls
        f.sub(Tube([Fc((sx * 0.28, -0.6, -0.15)), Fc((sx * 0.5, -0.5, -0.55)), Fc((sx * 0.58, -0.42, -0.85))], [fp(0.08, 0.13) * SD] * 3), k=0.03)  # deep line from nose to mouth
    for k_ in range(fp(3, 0)):  # lines across the forehead
        z0 = 0.85 + 0.17 * k_
        f.sub(Tube([Fc((x, -0.45 + 0.08 * abs(x), z0 - 0.05 * x * x)) for x in np.linspace(-0.6, 0.6, 5)], [fp(0.07, 0.12) * SD] * 5), k=0.02)
    f.add(Cone(Fc((0, -0.4, 0.15)), Fc((0, -0.78, -0.32)), 0.24 * SD, rf(0.26)), k=0.12)  # long nose
    mouth = [Fc((x, -0.58 + 0.05 * abs(x), -0.68 - 0.2 * (x / 0.45) ** 2)) for x in np.linspace(-0.45, 0.45, 5)]
    f.sub(Tube(mouth, [fp(0.09, 0.14) * SD] * 5), k=0.03)  # a thin mouth, turned down at the corners
    for j in range(5):  # beard of fur under the jaw
        p = Fc((-0.6 + 0.3 * j, -0.1, -0.95))
        f.add(Cone(p, p + np.array([0.1 * (j - 2), 0.3, -0.9]) * SD, 0.4, rf(0.25)), k=0.12)
    for j in range(5):  # mane over the crown and nape
        p = Fq((-0.8 + 0.4 * j, 0.4, 1.2))
        f.add(Cone(p, p + np.array([0.1 * (j - 2), 1.0, 0.1]) * SD, 0.48, rf(0.28)), k=0.15)
    HEAD_TOP = float(TOP + 3.0 - H)
    # ---- stones on the forest floor
    for (x, y, s) in ((6.5, -5.5, 1.1), (-7.0, 2.0, 0.9), (3.5, -8.5, 0.8)):
        f.add(Ellipsoid(np.array([x, y, G + 0.1]), (s * 1.2, s, s * 0.7)), k=0.2)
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
    """Top of the camphor tree above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hoko.py",
#  "items": [
#   {"id": "detail:hoko", "name": "Hoko", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/hoko.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest"],
#     "features": ["ancient camphor tree", "human face", "shimenawa rope", "tailless dog body"],
#     "origin": ["japanese"],
#     "pose": ["stepping out from between the buttress roots of its tree"],
#     "race": ["hoko"],
#     "role": ["tree spirit"]}}
#  ]}
# ///
