"""Sunakake-baba, Medium, 25 mm base: the sand-throwing hag of Japanese folklore (Nara and Hyogo), an old
woman who hides in the trees by lonely shrines and throws sand down on people walking beneath. She crouches
on a crooked branch of an old pine by a shrine path, cackling, one hand flinging a stream of sand that pours
down to the path in a widening plume, the other gripping the trunk; a little bag of sand hangs at her waist,
and sand lies heaped on a stone lantern below.

Built directly as one signed-distance field in the 25 mm frame: a gnarled pine (trunk, roots, a crooked
branch, needle tufts); a crouching old woman (bent back, knobbly knees, bare feet gripping the branch, a
ragged kimono, a sash with a cloth sand bag, wild white hair, a hooked nose, a toothy cackle); the flung sand
as a plume of particles joined into a falling stream down to a sand heap on the path (which also braces the
pose); a small stone lantern.

Base (earth): a shrine path.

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

META = {"name": "Sunakake-baba", "diam": 25.0, "size": "M", "height": 20.0, "color": (150, 130, 110)}
TAGS = {"category": "monster", "race": "sunakake-baba", "creature_type": "fey", "role": "trickster",
        "weapons": [], "gear": ["sand bag"], "armor": "none",
        "features": ["old woman", "throws sand", "lurks in trees", "wild white hair"],
        "pose": "crouched on a pine branch, flinging sand down onto the path"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=2727):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 23.5), config.vox(config.fdm_pick(0.08, 0.086)))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    fp = config.fdm_pick
    tc = np.array([5.0, 4.5])

    def plates(X, Y, Z):  # plated pine bark: raised scales split by fissures
        th = np.arctan2(Y - tc[1], X - tc[0])
        return fp(0.14, 0.08) * np.tanh(fp(3.0, 1.8) * np.sin(Z * 1.7 + 0.9 * nz(X, Y, Z)) * np.sin(th * 7 + 0.45 * Z)) + 0.04 * nz(X * 3, Y * 3, Z * 3)
    bark = lambda X, Y, Z: 0.12 * nz(X * 1.5, Y * 1.5, Z * 0.5)
    # ---- the old pine
    trunk = spline([np.array([tc[0], tc[1], G - 0.5]), np.array([tc[0] - 0.5, tc[1], G + 7.0]), np.array([tc[0] + 0.3, tc[1] - 0.3, G + 14.0]),
                    np.array([tc[0] - 0.3, tc[1] + 0.2, G + 20.0])], 5)
    n = len(trunk)
    f.add(Displace(Tube(trunk, [1.9 - 0.9 * i / (n - 1) for i in range(n)]), plates, 0.2), k=0.3)
    for a_ in (-140, -60, 20, 100, 180):
        r = math.radians(a_)
        d = np.array([math.cos(r), math.sin(r), 0])
        p0 = np.array([tc[0], tc[1], G + 2.0]) + d * 1.4
        f.add(Displace(Tube(spline([p0, p0 + d * 1.8 + np.array([0, 0, -1.2]), p0 + d * 3.0 + np.array([0, 0, -1.8])], 3), [max(r, fp(0.36, 0.52)) for r in (0.9, 0.75, 0.6, 0.5, 0.42, 0.38, 0.36)]), bark, 0.12), k=0.5)
    br = spline([np.array([tc[0] - 0.4, tc[1], G + 11.0]), np.array([2.0, 3.0, G + 11.8]), np.array([-1.5, 1.8, G + 11.2]), np.array([-4.8, 1.2, G + 12.4])], 4)
    nb = len(br)
    f.add(Displace(Tube(br, [1.0 - 0.45 * i / (nb - 1) for i in range(nb)]), plates, 0.2), k=0.4)  # crooked branch
    bristle = lambda X, Y, Z: fp(0.1, 0.05) * nz(X * 3.2, Y * 3.2, Z * 3.2)
    for (p, up) in ((br[-1], (-0.6, -0.2, 1.0)), (trunk[-1], (0, 0, 1.0)), (trunk[int(n * 0.75)], (0.7, 0.3, 0.6))):  # bottlebrush needle clusters
        up = _n(np.array(up))
        u0 = _n(np.cross(up, (1.0, 0.2, 0)))
        v0 = np.cross(up, u0)
        for j in range(5):
            a_ = j * 2 * math.pi / 5 + 0.4
            d = _n(up * 1.0 + (math.cos(a_) * u0 + math.sin(a_) * v0) * 0.9)
            q0 = p + d * 0.4
            q1 = p + d * rng.uniform(1.7, 2.3)
            f.add(Tube([p, q0], [fp(0.3, 0.5)] * 2), k=0.1)  # twig
            f.add(Displace(Tube([q0, (q0 + q1) / 2, q1], [0.6, 0.75, 0.55]), bristle, 0.16), k=0.15)  # brush of needles
    HEAD_TOP = float(trunk[-1][2] + 2.6 - H)
    # ---- the crouching old woman, enlarged and leaning out over the path
    seat = br[int(nb * 0.55)] + np.array([0, 0, 0.9])
    S = 1.3
    RL = rot_matrix(0, 0, 25) @ rot_matrix(16, 0, 0)  # leaning forward, turned toward the path
    Hg = lambda v: seat + S * (RL @ np.asarray(v, float))
    rag = lambda X, Y, Z: 0.07 * nz(X * 2, Y * 2, Z * 2)
    f.add(Displace(Ellipsoid(Hg((0, 0.2, 0.6)), np.array([1.6, 1.3, 1.2]) * S, RL), rag, 0.08), k=0.4)  # haunches in the kimono
    f.add(Displace(Tube(spline([Hg((0, 0.3, 0.8)), Hg((0, -0.2, 2.6)), Hg((0, -1.4, 3.6))], 3),
                        [r * S for r in (1.5, 1.45, 1.4, 1.35, 1.3, 1.2, 1.1)]), rag, 0.08), k=0.6)  # bent back
    for sx in (-1, 1):  # knobbly knees up, bare feet gripping the branch
        kn = Hg((sx * 1.0, -1.4, 1.6))
        ft = Hg((sx * 0.8, -1.0, -0.5))
        f.add(Tube([Hg((sx * 0.8, -0.2, 0.4)), kn, ft], [0.6 * S, 0.45 * S, 0.38 * S]), k=0.25)
        f.add(Sphere(kn, 0.5 * S), k=0.12)
        f.add(Ellipsoid(ft + RL @ np.array([0, -0.3, -0.1]) * S, np.array([0.4, 0.7, 0.28]) * S, RL), k=0.12)
        for j in range(3):
            f.add(Cone(Hg((sx * 0.8 - 0.25 + 0.25 * j, -1.85, -0.55)), Hg((sx * 0.8 - 0.25 + 0.25 * j, -1.95, -1.05)), rf(0.22), rf(0.2)), k=0.04)  # toes curled over
    f.add(Torus(Hg((0, 0.1, 1.6)), RL @ _n(np.array([0, 0.3, 1.0])), 1.45 * S, fp(0.26, 0.42)), k=0.05)  # sash
    bag = Hg((1.4, -0.6, 0.6))
    f.add(Displace(Ellipsoid(bag, np.array([0.6, 0.55, 0.75]) * S), rag, 0.08), k=0.15)  # cloth sand bag
    f.add(Ellipsoid(bag + np.array([0, 0, 0.75 * S]), np.array([0.35, 0.3, 0.25]) * S), k=0.08)  # its tie
    # head: hooked nose, toothy cackle, a wild matted white mane
    hc = Hg((0, -2.4, 4.3))
    Rh = RL
    Fp = lambda v: hc + S * (Rh @ np.asarray(v, float))
    f.add(Cone(Hg((0, -1.4, 3.6)), Fp((0, 0.5, -0.8)), 0.5 * S, 0.5 * S), k=0.25)
    f.add(Ellipsoid(hc, np.array([1.15, 1.25, 1.3]) * S, Rh), k=0.2)
    for sx in (-1, 1):
        e = Fp((sx * 0.45, -1.05, 0.25))
        f.sub(Ellipsoid(e, np.array([0.32, 0.24, 0.2]) * S, Rh), k=0.05)
        f.add(Sphere(Fp((sx * 0.45, -0.97, 0.25)), max(0.17 * S, rf(0.17))), k=0.02)  # glinting eye
        f.add(Ellipsoid(Fp((sx * 0.48, -1.05, 0.52)), np.array([0.36, fp(0.16, 0.3), fp(0.12, 0.28)]) * S, Rh @ rot_matrix(0, -sx * 18, 0)), k=0.05)  # wicked brow
        f.add(Ellipsoid(Fp((sx * 0.7, -0.95, -0.35)), np.array([0.32, 0.22, 0.22]) * S, Rh), k=0.1)  # wrinkled cheek
    f.add(Tube(spline([Fp((0, -1.05, 0.2)), Fp((0, -1.65, -0.1)), Fp((0, -1.55, -0.55))], 2), [max(r * S, fp(0.3, 0.47)) for r in (0.28, 0.3, 0.28, 0.27, 0.26)]), k=0.1)  # hooked nose
    mc = Fp((0, -1.0, -0.78))
    f.sub(Ellipsoid(mc, np.array([0.55, fp(0.4, 0.3), fp(0.3, 0.24)]) * S, Rh), k=0.05)  # cackling mouth, wide open
    for x in ((-0.24, 0.22) if not config.FDM else ()):
        f.add(Box(Fp((x, -0.88, -0.6)), np.array([fp(0.17, 0.3), 0.3, 0.3]) * S, 0.05, Rh), k=0.03)  # two snaggle teeth
    f.add(Ellipsoid(Fp((0, -0.85, -1.25)), np.array([0.45, 0.35, 0.3]) * S, Rh), k=0.15)  # pointed chin
    hair = lambda X, Y, Z: fp(0.11, 0.06) * nz(X * 2.2, Y * 2.2, Z * 2.2)
    f.add(Displace(Ellipsoid(Fp((0, 0.45, 0.45)), np.array([1.45, 1.35, 1.45]) * S, Rh), hair, 0.2), k=0.3)  # matted mass of hair
    for j in range(22):  # wild matted locks springing out in every direction
        a_ = rng.uniform(0, 2 * math.pi)
        el = rng.uniform(-0.35, 1.2)
        d = np.array([math.cos(a_) * math.cos(el), math.sin(a_) * math.cos(el) * 0.8 + 0.35, math.sin(el)])
        if d[1] < -0.35 and d[2] < 0.6:
            continue
        d = _n(d)
        root = Fp(d * np.array([1.1, 1.15, 1.2]) + np.array([0, 0.2, 0.3]))
        dw = Rh @ d
        L = rng.uniform(1.2, 2.1) * S
        kink = _n(np.cross(dw, (0, 0, 1)) + 1e-6) * rng.uniform(-0.4, 0.4)
        lock = [root, root + dw * L * 0.5 + kink, root + dw * L + kink * 0.3 + np.array([0, 0, -0.25])]
        f.add(Displace(Tube(lock, [fp(0.55, 0.62), fp(0.46, 0.56), fp(0.38, 0.52)]), hair, 0.16), k=0.2)
    # arms: one gripping the trunk, one flung out scattering sand
    hand = Fp((-2.3, -1.3, 0.7))
    for sx, hd in ((1, np.array([tc[0] - 1.3, tc[1] - 0.9, G + 14.5])), (-1, hand)):
        sh = Hg((sx * 1.2, -1.0, 3.2))
        el_ = (sh + hd) / 2 + np.array([sx * 0.6, 0.4, -0.6])
        f.add(Tube([sh, el_, hd], [0.48 * S, 0.4 * S, 0.34 * S]), k=0.2)
        f.add(Displace(Ellipsoid(el_ + np.array([0, 0.3, -0.5]), np.array([0.55, 0.7, 0.9]) * S), rag, 0.08), k=0.2)  # ragged sleeve
        f.add(Ellipsoid(hd, np.array([0.36, 0.3, 0.32]) * S), k=0.1)
        for j in range(4):
            d = _n(np.array([-sx * 0.6 + 0.3 * (j - 1.5), -0.8, 0.3 + (0.4 if sx < 0 else 0)]))
            f.add(Cone(hd + d * 0.3 * S, hd + d * 0.9 * S, rf(0.19), rf(0.17)), k=0.04)  # bony fingers, splayed on the flinging hand
    HEAD_TOP = float(max(HEAD_TOP + H, hc[2] + 2.6 * S) - H)
    # ---- the flung sand: a fanning spray that leaves the hand outward, arcs over and falls, thinning to grains at its edges
    heap_c = np.array([-4.4, -5.2])
    out0 = _n(np.array([heap_c[0] - hand[0], heap_c[1] - hand[1], 0]))
    side0 = np.array([-out0[1], out0[0], 0])
    gz = G + 0.5
    lands = []
    for j in range(7):
        sp = (j - 3) / 3.0  # -1 .. 1 across the fan
        ang = sp * math.radians(55)
        dirh = out0 * math.cos(ang) + side0 * math.sin(ang)
        dist = 4.6 + 1.0 * (1 - abs(sp)) + 0.4 * math.sin(3 * j)
        vz = 2.4  # flung up and out before it falls
        hv = dirh * dist
        g_ = 2 * (hand[2] + vz - gz)
        pts = [hand + hv * t + np.array([0, 0, vz * t - 0.5 * g_ * t * t]) for t in np.linspace(0.04, 1.0, 11)]
        lands.append(pts[-1])
        if abs(sp) > 0.9:  # the fan's edges break up into scattered grains
            for t in np.linspace(0.12, 0.9, fp(7, 5)):
                q = hand + hv * t + np.array([0, 0, vz * t - 0.5 * g_ * t * t])
                f.add(Sphere(q, fp(0.36, 0.52)), k=0.15)
            pts = pts[:3]
        f.add(Tube(pts, [fp(0.3, 0.5)] * len(pts)), k=0.2)
        for t in ((0.35, 0.6, 0.8) if not config.FDM else ()):  # grains peeling off the stream
            q = hand + hv * t + np.array([0, 0, vz * t - 0.5 * g_ * t * t]) + side0 * 0.35 * (1 if j % 2 else -1)
            f.add(Sphere(q, fp(0.33, 0.5)), k=0.15)
    for q in lands:  # each stream raising a little cone of sand where it lands
        f.add(Displace(Ellipsoid(np.array([q[0], q[1], G + 0.25]), (1.2, 1.2, 0.55)), lambda X, Y, Z: 0.08 * nz(X * 3, Y * 3, Z * 3), 0.1), k=0.4)
    # ---- a stone lantern: base, pillar, platform, a fire box with windows, a kasa roof with curled corners, a jewel
    lc = np.array([-6.6, 3.2, G])
    f.add(Box(lc + np.array([0, 0, 0.3]), np.array([1.15, 1.15, 0.3]), 0.12), k=0.1)  # kiso base
    f.add(Cone(lc + np.array([0, 0, 0.5]), lc + np.array([0, 0, 3.1]), 0.55, 0.48), k=0.1)  # sao pillar
    f.add(Box(lc + np.array([0, 0, 3.25]), np.array([1.0, 1.0, 0.25]), 0.12), k=0.1)  # chudai platform
    fb = lc + np.array([0, 0, 4.05])
    f.add(Box(fb, np.array([fp(0.8, 0.95), fp(0.8, 0.95), 0.6]), 0.1), k=0.05)  # hibukuro fire box
    ww = fp(0.38, 0.3)
    wy_, wd_ = fp(0.6, 1.0), fp(0.5, 0.42)  # FDM: recessed windows, not cut through (the core between them was too thin)
    f.sub(Box(fb + np.array([0, -wy_, 0.05]), np.array([ww, wd_, 0.38]), 0.06), k=0.03)  # front window
    f.sub(Box(fb + np.array([0, wy_, 0.05]), np.array([ww, wd_, 0.38]), 0.06), k=0.03)  # back window
    for sx in ((-1, 1) if not config.FDM else ()):
        f.sub(Tube([fb + np.array([sx * fp(0.55, 0.65), 0, 0.05]), fb + np.array([sx * 1.1, 0, 0.05])], [fp(0.3, 0.28)] * 2), k=0.03)  # round moon windows on the sides
    rb = lc + np.array([0, 0, 4.65])
    rw = 1.65

    def kasa(X, Y, Z):  # a square pyramidal roof
        qx, qy, qz = X - rb[0], Y - rb[1], Z - rb[2]
        w = rw - 0.15 - (rw - 0.5) * np.clip((qz - 0.3) / 0.9, 0, 1)
        return np.maximum(np.maximum(np.abs(qx), np.abs(qy)) - w, np.maximum(0.1 - qz, qz - 1.2)) * 0.8
    f.add(Box(rb + np.array([0, 0, 0.0]), np.array([rw, rw, fp(0.3, 0.55)]), 0.12), k=0.05)  # eave slab
    f.add(Func(kasa, rb - 2.2, rb + 2.2), k=0.08)
    for (cx_, cy_) in ((1, 1), (1, -1), (-1, 1), (-1, -1)):  # warabite: curled-up corners
        c0 = rb + np.array([cx_ * (rw - 0.15), cy_ * (rw - 0.15), 0.15])
        f.add(Cone(c0, c0 + np.array([cx_ * 0.3, cy_ * 0.3, 0.28]), fp(0.34, 0.5), rf(0.24)), k=0.1)
    f.add(Sphere(rb + np.array([0, 0, 1.35]), 0.42), k=0.1)  # hoju jewel
    f.add(Cone(rb + np.array([0, 0, 1.6]), rb + np.array([0, 0, 2.05]), 0.28, rf(0.12)), k=0.05)
    # ---- the victim's straw kasa, dropped on the path and half buried in sand, and a fallen walking stick
    kh = np.array([0.4, -8.2, G + 0.2])
    ka = _n(np.array([0.3, -0.4, 1.0]))
    f.add(Cone(kh, kh + ka * 1.1, 2.0, 0.3), k=0.15)
    f.add(Displace(Ellipsoid(kh + np.array([-1.0, 0.6, 0.1]), (1.1, 0.8, 0.45)), lambda X, Y, Z: 0.1 * nz(X * 3, Y * 3, Z * 3), 0.12), k=0.4)  # sand drifted over its brim
    f.add(Cone(np.array([2.4, -6.0, G + 0.15]), np.array([4.6, -8.0, G + 0.15]), rf(0.3), rf(0.3)), k=0.08)  # walking stick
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
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the pine's crown above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sunakake_baba.py",
#  "items": [
#   {"id": "detail:sunakake_baba", "name": "Sunakake-baba", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/sunakake_baba.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "temple"],
#     "features": ["lurks in trees", "old woman", "throws sand", "wild white hair"],
#     "gear": ["sand bag"],
#     "origin": ["japanese"],
#     "pose": ["crouched on a pine branch, flinging sand down onto the path"],
#     "race": ["sunakake-baba"],
#     "role": ["trickster"]}}
#  ]}
# ///
