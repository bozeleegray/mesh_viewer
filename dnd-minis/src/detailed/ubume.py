"""Ubume, Medium, 25 mm base: the birthing ghost of Japanese folklore, the spirit of a woman who died in childbirth,
who waits at river crossings at night, holding out her swaddled baby and begging passers-by to hold it for a moment;
the child grows heavier and heavier in the arms of whoever takes it. She stands at the edge of a stream
by a little plank bridge, stooped, in a white burial kimono with its skirt trailing in rippling shallows, long hair hanging
loose, holding the swaddled infant out toward the viewer.

Built directly as one signed-distance field in the 25 mm frame: a stooped ghost woman in a white kimono with the
left-over-right burial fold, a hitai-kakushi triangular headband, a trailing ragged skirt dissolving into the
water, long straight hair falling forward over her shoulders and down her back, a gaunt sorrowful face, thin arms
holding out the swaddled baby with its tiny face; ripple rings and stones, a plank footbridge on posts, reeds,
and a stone jizo marker.

Base (rocky): a riverbank.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Ubume", "diam": 25.0, "size": "M", "height": 17.0, "color": (215, 215, 205)}
TAGS = {"category": "monster", "race": "ubume", "creature_type": "undead", "role": "ghost",
        "weapons": [], "gear": ["swaddled infant"], "armor": "none",
        "features": ["burial kimono", "triangular headband", "long loose hair", "river crossing"],
        "pose": "standing in a stream holding out her baby"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=3737):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), config.vox(0.075))
    nz = Noise3(0.8, seed)
    G = H + 0.2
    # ---- banks and a shallow recessed stream channel with a rippled water surface
    W = G + 0.05
    sd_ = np.array([0.958, 0.287, 0.0])  # downstream

    def ground(X, Y, Z):
        band = np.abs(Y - 0.3 * X - 0.5)
        t = np.clip((band - 2.9) / 0.9, 0, 1)
        t = t * t * (3 - 2 * t)
        wat = W + 0.05 * np.sin(X * 2.2 + Y * 0.8) * np.sin(Y * 1.3 - X * 0.4)
        bank = G + 0.65 + 0.12 * nz(X * 1.5, Y * 1.5, 0 * X)
        h = wat * (1 - t) + bank * t
        return np.maximum((Z - h) * 0.8, np.maximum((G - 0.7) - Z, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.8)))

    f.add(Func(ground, (-R_top, -R_top, G - 0.8), (R_top, R_top, G + 1.2)), k=0.05)
    for (x, y, s_) in ((6.5, -2.0, 0.9), (-7.0, -1.5, 0.8), (3.5, 4.0, 0.7)):  # stones breaking the water
        f.add(Displace(Ellipsoid(np.array([x, y, W]), (s_ * 1.3, s_, s_ * 0.8)), lambda X, Y, Z: 0.1 * nz(X * 4, Y * 4, Z * 4), 0.12), k=0.15)
    # ---- the plank bridge: stringers, uneven planks, posts and rails, a lantern post at its end
    rng = np.random.default_rng(seed)
    for (x, y) in ((6.2, -6.5), (8.4, -6.5), (8.4, 4.5), (6.2, 4.5), (6.2, -1.0), (8.4, -1.0)):
        f.add(Tube([np.array([x, y, G - 0.4]), np.array([x, y, G + 5.0])], [fp(0.42, 0.54)] * 2), k=0.05)
    for x in (6.45, 8.15):
        f.add(Box(np.array([x, -1.0, G + 2.75]), (fp(0.25, 0.5), 6.0, fp(0.3, 0.5)), 0.06), k=0.03)  # stringers
    for j in range(10):
        y = -6.3 + 1.2 * j
        f.add(Box(np.array([7.3, y, G + 3.25 + rng.uniform(-0.07, 0.07)]), (1.7 + rng.uniform(-0.1, 0.1), 0.5, fp(0.28, 0.5)), 0.08,
                  rot_matrix(rng.uniform(-3, 3), 0, rng.uniform(-4, 4))), k=0.02)  # planks
    for x in (6.2, 8.4):
        for z in (4.9, 4.1):
            f.add(Tube([np.array([x, -6.5, G + z]), np.array([x, 4.5, G + z])], [fp(0.29, 0.52)] * 2), k=0.04)  # rails
    lp = np.array([5.0, -7.4])
    f.add(Tube([np.array([lp[0], lp[1], G - 0.3]), np.array([lp[0], lp[1], G + 5.6])], [fp(0.3, 0.52)] * 2), k=0.05)  # lantern post
    f.add(Box(np.array([lp[0], lp[1], G + 6.2]), (0.55, 0.55, 0.65), 0.08), k=0.05)  # paper lantern box
    f.add(Cone(np.array([lp[0], lp[1], G + 6.85]), np.array([lp[0], lp[1], G + 7.6]), 0.8, fp(0.12, 0.46)), k=0.05)  # little roof
    for zz in (5.75, 6.65):
        f.add(Box(np.array([lp[0], lp[1], G + zz]), (0.65, 0.65, fp(0.1, 0.46)), 0.03), k=0.02)
    # reeds on the far bank
    for j in range(6):
        b = np.array([-7.5 + 1.0 * j, 6.5 - 0.3 * j, G + 0.3])
        f.add(Cone(b, b + np.array([0.3 * ((-1) ** j), 0.4, 4.0 + 0.6 * (j % 3)]), fp(0.38, 0.5), rf(0.25)), k=0.08)
    # a stone jizo on the near bank: lotus pedestal, robed body, round head under a knitted hood, bib, staff
    jz = np.array([-6.8, -6.0, G + 0.5])
    f.add(Cone(jz, jz + np.array([0, 0, 0.5]), 1.1, 1.2), k=0.05)  # pedestal
    for a in np.linspace(0, 2 * math.pi, 9)[:-1]:
        f.add(Sphere(jz + np.array([1.05 * math.cos(a), 1.05 * math.sin(a), 0.5]), 0.35), k=0.08)  # lotus petals
    f.add(Ellipsoid(jz + np.array([0, 0, 1.9]), (0.85, 0.7, 1.45)), k=0.2)  # robed body
    jh = jz + np.array([0, -0.05, 3.55])
    f.add(Sphere(jh, 0.66), k=0.2)  # head
    f.add(Ellipsoid(jh + np.array([0, 0.1, 0.22]), (0.72, 0.72, 0.6)), k=0.06)  # knitted hood
    f.add(Torus(jh + np.array([0, 0.0, 0.05]), (0, 0.35, 1.0), 0.68, fp(0.12, 0.22)), k=0.04)  # hood brim
    for sx in (-1, 1):
        f.sub(Ellipsoid(jh + np.array([sx * 0.22, -0.6, -0.05]), (0.14, 0.1, 0.05)), k=0.02)  # closed eyes
    f.add(Ellipsoid(jz + np.array([0, -0.55, 2.75]), (0.75, fp(0.25, 0.4), 0.45)), k=0.1)  # bib
    f.add(Sphere(jz + np.array([0.0, -0.75, 2.1]), 0.3), k=0.06)  # jewel held at the chest
    st = jz + np.array([0.8, -0.45, 0.2])
    f.add(Tube([st, st + np.array([0, 0, 4.4])], [fp(0.28, 0.5)] * 2), k=0.05)  # shakujo staff
    f.add(Torus(st + np.array([0, 0, 4.55]), (0, 1, 0), 0.42, fp(0.28, 0.5)), k=0.03)  # its ring head
    f.add(Ellipsoid(jz + np.array([0.65, -0.45, 2.3]), (0.3, 0.3, 0.35)), k=0.08)  # hand on the staff
    # ---- the ghost woman, stooped, in a white burial kimono trailing into the water
    c = np.array([-0.6, 0.6])
    f.add(Dress((c[0], c[1], G), 1.45, 1.25, G + 7.0, G + 1.4, flare=0.22, folds=(0.25, 11), hem_amp=0.3, bead=fp(0.2, 0.45),
                ragged=0.5, seed=seed), k=0.3)  # skirt ending above the water
    f.add(Cone(np.array([c[0], c[1], W - 0.3]), np.array([c[0], c[1], G + 2.6]), 1.75, 1.6), k=0.4)  # her body fading down into the water
    rng2 = np.random.default_rng(seed + 1)
    for j in range(11):  # the hem dissolving into wisps that drift downstream and sink into the water
        a = j * 2 * math.pi / 11 + 0.2
        rr = 1.45 + 0.22 * 5.6
        p0 = np.array([c[0] + rr * 0.92 * math.sin(a), c[1] - rr * 0.85 * math.cos(a), G + 1.9])
        drift = sd_ * (1.4 + rng2.uniform(0, 1.4)) + np.array([0, 0, 0])
        Q = spline([p0, p0 + np.array([0, 0, -0.8]) + drift * 0.35, p0 + drift + np.array([0, 0, -1.6]), p0 + drift * 1.3 + np.array([0.2, 0.1, -1.95])], 3)
        f.add(Tube(Q, np.linspace(fp(0.5, 0.55), fp(0.28, 0.46), len(Q)).tolist()), k=0.25)

    tc = np.array([c[0], c[1] - 0.3, G + 8.4])
    f.add(Ellipsoid(tc, (1.45, 1.15, 1.8), rot_matrix(18, 0, 0)), k=0.6)  # stooped torso
    f.add(Torus(np.array([c[0], c[1] - 0.05, G + 6.9]), np.array([0, 0.2, 1.0]), 1.45, 0.35), k=0.2)  # thin obi
    # left-over-right burial collar
    f.add(Tube([tc + np.array([-0.7, -0.7, 1.4]), tc + np.array([0.25, -1.15, 0.2]), tc + np.array([0.5, -1.15, -1.2])], [fp(0.22, 0.46)] * 3), k=0.1)
    f.add(Tube([tc + np.array([0.7, -0.7, 1.4]), tc + np.array([-0.1, -1.05, 0.5])], [fp(0.22, 0.46)] * 2), k=0.1)
    # gaunt head bowed forward, triangular headband
    hc = tc + np.array([0, -1.25, 2.4])
    f.add(Tube([tc + np.array([0, -0.4, 1.4]), hc + np.array([0, 0.3, -0.5])], [0.6, 0.55]), k=0.3)
    f.add(Ellipsoid(hc, (1.0, 1.1, 1.25), rot_matrix(15, 0, 0)), k=0.3)
    f.add(Func(lambda X, Y, Z: np.maximum(np.maximum(np.abs(Y - (hc[1] - 0.95)) - fp(0.3, 0.46), np.abs(X - hc[0]) + 0.8 * (Z - (hc[2] + 0.45)) - 0.5), (hc[2] + 0.25) - Z),
               hc - 1.5, hc + 1.5), k=0.08)  # hitai-kakushi
    for sx in (-1, 1):
        f.sub(Ellipsoid(hc + np.array([sx * 0.38, -1.0, 0.05]), (0.25, 0.2, fp(0.14, 0.18))), k=0.05)  # downcast eyes
    f.add(Cone(hc + np.array([0, -1.05, 0.0]), hc + np.array([0, -1.25, -0.35]), 0.2, rf(0.2)), k=0.08)  # nose
    for sx in (-1, 1):
        f.add(Tube([hc + np.array([sx * 0.12, -1.06, 0.36]), hc + np.array([sx * 0.62, -0.93, 0.14])], [fp(0.14, 0.4), fp(0.13, 0.38)]), k=0.05)  # brows raised in grief
        f.add(Ellipsoid(hc + np.array([sx * 0.4, -0.98, -0.12]), (0.24, 0.12, 0.1)), k=0.05)  # swollen lower lids
        f.sub(Ellipsoid(hc + np.array([sx * 0.62, -0.82, -0.4]), (0.22, 0.15, 0.3)), k=0.06)  # hollow cheeks
    ML = spline([hc + np.array([-0.35, -0.98, -0.72]), hc + np.array([0, -1.08, -0.6]), hc + np.array([0.35, -0.98, -0.72])], 3)
    f.sub(Tube(ML, [fp(0.07, 0.11)] * len(ML)), k=0.03)  # downturned mouth
    for (x0, x1) in ((0.35, 0.25), (0.55, 0.62), (-0.5, -0.42)):  # strands of hair fallen across the face
        HS = spline([hc + np.array([x0 * 0.6, -0.55, 1.15]), hc + np.array([x0, -1.0, 0.45]), hc + np.array([x1, -1.12, -0.35]),
                     hc + np.array([x1 * 1.1, -0.95, -1.05])], 3)
        f.add(Tube([q + np.array([0, 0.1, 0]) for q in HS], [fp(0.22, 0.42)] * len(HS)), k=0.05)
    # long straight hair falling forward over the shoulders and down the back
    for j in range(13):
        a = math.radians(-170 + 340 * j / 12)
        d = np.array([math.sin(a), math.cos(a), 0])
        p = hc + d * 0.85 + np.array([0, 0.1, 0.55])
        front = abs(a) > math.radians(110)
        if front:
            continue
        drop = 4.2 if not front else 3.6
        Q = spline([p, p + d * 0.6 + np.array([0, 0.1 if not front else -0.2, -1.4]), p + d * 0.8 + np.array([0, 0.25 if not front else -0.7, -drop])], 2)
        f.add(Tube(Q, [fp(0.42, 0.5), fp(0.42, 0.5), fp(0.4, 0.48), fp(0.38, 0.48), fp(0.36, 0.47)]), k=0.2)
    # thin arms holding out the swaddled baby
    bb = tc + np.array([0, -3.4, -0.2])
    for sx in (-1, 1):
        sh = tc + np.array([sx * 1.3, -0.2, 1.0])
        el = sh + np.array([sx * 0.5, -1.2, -1.3])
        hd = bb + np.array([sx * 0.9, 0.3, -0.4])
        f.add(Tube([sh, el], [0.6, 0.55]), k=0.25)
        f.add(Ellipsoid(el + np.array([0, 0.25, -0.6]), (0.55, 0.7, 0.9)), k=0.25)  # hanging sleeve
        f.add(Tube([el, hd], [fp(0.36, 0.5), fp(0.3, 0.48)]), k=0.12)
        f.add(Sphere(hd, 0.33), k=0.08)
    f.add(Ellipsoid(bb, (1.15, 0.8, 0.85), rot_matrix(0, 15, 0)), k=0.15)  # swaddle
    for t in (-0.4, 0.2):
        f.add(Torus(bb + np.array([t, 0, 0]), (1, 0, 0.25), 0.8, fp(0.12, 0.2)), k=0.03)  # wrapping folds
    bh = bb + np.array([-1.0, -0.15, 0.35])
    f.add(Sphere(bh, 0.55), k=0.15)  # baby's head
    f.add(Torus(bh + np.array([0.1, 0, 0]), (1, 0, 0), 0.5, fp(0.15, 0.3)), k=0.05)  # hood rim
    f.sub(Sphere(bh + np.array([-0.15, -0.5, 0.05]), fp(0.12, 0.15)), k=0.02)  # tiny mouth
    HEAD_TOP = float(hc[2] + 1.5 - H)
    # ---- ripples spreading round her on the water
    for r in (2.4, 3.2):
        f.add(Torus(np.array([c[0], c[1], W - 0.05]), (0, 0, 1), r, fp(0.28, 0.4)), k=0.1)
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
    """Top of her head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ubume.py",
#  "items": [
#   {"id": "detail:ubume", "name": "Ubume", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/ubume.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["water"],
#     "features": ["burial kimono", "long loose hair", "river crossing", "triangular headband"],
#     "gear": ["swaddled infant"],
#     "origin": ["japanese"],
#     "pose": ["standing in a stream holding out her baby"],
#     "race": ["ubume"],
#     "role": ["ghost"]}}
#  ]}
# ///
