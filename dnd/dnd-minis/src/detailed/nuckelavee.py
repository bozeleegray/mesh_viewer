"""Nuckelavee, Large, 50 mm base: the skinless sea-demon of Orkney folklore coming up out of the surf
onto a shingle beach, a horse and rider grown into one body: a gaunt, flayed horse with a single great
red eye, and fused onto its back a huge-headed rider torso with no legs of its own, its arms so long the
knuckles trail on the ground, its oversized head lolling on a neck too weak to hold it.

Horse on the Horse kit (`horse.horse_ops`, as for the Nightmare), flayed: ribs and hip bones, raised
muscle bands (long strands along the neck, barrel and haunches) and veins in place of a hide; a single
huge eye in the middle of the forehead (the two kit eyes buried); a gaping mouth; a ragged mane of kelp
strands. Rider on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`) without legs: the trunk
grows out of the horse's withers, flayed with muscle bands, long dangling arms (arm_mul 1.9) ending in
clawed hands (`ghoul._hand`) on the stones, and an oversized round head lolling to one side with a wide
lipless mouth and sunken eyes.

Base (rocky): a shingle beach: a surf line of breaking foam, rounded pebbles, and a tangle of kelp.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Noise3, OpList, Sphere, field_from_ops
from detailed.canine import _n
from detailed.ghoul import _hand
from detailed.horse import horse_ops
from detailed.human import arm_ops, solve_pose, torso_ops
from detailed.undead import Tube

META = {"name": "Nuckelavee", "diam": 50.0, "size": "L", "height": 40.0, "color": (150, 80, 76)}
TAGS = {"category": "monster", "race": "nuckelavee", "creature_type": "fiend", "role": "brute",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["skinless", "one eye", "fused rider", "long arms", "kelp mane"], "pose": "stalking out of the surf"}
HEAD_TOP = None


def _strands(ops, a, b, n, r, rng, spread):
    """Raised muscle strands from around a to around b."""
    d = _n(b - a)
    u = _n(np.cross(d, (0, 0, 1.0)) if abs(d[2]) < 0.9 else np.cross(d, (1.0, 0, 0)))
    v = np.cross(d, u)
    for i in range(n):
        ang = 2 * math.pi * i / n + rng.uniform(-0.2, 0.2)
        o = (u * math.cos(ang) + v * math.sin(ang)) * spread
        ops.append(("add", Cone(a + o, b + o * 0.8, r, r * 0.8), 0.3))


def build(seed=2207):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.13)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    s = 1.3
    y0 = 2.6
    ops, info = horse_ops(H, raise_fore=-1, head_pitch=70.0, neck_up=0.8, s=s, y0=y0)
    for j in range(6):  # ribs
        y = y0 + (-3.0 + 1.4 * j) * s
        for sx in (-1, 1):
            ops.append(("add", Cone(np.array([sx * 4.0 * s, y, H + 17.0 * s]), np.array([sx * 3.85 * s, y + 0.9 * s, H + 12.6 * s]), 0.6, 0.45), 0.6))
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(np.array([sx * 3.3 * s, y0 + 4.8 * s, H + 18.4 * s]), np.array([0.9, 1.3, 0.7]) * s), 0.8))
        # muscle strands along the barrel and haunch
        _strands(ops, np.array([sx * 3.6 * s, y0 - 3.4 * s, H + 15.4 * s]), np.array([sx * 3.6 * s, y0 + 4.0 * s, H + 15.6 * s]), 3, 0.55, rng, 1.6)
    crest = info["crest"]
    _strands(ops, crest[0], crest[-1], 4, 0.6, rng, 1.0)  # neck muscle
    # rider torso fused at the withers
    wz = H + 20.0 * s
    pel = np.array([0.0, y0 - 2.6 * s, wz])
    rs = 1.25
    pose = {"scale": rs, "pelvis": tuple(pel), "pelvis_rot": (-10, 0, 0), "chest_rot": (-8, 0, 6),
            "head_rot": (10, 0, -26), "span_mul": 1.05, "head_scale": 1.7, "arm_mul": 1.9,
            "ankle": {-1: (-2.0, pel[1], wz - 2.0), 1: (2.0, pel[1], wz - 2.0)},
            "hand": {-1: (-10.0, pel[1] - 9.0, H + 1.4), 1: (10.0, pel[1] - 6.0, H + 1.4)},
            "elbow_pole": {-1: (-1.0, 0.4, 0.4), 1: (1.0, 0.4, 0.4)}}
    J = solve_pose(pose)
    ops += torso_ops(J, belly=-0.4, chest_mul=1.0)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.85, bare_forearm=True)
        _strands(ops, J[("sh", sx)], J[("elbow", sx)], 3, 0.4, rng, 0.8)
        _strands(ops, J[("elbow", sx)], J[("wrist", sx)], 3, 0.35, rng, 0.6)
    ops.append(("add", Ellipsoid(pel - np.array([0, 0, 1.2]), np.array([3.0, 3.4, 2.0])), 1.0))  # fusion mass
    f = field_from_ops(ops, h, pad=6.0)
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.6
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    n1 = Noise3(0.8, seed)
    f.d[band] = (f.d[band] + 0.08 * np.abs(n1(Xb, Yb, Zb))).astype(np.float32)  # raw, stringy flesh
    # veins over the body
    for _ in range(14):
        c0 = np.array([0, y0, H + 15.0 * s]) if rng.random() < 0.6 else J["chest"]
        d = _n(rng.normal(size=3))
        tp = f.surface_point(c0, d, t_max=12.0)
        if tp is None:
            continue
        t2 = _n(np.cross(d, rng.normal(size=3)))
        pts = [tp + t2 * (k * 1.2) + d * 0.05 for k in range(-2, 3)]
        f.add(Tube(pts, [rf(0.3)] * 5), k=0.1)
    # horse head: single great eye, gaping mouth
    poll = info["poll"]
    for e in info["eyes"]:
        f.add(Sphere(e, 0.9), k=0.4)  # bury the paired eyes
    fh = _n(info["eyes"][0] + info["eyes"][1] - 2 * poll)
    eye = (info["eyes"][0] + info["eyes"][1]) / 2 + fh * 0.6 + np.array([0, 0, 0.9])
    f.add(Sphere(eye, 1.4), k=0.3)  # socket mound
    f.sub(Sphere(eye + fh * 0.9, 1.0), k=0.1)
    f.add(Sphere(eye + fh * 0.55, 0.95), k=0.05)  # the great eye
    # rider head: oversized, lolling, wide lipless mouth, sunken eyes
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    f.add(Ellipsoid(P((0, 0, 0)), np.array([2.1, 2.2, 2.2]) * hs, Rh), k=0.4)
    f.add(Cone(J["neck"], P((0, 0.4, -1.6)), 0.9, 1.0), k=0.4)  # thin neck
    f.sub(Ellipsoid(P((0, -2.0, -0.9)), np.array([1.4, 0.55, 0.35]) * hs, Rh), k=0.08)  # wide mouth
    for x in np.linspace(-1.0, 1.0, 7):
        f.add(Cone(P((x, -1.9, -0.6)), P((x, -1.95, -0.95)), rf(0.32), rf(0.24)), k=0.03)  # teeth
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.75, -1.9, 0.5)), 0.42 * hs), k=0.1)
        f.add(Sphere(P((sx * 0.75, -1.7, 0.5)), 0.22 * hs), k=0.03)
    # clawed hands on the stones
    for sx in (-1, 1):
        ho = OpList()
        _hand(ho, J[("wrist", sx)], _n(J[("hand", sx)] - J[("elbow", sx)]) + np.array([0, -0.5, -0.4]), np.array([0, 0, -1.0]), s=1.8, spread=26.0, curl=30.0, talon=1.4)
        for op, q, k in ho.ops:
            f.apply(q, op, k)
    # kelp mane and tail
    for i, c in enumerate(crest):
        for sx in (-0.5, 0.5):
            pts = [c + np.array([sx, 0, 0.2]), c + np.array([sx * 3, 1.4, -1.6]), c + np.array([sx * 4.6, 2.0, -4.2])]
            f.add(Tube(pts, [0.6, 0.5, rf(0.36)]), k=0.2)
    tr = info["tail_root"]
    for j in range(4):
        pts = [tr, tr + np.array([(j - 1.5) * 0.8, 2.4, -1.0]), tr + np.array([(j - 1.5) * 1.4, 3.4, -5.0]), tr + np.array([(j - 1.5) * 1.6, 3.0, -9.0])]
        f.add(Tube(pts, [0.9, 0.7, 0.55, rf(0.4)]), k=0.25)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(P((0, 0, 2.2))[2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # shingle beach: surf foam line, pebbles, kelp
    gops = []
    foam = Noise3(0.5, seed + 9)
    for j in range(5):
        x = -18.0 + 9.0 * j
        gops.append(("add", Displace(Ellipsoid((x, 18.0 - abs(x) * 0.25, H + 0.3), (5.6, 2.4, 0.9)), lambda X, Y, Z: 0.25 * foam(X, Y, Z), 0.3), 0.8))
    for _ in range(28):
        a = rng.uniform(0, 2 * math.pi)
        rr = rng.uniform(4, 21)
        c = (rr * math.cos(a), rr * math.sin(a))
        r = rng.uniform(0.5, 1.2)
        gops.append(("add", Ellipsoid((c[0], c[1], H + 0.15), (r * 1.3, r, r * 0.6)), 0.2))
    for j in range(3):
        b = np.array([-14.0 + 2.0 * j, -12.0, H + 0.3])
        gops.append(("add", Tube([b, b + np.array([2.0, -1.0, 0.1]), b + np.array([3.2, 1.0, 0.1]), b + np.array([5.0, 0.4, 0.1])], [0.5, 0.45, 0.4, 0.35]), 0.1))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the rider's head above the base top."""
    return HEAD_TOP
