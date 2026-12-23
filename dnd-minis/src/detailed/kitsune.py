"""Kitsune, Small, 25 mm base: the nine-tailed fox spirit of Japanese folklore trotting past a sacred
stone, head up and turned, jaws parted, one fore paw lifted, its nine great brushes fanned up behind
it like a crown of flames, the tips of three of them burning with kitsune-bi, ghostly foxfire.

Built on the Jackal (`jackal.py`: the lean, level-backed wolf-kit body, fox-like head with large pointed
ears, close lock fur, raised mane), reworked: the single low tail is replaced by nine bushy tails
rooted at the croup and fanning up and outward in a half-circle behind (each a thick, tapering brush
with a swollen, pale tip), three of the tips licked with foxfire (`imp._flame_ops`).

Base (earth): a sacred stone bound with a twisted straw rope (shimenawa) hung with zigzag paper streamers
(shide), an offering cup, pebbles and grass tufts.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Sphere, field_from_ops, rot_matrix
from detailed.bugbear import LockFur, first_hit
from detailed.canine import FlatCone, _n, fur_pass, surface_details
from detailed.death_dog import _bone
from detailed.parts import bezier_tube_ops
from detailed.wolf import foreleg_ops, head_ops, hindleg_ops, lerp, paw_ops

META = {"name": "Kitsune", "diam": 25.0, "size": "S", "height": 22.0, "color": (210, 150, 84)}
TAGS = {"category": "monster", "race": "kitsune", "creature_type": "fey", "role": "trickster",
        "weapons": ["bite", "foxfire"], "gear": [], "armor": "none",
        "features": ["nine tails", "pointed ears", "foxfire", "open jaws", "claws"],
        "pose": "trotting, head up, tails fanned"}


# ------------------------------------------------------------------ skeleton
def skeleton(H):
    g = H + 0.15
    S = {"g": g}
    S["head_c"] = np.array([-0.7, -7.0, g + 13.0])
    S["head_R"] = rot_matrix(-8.0, 0.0, -18.0)
    # long thin legs; hips as high as the shoulders; the left fore paw lifted
    S["rf"] = [(-1.35, -3.6, g + 10.6), (-1.45, -2.9, g + 7.2), (-1.5, -4.0, g + 2.7), (-1.55, -4.3, g + 1.2)]
    S["lf"] = [(1.35, -3.6, g + 10.6), (1.5, -3.0, g + 7.4), (1.6, -5.6, g + 6.0), (1.65, -6.4, g + 5.0)]
    S["lh"] = [(1.2, 4.3, g + 10.0), (1.4, 3.3, g + 6.6), (1.4, 5.6, g + 3.4), (1.4, 5.2, g + 0.85)]
    S["rh"] = [(-1.2, 4.3, g + 10.0), (-1.4, 3.1, g + 6.5), (-1.4, 5.4, g + 3.2), (-1.4, 5.0, g + 0.85)]
    return S


def ear_ops(c, R, s=1.0):
    """Large, upright, rounded hyena ears set wide on the skull and pricked forward: a broad flat
    blade with a round tip (a wide FlatCone ending in a large radius), cupped forward with a rim left
    round the cup and an inner ridge."""
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))
    ops = []
    for sx in (-1, 1):
        b0 = P((sx * 0.95, 0.45, 1.0))
        tip = P((sx * 1.55, 0.2, 3.3))
        opening = R @ _n((sx * 0.3, -1.0, 0.15))
        side = np.cross(opening, tip - b0)
        t = config.fdm_pick(0.7, 1.1)
        ops.append(("add", FlatCone(b0, tip, 0.8 * s, 0.12 * s, t, side=side, rr=0.3 * t), 0.25 * s))
        ops.append(("add", Ellipsoid(b0 + R @ np.array([0, 0.15, -0.2]) * s, np.array([0.7, 0.6, 0.5]) * s, R), 0.25 * s))
        cut = opening * (t * 0.5 + 0.1 * s)
        ops.append(("sub", FlatCone(b0 + (tip - b0) * 0.15 + cut, b0 + (tip - b0) * 0.85 + cut, 0.55 * s, 0.1 * s,
                                    0.6 * s, side=side), 0.15 * s))
        ax = _n(tip - b0)
        q0 = b0 + ax * 0.2 * s + opening * 0.12 * s
        ops += bezier_tube_ops(q0, q0 + ax * 0.5 * s + opening * 0.02 * s, q0 + ax * 0.95 * s,
                               config.r_feature(0.17), config.r_feature(0.14), n=5, k=0.05)  # inner ridge
    return ops


# ------------------------------------------------------------------ build
def build(seed=9009):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.095)
    S = skeleton(H)
    g = S["g"]
    rng = np.random.default_rng(seed)
    ops, det = [], []
    # ---- trunk: narrow chest, level back, tucked-up waist
    ops += [("add", Ellipsoid((0, -2.2, g + 10.4), (1.85, 3.0, 2.45), rot_matrix(-8, 0, 0)), 0.0),
            ("add", Ellipsoid((0, -3.3, g + 9.0), (1.3, 1.6, 1.6)), 0.8),  # brisket
            ("add", Ellipsoid((0, -4.1, g + 10.2), (1.25, 1.0, 1.35)), 0.7),  # point of the chest
            ("add", Ellipsoid((0, 0.6, g + 10.6), (1.55, 2.1, 1.75), rot_matrix(6, 0, 0)), 0.9),  # rear ribs
            ("add", Ellipsoid((0, 2.5, g + 10.4), (1.25, 1.6, 1.3)), 0.9),  # tucked waist
            ("add", Ellipsoid((0, 4.2, g + 10.3), (1.5, 1.7, 1.6)), 0.8)]  # croup
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 1.3, -2.8, g + 11.4), (0.75, 1.6, 2.2), rot_matrix(-20, 0, 0)), 0.7))  # shoulder blade
        ops.append(("add", Ellipsoid((sx * 1.15, 4.2, g + 8.8), (0.75, 1.6, 1.9), rot_matrix(20, 0, 0)), 0.8))  # thigh
    # ---- neck: thick and muscular, forward and down from the hump to the nape
    hc, hR = S["head_c"], S["head_R"]
    nape = hc + hR @ np.array([0, 1.4, 0.0])
    root = np.array([0, -3.4, g + 11.8])
    ops += bezier_tube_ops(root, lerp(root, nape, 0.5) + np.array([0, 0, 0.6]), nape, 1.65, 1.15, n=7, k=0.7)
    ops.append(("add", Ellipsoid(lerp(root, nape, 0.45) + np.array([0, 0, -1.0]), (1.15, 1.2, 1.2)), 0.8))  # throat
        # ---- legs
    for key in ("rf", "lf"):
        ops += foreleg_ops(S[key])
    for key in ("lh", "rh"):
        ops += hindleg_ops(S[key])
    for key in ("lh", "rh"):  # hamstring mass behind each short thigh
        hp, st = np.asarray(S[key][0], float), np.asarray(S[key][1], float)
        sx = math.copysign(1.0, hp[0])
        ops.append(("add", Ellipsoid(lerp(hp, st, 0.4) + np.array([sx * 0.1, 0.7, -0.1]), (0.65, 0.7, 1.6),
                                     rot_matrix(-30, 0, 0)), 0.55))
    for key in ("rf", "lf"):  # heavy triceps
        sh, el = np.asarray(S[key][0], float), np.asarray(S[key][1], float)
        sx = math.copysign(1.0, sh[0])
        ops.append(("add", Ellipsoid(lerp(sh, el, 0.35) + np.array([sx * 0.3, 0.45, 0.0]), (0.6, 0.9, 1.5),
                                     rot_matrix(-12, 0, 0)), 0.55))
    for key, front, side in (("rf", True, -1), ("lf", True, 1), ("lh", False, 1), ("rh", False, -1)):
        foot = np.array(S[key][-1], float)
        if key == "lf":  # lifted, dangling
            c = np.array([foot[0], foot[1] - 0.2, foot[2] - 0.5])
        else:
            c = np.array([foot[0], foot[1] - 0.2, g - 0.1])
        b, d = paw_ops(c, _n((0.1 * np.sign(foot[0]), -1.0, 0.0)), (0, 0, 1), s=0.88, front=front, side=side)
        ops += b
        det += d
    # ---- nine tails fanned up behind like a crown of flames
    tips = []
    root_t = np.array([0, 5.7, g + 10.1])
    tail = [(0, 5.7, g + 10.1), (0, 7.4, g + 12.6), (0, 8.6, g + 15.4), (0, 8.6, g + 17.6)]  # the centre tail (fur region)
    for j in range(9):
        a_ = math.radians(-80 + 20 * j)  # fan angle from vertical
        d = _n(np.array([math.sin(a_), 0.35 + 0.45 * abs(math.sin(a_)) + 0.15 * (j % 2), math.cos(a_)]))
        p1 = root_t + d * 3.0 + np.array([0, 0.8, 0])
        p2 = root_t + d * 6.6 + np.array([0, 1.2, 0.6])
        ops += bezier_tube_ops(root_t + np.array([0, 0, 0]), root_t + d * 1.4 + np.array([0, 0.6, -0.4]), p1, 0.75, 1.05, n=6, k=0.3)
        ops += bezier_tube_ops(p1, (p1 + p2) / 2 + np.array([0, 0.3, 0.2]), p2, 1.05, 0.95, n=6, k=0.3)
        ops.append(("add", Ellipsoid(p2 + d * 0.4, (0.95, 0.95, 1.3)), 0.4))  # swollen pale tip
        tips.append((p2 + d * 0.8, d))
    # ---- head: short, deep blunt muzzle, broad skull with a sagittal crest and jaw muscles
    hb, hd, info = head_ops(hc, hR, s=0.9, w=0.82, mh=0.8, jaw_open=18.0, stretch=0.28)
    ops += hb
    det += hd
    P = lambda q: hc + hR @ np.asarray(q, float)  # noqa: E731
    ops.append(("add", Ellipsoid(P((0, 0.3, 1.25)), (0.3, 1.3, 0.4), hR), 0.5))  # sagittal crest
    f = field_from_ops(ops, h, pad=4.0)
    # ---- fur: short and close, a bristly mane up the neck crest and down the back
    Jn = {k: [np.asarray(p, float) for p in S[k]] for k in ("rf", "lf", "lh", "rh")}
    LF = [(lerp(Jn[k][1], Jn[k][2], 0.5), Jn[k][3], 1.0) for k in Jn]
    mane = [(nape + np.array([0, 0, 0.9]), np.array([0, -2.6, g + 12.9]), 0.7),
            (np.array([0, -2.6, g + 12.9]), np.array([0, 3.0, g + 11.9]), 0.55)]
    regions = [
        LockFur([(info["muzzle0"], info["muzzle1"], 1.1)], hR @ np.array([0, 1.0, 0.3]), 0.18, 0.3, 0.025, seed),
        LockFur([(hc, info["skull"], 1.7), (info["brow"], info["muzzle0"], 1.0)], hR @ np.array([0, 1.0, 0.2]),
                0.22, 0.4, 0.05, seed + 1),
        LockFur([(root, nape, 2.0)], (0, 0.8, -0.6), 0.3, 0.7, 0.1, seed + 2),  # neck
        LockFur(mane, (0, 0.35, 0.94), 0.3, 1.0, config.fdm_pick(0.22, 0.12), seed + 3),  # mane: up
        LockFur(LF, (0, 0.15, -1.0), 0.2, 0.34, 0.03, seed + 4),  # lower legs: close
        LockFur([(np.asarray(tail[2]), np.asarray(tail[3]), 1.2)], (0.05, 0.1, -1.0), 0.3, 1.2, 0.18, seed + 5),  # tuft
    ]
    body_fur = LockFur([], (0, 0.95, -0.3), 0.3, 0.6, 0.07, seed + 6)
    quiet = [(info["muzzle1"], info["nose"], 0.65), (info["jaw0"], info["jaw1"], 0.65)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=0.8)
    # mane: a ridge of erect locks, raised along the crest of the neck and back (after the fur pass)
    mops = []
    for (a, b, _r) in mane:
        for t in np.linspace(0, 1, 9)[:-1]:
            p = lerp(a, b, t + rng.uniform(-0.03, 0.03))
            top = first_hit(f, p + np.array([0, 0, 2.5]), np.array([0, 0, -1.0]), t_max=5.0)
            if top is None:
                continue
            for sx in (-0.25, 0.25):
                q0 = top + np.array([sx, 0, -0.15])
                tip = q0 + np.array([sx * 0.5, rng.uniform(0.2, 0.5), config.fdm_pick(0.85, 0.7)])
                mops.append(("add", Cone(q0, tip, config.r_feature(0.32), config.r_feature(0.16)), 0.12))
    for op, p, k in mops:
        f.apply(p, op, k)
    # ---- spotted coat: shallow round dimples over neck, flanks, haunches and upper legs
    n_spots, rs, dep = (0, 0.36, 0.13) if config.FDM else (0, 0.3, 0.1)
    spine = [np.array([0, -4.0, g + 12.6]), np.array([0, 0.0, g + 12.0]), np.array([0, 4.8, g + 10.3])]
    placed = []
    tries = 0
    while len(placed) < n_spots and tries < 2000:
        tries += 1
        sxx = rng.choice((-1.0, 1.0))
        u = rng.uniform(0, 1)
        c = lerp(spine[0], spine[1], u * 2) if u < 0.5 else lerp(spine[1], spine[2], u * 2 - 1)
        el = rng.uniform(-70, 55)  # angle above/below horizontal
        d = _n((sxx * math.cos(math.radians(el)), rng.uniform(-0.35, 0.35), math.sin(math.radians(el))))
        p = first_hit(f, c + d * 0.5, d, t_max=5.0)
        if p is None or p[2] < g + 5.5:
            continue
        if any(np.linalg.norm(p - q) < rs * 2.4 for q in placed):
            continue
        placed.append(p)
        f.sub(Sphere(p + d * (rs - dep), rs), k=0.05)
    for op, p, k in det:
        f.apply(p, op, k)
    surface_details(f, info)
    # ---- ears last, so no fur lands on them
    for sx in (-1, 1):  # solid pointed fox ears (no cupped hollow, for print strength)
        Pe = lambda q: hc + hR @ np.asarray(q, float)  # noqa: E731
        b0, tip = Pe((sx * 0.95, 0.45, 1.0)), Pe((sx * 1.55, 0.2, 3.3))
        opening = hR @ _n((sx * 0.3, -1.0, 0.15))
        f.add(FlatCone(b0, tip, 0.8, config.r_feature(0.2), config.fdm_pick(0.9, 1.1), side=np.cross(opening, tip - b0), rr=0.25), k=0.25)
    from detailed.imp import _flame_ops
    from detailkit.sdf import Noise3
    for j in (1, 4, 7):  # foxfire on three of the tips
        p, d = tips[j]
        f.apply_ops(_flame_ops(p + d * 1.4, 0.85, rng, Noise3(0.4, seed + 10 + j)))
    # keep everything above the ground plane and inside the base
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    top = f.surface_point(np.array([0, -2.6, g + 12.6]), (0, 0, 1))  # top of the withers (saddle ridge)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- ground: sacred stone with shimenawa and shide, an offering cup
    from detailed.folk import Torus
    from detailkit.sdf import Box
    gops = []
    sc = np.array([-6.4, -5.0, H])
    gops.append(("add", Ellipsoid(sc + np.array([0, 0, 1.6]), (2.0, 1.7, 2.2)), 0.2))  # sacred stone
    for k_ in range(2):
        gops.append(("add", Torus(sc + np.array([0, 0, 1.9 + 0.35 * k_]), (0, 0, 1.0), 1.95, config.r_feature(0.32)), 0.04))  # twisted rope
    for a_ in (-50, 0, 50):  # zigzag shide
        d = np.array([math.sin(math.radians(a_)), -math.cos(math.radians(a_)), 0])
        q = sc + d * 2.0 + np.array([0, 0, 1.9])
        for z in range(3):
            gops.append(("add", Box(q + d * 0.1 - np.array([0, 0, 0.35 + 0.45 * z]) + np.cross(d, (0, 0, 1)) * 0.12 * (1 if z % 2 else -1),
                                     np.array([0.32, 0.26, 0.24]), 0.06, np.stack([np.cross(d, (0, 0, 1)), d, np.array([0, 0, 1.0])], 1)), 0.03))
    cup = np.array([-3.6, -8.2, H])
    gops.append(("add", Cone(cup + np.array([0, 0, 0.1]), cup + np.array([0, 0, 0.9]), 0.6, 0.85), 0.05))
    gops.append(("sub", Ellipsoid(cup + np.array([0, 0, 1.0]), (0.45, 0.45, 0.3)), 0.05))
    for c, r in (((-6.8, 6.6), 0.55), ((-8.4, -2.4), 0.45), ((2.6, 9.6), 0.5), ((0.4, -10.4), 0.42)):
        gops.append(("add", Ellipsoid((c[0], c[1], H + 0.1), (r * 1.2, r, r * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))), 0.12))
    for cx, cy in ((-8.2, 2.4), (6.6, -8.0), (-3.6, 9.4)):
        for _ in range(8):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.8)
            p0 = np.array([cx + r * math.cos(a), cy + r * math.sin(a), H - 0.2])
            lean = rng.uniform(25, 55)
            ln = rng.uniform(1.0, 1.8)
            d = np.array([math.cos(a) * math.sin(math.radians(lean)), math.sin(a) * math.sin(math.radians(lean)),
                          math.cos(math.radians(lean))])
            mid = p0 + np.array([0, 0, ln * 0.5]) + d * ln * 0.2
            gops += bezier_tube_ops(p0, mid, p0 + d * ln, config.r_feature(0.3), config.r_feature(0.2), n=4, k=0.05)
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_body


def measure_height(m):
    """Top of the withers above the base top (tails excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)
