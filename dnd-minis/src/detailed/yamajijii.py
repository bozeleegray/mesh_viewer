"""Yama-jijii, Medium, 25 mm base: the mountain old man of Japanese (Kumano, Tosa) folklore, a wizened, hairy old man
of the deep mountains with a single great eye and a single leg, who hops through the forest and leaves lone
footprints in the snow, a hearty eater who can shatter a log with a shout. He hops on his one leg across a snowy
mountain clearing, leaning on a gnarled branch, his single great eye wide, a bundle of firewood on his back,
leaving a trail of single footprints behind him.

Built directly as one signed-distance field in the 25 mm frame: a stooped, wiry old body with a rag of a straw
cape, one sturdy leg with a big bare foot, long sinewy arms, one gripping a gnarled walking branch; a head with a
single great eye under a bushy brow, a hooked nose, a toothless grin and a long straggly white beard and hair; a
firewood bundle tied on his back; single footprints in the snow, snow-laden pines and drifts.

Detail pass (#1945): the pine tiers are plane-clipped cones (rounded rims) with needle striations, drooping
needle sprays and snow caps that thin out to a ragged edge; the hair is a matted tangle falling back over the
shoulders; the single eye is enlarged to dominate the face; he is caught mid-hop, the foot just off the snow
over a burst of kicked-up snow.

Base (rocky): a snowy mountain clearing.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Yama-jijii", "diam": 25.0, "size": "M", "height": 15.0, "color": (170, 160, 140)}
TAGS = {"category": "monster", "race": "yamajijii", "creature_type": "fey", "role": "mountain hermit",
        "weapons": [], "gear": ["walking branch", "firewood bundle"], "armor": "none",
        "features": ["one great eye", "one leg", "long white beard", "matted hair", "snow kicked up", "snow-laden pine"],
        "pose": "mid-hop on one leg, foot off the snow, leaning on a branch"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _tier(c, z0, h, r):
    """Plane-clipped pine tier: a sharp cone (base radius r at z0, apex at z0 + h) cut flat underneath."""
    rr = 0.36  # rounding: the rim edge stays >= 0.7 mm thick
    z0, h, r = z0 + rr, h - rr, r - 1.4 * rr
    s = h / math.hypot(h, r)

    def fn(X, Y, Z):
        q = np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2)
        return np.maximum((q - r * (z0 + h - Z) / h) * s, z0 - Z) - rr
    return fn


def build(seed=7575):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 17.0), config.vox(0.08))
    nz = Noise3(0.8, seed)
    nf = Noise3(0.35, seed + 1)
    G = H + 0.2
    # ---- snow drifts with a trail of single footprints
    f.add(Displace(Ellipsoid(np.array([0, 2.0, G - 0.2]), (10.0, 9.0, 1.0)), lambda X, Y, Z: 0.12 * nz(X * 0.8, Y * 0.8, Z), 0.15), k=0.3)
    for (x, y) in ((3.0, 4.0), (5.0, 7.0), (2.0, 7.8)):  # lone footprints
        f.sub(Ellipsoid(np.array([x, y, G + 0.75]), (0.6, 1.0, 0.35), rot_matrix(0, 0, 25)), k=0.05)
    # ---- snow-laden pine: plane-clipped cone tiers, needle sprays drooping from each rim, snow caps on top
    pb = np.array([-6.1, 4.2, G])
    f.add(Tube([pb, pb + np.array([0, 0, 12.0])], [0.75, 0.4]), k=0.1)
    tiers = ((1.8, 3.6, 3.35), (4.4, 3.3, 2.85), (6.8, 3.0, 2.3), (9.0, 2.7, 1.65), (10.9, 2.5, 1.0))
    for i, (z0, h, r) in enumerate(tiers):
        zb = pb[2] + z0
        fn = _tier(pb, zb, h, r)
        lo = pb + np.array([-r - 0.3, -r - 0.3, z0 - 0.3])
        hi = pb + np.array([r + 0.3, r + 0.3, z0 + h + 1.0])
        # needle striations: shallow radial ridges on the tier skin
        f.add(Func(lambda X, Y, Z, fn=fn: fn(X, Y, Z) - 0.06 * np.cos(np.arctan2(Y - pb[1], X - pb[0]) * 26 + 3.0 * nz(X, Y, Z)),
                   lo, hi), k=0.05)
        n = int(4 + 2.6 * r)
        for j in range(n):  # needle sprays drooping off the rim
            a = 2 * math.pi * (j + 0.5 * (i % 2)) / n
            d = np.array([math.cos(a), math.sin(a), 0.0])
            t = np.array([-math.sin(a), math.cos(a), 0.0])
            p0 = pb + d * (r * 0.78) + np.array([0, 0, z0 + 0.25])
            tip = p0 + d * 0.85 + np.array([0, 0, -0.55])
            f.add(Cone(p0, tip, 0.5, 0.44), k=0.1)
            for s_ in (-1, 1):
                f.add(Cone(p0, tip + t * 0.3 * s_ + np.array([0, 0, 0.15]), 0.46, config.fdm_pick(0.42, 0.48)), k=0.1)
        # snow cap: a lumpy layer over the upper part of the tier that thins out to nothing at its ragged lower edge
        zc = zb + 0.42 * h

        def snow(X, Y, Z, fn=fn, zc=zc):
            w = np.clip((Z - zc - 0.35 * nz(X * 2, Y * 2, Z)) / 0.5, 0.0, 1.0)
            return fn(X, Y, Z) - w * (0.2 + 0.1 * nf(X, Y, Z))
        f.add(Func(snow, lo, hi), k=0.08)
    f.add(Displace(Sphere(pb + np.array([0, 0, 13.25]), 0.35), lambda X, Y, Z: 0.08 * nf(X, Y, Z), 0.1), k=0.15)  # snow on the tip
    # ---- the old man, caught mid-hop on his one leg
    L = 1.4  # hop lift: the foot hangs just off the snow
    c = np.array([1.0, -0.8])
    ft = np.array([c[0], c[1], G + 0.8 + L])
    Rf = rot_matrix(20, 0, 0)  # toes pointed down as he springs
    f.add(Ellipsoid(ft + Rf @ np.array([0, -0.6, 0.0]), (0.8, 1.5, 0.45), Rf), k=0.15)  # big bare foot
    for k_ in range(5):
        f.add(Sphere(ft + Rf @ np.array([-0.5 + 0.25 * k_, -2.0, -0.05]), 0.3), k=0.05)  # toes
    # snow kicked up off the heel: a burst rising from the snow under the heel, spray flung back
    heel = ft + Rf @ np.array([0, 0.6, -0.35])
    gb = np.array([heel[0], heel[1] + 0.3, G + 0.55])
    for (dp, r_) in (((0, 0, 0), 0.85), ((0, -0.05, 0.45), 0.6), ((0.1, -0.1, 0.85), 0.5), ((-0.45, 0.35, 0.3), 0.55),
                     ((0.5, 0.4, 0.25), 0.5), ((0.0, 0.8, 0.55), 0.48), ((-0.4, 1.3, 1.0), 0.42), ((0.45, 1.5, 0.9), 0.4),
                     ((0.0, 1.9, 1.5), 0.38), ((-0.75, 0.9, 1.3), 0.38), ((0.75, 1.0, 1.4), 0.36), ((-1.0, 0.2, 0.8), 0.4),
                     ((1.05, 0.2, 0.75), 0.4), ((-1.25, 0.45, 1.25), 0.36), ((1.25, 0.45, 1.2), 0.36), ((0.05, 2.2, 1.95), 0.36),
                     ((-0.5, 1.6, 1.8), 0.34), ((0.6, 1.9, 2.0), 0.32)):
        f.add(Displace(Sphere(gb + np.array(dp), r_), lambda X, Y, Z: 0.07 * nf(X, Y, Z), 0.08), k=0.25)
    f.add(Tube([gb + np.array([0, 0, 0.6]), heel + np.array([0, 0, 0.1])], [0.42, 0.4]), k=0.15)  # contact to the heel
    hip = np.array([c[0], c[1] + 0.3, G + 5.2 + L])
    kn = np.array([c[0], c[1] - 0.6, G + 3.0 + L])
    f.add(Tube([hip, kn, ft + np.array([0, 0.2, 0.3])], [1.0, 0.75, 0.6]), k=0.3)  # one sturdy leg, bent
    f.add(Sphere(kn, 0.75), k=0.15)
    tc = hip + np.array([0, -0.4, 2.2])
    f.add(Ellipsoid(tc, (1.6, 1.3, 2.2), rot_matrix(25, 0, 0)), k=0.6)  # stooped wiry body
    for j in range(14):  # ragged straw cape
        a = math.radians(-150 + 300 * j / 13)
        d = np.array([math.sin(a), math.cos(a), 0])
        if abs(a) > math.radians(120):
            continue
        p = tc + d * 1.4 + np.array([0, 0.3, 1.4])
        f.add(Cone(p, p + d * 0.6 + np.array([0, 0.2, -3.0 - 0.4 * (j % 3)]), 0.5, rf(0.28)), k=0.15)
    # firewood bundle tied on his back with two cord bands wrapped round the sticks
    fb = tc + np.array([0, 1.8, 0.8])
    for j in range(5):
        x = -0.8 + 0.4 * j
        f.add(Tube([fb + np.array([x, 0, -1.8]), fb + np.array([x * 1.1, 0.3, 2.2])], [0.36, 0.34]), k=0.06)
    for z in (-0.8, 0.9):
        yo = 0.3 * (z + 1.8) / 4.0
        sc = 1.0 + 0.1 * (z + 1.8) / 4.0
        loop = [fb + np.array([1.12 * sc * math.cos(t), yo + 0.42 * math.sin(t), z]) for t in np.linspace(0, 2 * math.pi, 25)]
        f.add(Tube(loop, [0.2] * len(loop)), k=0.03)
    # long sinewy arms: right grips a gnarled branch staff, left swings out for balance
    sh_r = tc + np.array([-1.5, -0.6, 1.3])
    hd_r = sh_r + np.array([-1.0, -1.4, -1.0])
    f.add(Tube([sh_r, sh_r + np.array([-0.9, -0.4, -0.8]), hd_r], [0.55, 0.42, 0.36]), k=0.2)
    f.add(Sphere(hd_r, 0.42), k=0.1)
    sb = np.array([hd_r[0] - 0.6, hd_r[1] - 0.8, G + 0.4])
    st = hd_r + np.array([0.2, 0.3, 2.6])
    f.add(Displace(Tube(spline([sb, (sb + st) / 2 + np.array([0.3, 0.2, 0]), st], 2), [0.44, 0.42, 0.4, 0.38, 0.36]),
                   lambda X, Y, Z: 0.08 * nz(X * 4, Y * 4, Z * 4), 0.1), k=0.05)  # gnarled branch
    f.add(Tube([st, st + np.array([-0.6, 0.3, 0.8])], [0.3, 0.3]), k=0.05)  # twig fork
    sh_l = tc + np.array([1.5, -0.6, 1.3])
    hd_l = sh_l + np.array([2.2, -0.8, -0.8])
    f.add(Tube([sh_l, sh_l + np.array([1.2, -0.2, 0.2]), hd_l], [0.55, 0.42, 0.36]), k=0.2)
    f.add(Sphere(hd_l, 0.44), k=0.1)
    for k_ in range(4):
        f.add(Tube([hd_l, hd_l + np.array([0.6, -0.15 * (k_ - 1.5), -0.25 * k_])], [0.31, 0.3]), k=0.04)
    # ---- the head: one great eye dominating the face, hooked nose, toothless grin, white beard
    hc = tc + np.array([0, -1.5, 2.5])
    f.add(Tube([tc + np.array([0, -0.6, 1.8]), hc + np.array([0, 0.4, -0.7])], [0.65, 0.6]), k=0.3)
    f.add(Ellipsoid(hc, (1.3, 1.3, 1.45)), k=0.3)
    f.add(Ellipsoid(hc + np.array([0, -0.7, -1.05]), (1.0, 0.8, 0.65)), k=0.3)  # jaw
    e = hc + np.array([0, -1.0, 0.3])
    f.sub(Sphere(e, 0.93), k=0.06)
    f.add(Sphere(e + np.array([0, 0.03, 0]), 0.86), k=0.03)  # single great eyeball
    f.add(Torus(e + np.array([0, -0.3, 0]), (0, -1, 0), 0.82, 0.22), k=0.06)  # wrinkled lid rim
    f.sub(Sphere(e + np.array([0, -1.02, 0.0]), 0.42), k=0.03)  # large pupil
    f.add(Displace(Ellipsoid(hc + np.array([0, -1.0, 1.25]), (1.05, 0.5, 0.42)), lambda X, Y, Z: 0.07 * nf(X, Y, Z), 0.08), k=0.12)  # bushy brow
    f.add(Tube(spline([hc + np.array([0, -1.5, -0.6]), hc + np.array([0, -1.9, -0.85]), hc + np.array([0, -1.75, -1.1])], 2),
               [0.32, 0.34, 0.32, 0.3, 0.3]), k=0.1)  # hooked nose
    f.sub(Ellipsoid(hc + np.array([0, -1.45, -1.32]), (0.55, 0.25, 0.14)), k=0.04)  # toothless grin
    f.add(Ellipsoid(hc + np.array([0, -0.95, -1.9]), (0.7, 0.4, 0.65)), k=0.25)  # beard root mass
    for j in range(7):  # long straggly white beard: strands at staggered depths and lengths, splaying apart
        x = -0.66 + 0.22 * j
        dy = -0.15 if j % 2 else 0.05
        b0 = hc + np.array([x, -1.25 + dy, -1.5])
        ln = (2.6, 2.0, 2.9, 2.3, 3.0, 1.9, 2.5)[j]
        f.add(Displace(Tube(spline([b0, b0 + np.array([x * 0.25, -0.2, -1.0]), b0 + np.array([x * 0.7 + 0.1 * (j % 3 - 1), 0.2, -ln])], 2),
                            [0.36, 0.35, 0.33, 0.32, 0.31]), lambda X, Y, Z: 0.06 * nf(X, Y, Z), 0.07), k=0.05)
    # wild, matted hair: a tangled mass on the skull and locks that fall back over the shoulders, crossing each other
    f.add(Displace(Ellipsoid(hc + np.array([0, 0.5, 0.15]), (1.3, 1.1, 1.2)), lambda X, Y, Z: 0.2 * nz(X * 3, Y * 3, Z * 3), 0.2), k=0.2)
    for (dx, dy, dz, r_) in ((-0.6, 0.0, 1.2, 0.45), (0.5, 0.2, 1.25, 0.5), (0.0, 0.6, 1.2, 0.5), (-0.9, 0.7, 0.6, 0.45),
                             (0.95, 0.6, 0.55, 0.45), (0.2, -0.3, 1.3, 0.4), (-0.3, 1.1, 0.5, 0.5), (0.5, 1.2, 0.1, 0.45)):
        f.add(Displace(Sphere(hc + np.array([dx, dy, dz]), r_), lambda X, Y, Z: 0.12 * nf(X, Y, Z), 0.13), k=0.2)  # matted clumps
    rng = np.random.default_rng(seed)
    for j in range(11):
        x0 = -1.0 + 2.0 * j / 10
        s0 = hc + np.array([x0, -0.4 + 0.3 * abs(x0), 1.35 - 0.45 * abs(x0)])
        xe = -x0 * 0.4 + rng.uniform(-0.7, 0.7) + 0.5 * np.sign(x0)  # cross over towards the other side
        pts = [s0, s0 + np.array([x0 * 0.4, 0.9, 0.35]), hc + np.array([x0 * 1.1 + rng.uniform(-0.3, 0.3), 1.6, -0.4]),
               hc + np.array([xe * 1.3, 2.0 + rng.uniform(-0.2, 0.3), -1.6 - rng.uniform(0, 0.8)])]
        f.add(Displace(Tube(spline(pts, 2), [0.42, 0.44, 0.42, 0.4, 0.38, 0.36, 0.33]),
                       lambda X, Y, Z: 0.07 * nf(X, Y, Z), 0.08), k=0.12)
    for sx in (-1, 1):  # matted side locks hanging past the ears
        s0 = hc + np.array([sx * 1.15, 0.0, 0.6])
        pts = [s0, s0 + np.array([sx * 0.35, 0.2, -0.8]), s0 + np.array([sx * 0.25, 0.4, -1.9]), s0 + np.array([sx * 0.45, 0.7, -2.6])]
        f.add(Displace(Tube(spline(pts, 2), [0.42, 0.42, 0.4, 0.38, 0.36, 0.34, 0.32]), lambda X, Y, Z: 0.07 * nf(X, Y, Z), 0.08), k=0.15)
    HEAD_TOP = float(pb[2] + 13.6 - H)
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


def measure_height(m):
    """Top of the snowy pine above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yamajijii.py",
#  "items": [
#   {"id": "detail:yamajijii", "name": "Yama-jijii", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/yamajijii.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["arctic", "forest", "mountain"],
#     "features": ["long white beard", "matted hair", "one great eye", "one leg", "snow kicked up", "snow-laden pine"],
#     "gear": ["firewood bundle", "walking branch"],
#     "origin": ["japanese"],
#     "pose": ["mid-hop on one leg, foot off the snow, leaning on a branch"],
#     "race": ["yamajijii"],
#     "role": ["mountain hermit"]}}
#  ]}
# ///
