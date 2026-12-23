"""Gashadokuro, Large, 50 mm base: the "starving skeleton" of Japanese folklore, a towering skeleton made
from the gathered bones of those who died unburied, rattling as it hunts at night. It heaves itself up
waist-deep out of a field of broken earth. One huge bony hand is braced on the ground, the other
reaches up and forward to grab, and its skull is thrust forward with its jaw hanging open.

Built from the parts kit (`parts.skull_ops` at x3 scale with the jaw dropped, `parts.rib_ops`,
`parts.bone_ops`) and the Skeleton Mage's bony hands (`skeleton_mage._bone_hand`):
- Spine: a column of knobbed vertebrae curving up out of the ground and bowing forward.
- Ribcage: eight pairs of curved ribs and a sternum, with a collarbone and scapulae.
- Arms: a humerus, a radius and ulna pair, and a huge clawing bone hand on each side.
- Skull: a giant skull with deep sockets and a hanging lower jaw, tilted toward the viewer.

Base (earth): cracked, heaved-up clods of earth around the emerging spine, half-buried smaller skulls
and long bones, a broken grave marker, and a few reeds.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.magma_mephit import crust_fn
from detailed.parts import bone_ops, rib_ops, skull_ops
from detailed.skeleton_mage import _bone_hand
from detailed.undead import Tube, spline

META = {"name": "Gashadokuro", "diam": 50.0, "size": "L", "height": 30.0, "color": (206, 198, 176)}
TAGS = {"category": "monster", "race": "gashadokuro", "creature_type": "undead", "role": "brute",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["giant skeleton", "skull", "ribcage", "bone hands", "emerging from earth"],
        "pose": "rising from the earth, reaching"}
HEAD_TOP = None


def build(seed=1810):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.11)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    ops = []
    # spine: up out of the ground, bowing forward
    sp = spline([np.array(p, float) for p in ((0, 6.0, H - 1.0), (0, 5.6, H + 6.0), (0, 4.0, H + 13.0), (0, 1.0, H + 18.0), (0, -2.0, H + 20.5))], 6)
    for i, q in enumerate(sp):
        ops.append(("add", Ellipsoid(q, (1.0, 0.9, 0.55)), 0.15))  # vertebral bodies
        if i % 2 == 0:
            ops.append(("add", Cone(q, q + np.array([0, 1.3, 0.2]), 0.45, rf(0.3)), 0.1))  # spinous processes
    ops.append(("add", Tube(sp, [0.6] * len(sp)), 0.2))
    # ribcage, sternum, clavicles, scapulae
    top = sp[int(len(sp) * 0.78)]
    for j in range(8):
        q = sp[int(len(sp) * (0.38 + 0.055 * j))]
        r = 3.8 + 0.6 * math.sin(math.pi * j / 7)
        for sx in (-1, 1):
            Rr = rot_matrix(-15 + 4 * j, 0, 0) @ rot_matrix(0, 0, 90 if sx > 0 else -90)
            ops += rib_ops(q + np.array([0, -r * 0.55, -0.4 * j * 0.2]), rot_matrix(-10, 0, 0), r * 0.75,
                           math.pi * 0.5 if sx > 0 else math.pi * 0.5, math.pi * (0.5 - 0.95) if sx > 0 else math.pi * (0.5 + 0.95), r=0.5, n=10)
    st0, st1 = top + np.array([0, -4.4, -1.0]), top + np.array([0, -3.4, -7.0])
    ops.append(("add", Cone(st0, st1, 0.7, 0.5), 0.2))  # sternum
    sh = {}
    for sx in (-1, 1):
        sh[sx] = top + np.array([sx * 5.2, -1.2, 0.4])
        ops.append(("add", Cone(top + np.array([0, -3.8, -0.4]), sh[sx], 0.55, 0.5), 0.15))  # clavicle
        ops.append(("add", Ellipsoid(top + np.array([sx * 3.0, 1.2, -1.6]), (1.6, 0.4, 2.2), rot_matrix(0, 0, sx * 20)), 0.2))  # scapula
        ops.append(("add", Sphere(sh[sx], 1.0), 0.2))
    # arms: left braced on the ground, right reaching up and forward
    arms = {1: (np.array([9.0, -6.0, H + 7.6]), np.array([10.6, -11.0, H + 2.6])),
            -1: (np.array([-8.4, -6.0, H + 14.0]), np.array([-7.0, -14.0, H + 18.0]))}
    hands = []
    for sx, (el, wr) in arms.items():
        ops += bone_ops(sh[sx], el, r=0.75, knob=1.25)  # humerus
        for o in (-0.45, 0.45):
            off = np.array([0, 0, o]) if sx > 0 else np.array([o, 0, 0])
            ops += bone_ops(el + off, wr + off, r=0.45, knob=0.8)  # radius and ulna
        hands.append((sx, el, wr))
    # skull, thrust forward, jaw hanging
    sc = sp[-1] + np.array([0, -3.4, 2.6])
    ops += skull_ops(sc, yaw=0.0, pitch=18.0, scale=1.6, jaw=True)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 32.0), h)
    f.apply_ops(ops)
    for sx, el, wr in hands:
        fwd = _n(wr - el)
        palm = np.array([0, 0, -1.0]) if sx > 0 else np.array([0, -0.4, 1.0])
        _bone_hand(f, wr, fwd, palm, rf, spread=26.0, curl=20.0 if sx > 0 else 45.0, s=2.2)
    # heaved earth around the spine (part of the figure so the bones fuse to it)
    cn = crust_fn(seed, amp=0.3, crack=0.12, cell=1.2)
    for _ in range(10):
        a = rng.uniform(0, 2 * math.pi)
        r = rng.uniform(2.0, 6.0)
        c = np.array([math.cos(a) * r, 6.0 + math.sin(a) * r, H + 0.4])
        sz = rng.uniform(1.4, 2.4)
        f.add(Displace(Ellipsoid(c, (sz, sz * 0.8, sz * 0.6), rot_matrix(rng.uniform(-20, 20), rng.uniform(-20, 20), 0)), cn, 0.35), k=0.4)
    f.add(Displace(Ellipsoid(np.array([10.6, -11.0, H + 0.3]), (3.0, 2.6, 0.9)), cn, 0.3), k=0.4)  # clods under the braced hand
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(sc[2] + 3.2 - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    # ---- half-buried small skulls and bones, a broken grave marker, reeds
    gops = []
    for (x, y, yaw) in ((-12.0, 8.0, 40), (14.0, 6.0, -60), (-4.0, -18.0, 10)):
        gops += skull_ops(np.array([x, y, H + 0.6]), yaw=yaw, pitch=-10.0, scale=0.5)
    for (a, b) in (((-16.0, -4.0), (-11.0, -8.0)), ((6.0, 15.0), (11.0, 17.0)), ((15.0, -4.0), (18.0, 2.0))):
        gops += bone_ops(np.array([a[0], a[1], H + 0.4]), np.array([b[0], b[1], H + 0.4]), r=0.45, knob=0.8)
    gm = np.array([-16.0, 13.0, H])
    M = rot_matrix(-12, 8, 30)
    gops.append(("add", Box(gm + M @ np.array([0, 0, 3.0]), np.array([1.2, 0.6, 3.0]), 0.15, M), 0.05))  # wooden grave marker
    gops.append(("sub", Box(gm + M @ np.array([0.6, 0, 6.2]), np.array([1.4, 0.8, 0.8]), 0.0, rot_matrix(-12, 30, 30)), 0.05))  # broken top
    for j in range(6):
        b = np.array([17.0 + rng.uniform(-1, 1), -10.0 + rng.uniform(-1, 1), H - 0.2])
        gops.append(("add", Cone(b, b + np.array([rng.uniform(-0.6, 0.6), 0, rng.uniform(4.0, 6.0)]), 0.35, rf(0.26)), 0.04))  # reeds
    gf = field_from_ops(gops, config.vox(0.11), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    Xg, Yg, _ = gf.grid()
    gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + gf.to_manifold() + m


def measure_height(m):
    """Top of the skull above the base top."""
    return HEAD_TOP
