"""Gelatinous Cube (new monster), Large, 50 mm base. A ten-foot cube of transparent jelly sliding
down a dungeon corridor; on a solid print the transparency is told by what it has swallowed, which
shows where it breaks the faces.

Body: a cube about 38 mm on a side with softly rounded edges, its faces bowed slightly outward by
its own weight and its lower edges slumped into a wide meniscus skirt that spreads onto the floor;
a low, wobbling surface with horizontal ripple bands rolling down the faces, low blisters of
trapped air under the skin and a few burst craters on the top.

Engulfed (each half sunk in the jelly, the jelly drawn up round it in a meniscus): a human skull
breaking the front face, its lower half still under; a longsword driven in point first from the
top, guard, grip and pommel standing clear; a goblin's round plank shield breaking the left face;
a femur and two ribs poking out of the right face; coins stuck to the top and front. Slime drips
run from the top edges down the faces and end in hanging drops.

Base: flagstone (a dungeon corridor), a slime puddle spreading ahead of the cube with a dissolving
boot in it, a trail of slime behind, scattered coins. Engraved HP 84 (SRD 5.1 Gelatinous Cube).

Conventions: millimetres, Z up, the cube advances toward -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.arms import longsword
from detailed.canine import _n
from detailed.goblin_boss import shield_ops
from detailed.imp import _Cyl
from detailed.parts import bone_ops, rib_ops, skull_ops

META = {"name": "Gelatinous Cube", "diam": 50.0, "size": "L", "height": 38.0, "color": (150, 178, 160)}
TAGS = {"category": "monster", "race": "gelatinous cube", "creature_type": "ooze", "role": "monster",
        "weapons": ["sword"], "gear": ["skull", "shield", "femur", "ribs", "coins", "boot"], "armor": "none",
        "features": ["engulfed items", "drips", "bubbles", "slime puddle"], "pose": "sliding"}
HALF = 16.5  # half side of the cube
TOP = None


class Ripple:
    """Horizontal ripple bands: a low sine in z added to the distance (waves rolling down the faces)."""

    def __init__(self, amp, lam, seed):
        self.amp, self.lam = amp, lam
        self.n = Noise3(4.0, seed)

    def __call__(self, X, Y, Z):
        return self.amp * np.sin(2 * math.pi * Z / self.lam + 1.4 * np.sin(X * 0.21) + 1.2 * np.cos(Y * 0.19)) + 0.3 * self.n(X, Y, Z)


def build(seed=84):
    global TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.15)
    a = HALF
    zc = H + a + 0.4
    # ---- jelly body: rounded cube, faces bowed out, slumped skirt onto the floor
    body = [("add", Box((0, 0, zc), (a, a, a), 4.2), 0.0)]
    for d in ((1, 0), (-1, 0), (0, 1), (0, -1)):  # faces bowed outward, most at mid-height and below
        body.append(("add", Ellipsoid((d[0] * (a - 6.0), d[1] * (a - 6.0), zc - 3.0),
                                      (6.6 if d[0] else a - 3.5, 6.6 if d[1] else a - 3.5, a - 4.5)), 2.5))
    body.append(("add", Ellipsoid((0, 0, H + 0.3), (a + 3.4, a + 3.4, 2.6)), 3.2))  # meniscus skirt
    ops = body
    ax = _n((0.35, 0.25, 1.0))
    tip = np.array([4.5, 2.5, zc + a - 13.0])
    ops.append(("add", Sphere(tip + ax * 23.0, 0.3), 0.0))  # inside the grip: extends the grid over the hilt
    f = field_from_ops(ops, h, pad=4.0)
    rip = Ripple(config.fdm_pick(0.09, 0.13), 7.0, seed)
    X, Y, Z = f.grid()
    f.d = (f.d + rip(X, Y, Z) * np.clip((Z - H - 1.0) / 3.0, 0.0, 1.0)).astype(np.float32)
    # blisters (low domes still under a skin) and burst craters with rolled rims on the top
    rng = np.random.default_rng(seed)
    for _ in range(10):
        face = rng.integers(0, 5)
        u, v = rng.uniform(-a + 5, a - 5, 2)
        if face == 4:
            c = np.array([u, v, zc + a])
        else:
            nrm = [(1, 0), (-1, 0), (0, 1), (0, -1)][face]
            c = np.array([nrm[0] * a + (u if not nrm[0] else 0), nrm[1] * a + (u if not nrm[1] else 0), zc + v * 0.8])
        p = f.surface_point(c - _n(c - (0, 0, zc)) * 4.0, _n(c - (0, 0, zc)), t_max=10.0)
        if p is None:
            continue
        nn = _n(p - (0, 0, zc))
        r = rng.uniform(0.6, 1.3)
        f.add(Sphere(p - nn * r * 0.7, r), k=0.5)
    for (x, y) in ((-6.0, 7.0), (8.5, -4.0), (2.0, 11.5)):
        p = f.surface_point((x, y, zc), (0, 0, 1), t_max=a + 6)
        if p is not None:
            f.add(Cone(p + (0, 0, -0.4), p + (0, 0, 0.35), 1.1), k=0.3)  # rim
            f.sub(Sphere(p + (0, 0, 0.35), 0.75), k=0.15)  # crater
    # ---- engulfed things, each half out of the jelly
    for op, prim, k in skull_ops((-3.5, -a - 0.6, zc - 6.5), yaw=15.0, pitch=-8.0, roll=-10.0, scale=1.7, jaw=True, decay_seed=seed):
        f.apply(prim, op, k)
    # meniscus round the skull
    f.add(Ellipsoid((-3.5, -a - 0.4, zc - 7.8), (3.9, 1.2, 3.4)), k=0.8)
    # longsword driven in point first from the top, hilt clear
    longsword(f, tip, ax, (1.0, -0.6, 0.0), blade=21.0, grip=3.6)
    p = f.surface_point(tip + ax * 13.0 + (0, 0, 6.0), (0, 0, -1), t_max=12.0)
    if p is not None:
        f.add(Ellipsoid(p + (0, 0, -0.2), (1.8, 1.8, 0.8)), k=0.6)  # jelly drawn up round the blade
    # goblin's round shield breaking the left face
    sops, _M, _t = shield_ops((a + 1.0, 3.0, zc - 2.0), (1.0, -0.15, 0.25), (0, 0, 1), R=2.9)
    for op, prim, k in sops:
        f.apply(prim, op, k)
    # femur and two ribs out of the right face
    for op, prim, k in bone_ops((-a + 3.0, 6.0, zc - 9.0), (-a - 4.0, 2.0, zc - 5.5), r=0.75, knob=1.1):
        f.apply(prim, op, k)
    for i, z in enumerate((zc + 3.0, zc + 5.2)):
        for op, prim, k in rib_ops((-a - 0.5, -6.0 + i * 0.6, z), rot_matrix(90, 0, 90), 4.0, 0.2, 2.1, r=0.45):
            f.apply(prim, op, k)
    # coins stuck to the top and the front face
    ct = config.fdm_pick(0.3, 0.38)
    for (x, y) in ((-10.0, -6.0), (-8.6, -8.4), (11.0, 9.0), (-3.0, 12.5)):
        p = f.surface_point((x, y, zc), (0, 0, 1), t_max=a + 6)
        if p is not None:
            f.add(_Cyl(p + (0, 0, ct * 0.4), _n((0.15, 0.1, 1.0)), 0.95, ct, 0.06), k=0.04)
    for (x, z) in ((9.0, zc - 9.0), (11.2, zc + 4.0)):
        p = f.surface_point((x, 0, z), (0, -1, 0), t_max=a + 6)
        if p is not None:
            f.add(_Cyl(p + (0, -ct * 0.4, 0), _n((0.1, -1.0, 0.2)), 0.95, ct, 0.06), k=0.04)
    # drips from the top edges down the faces, ending in hanging drops
    rd = config.r_haft(0.45)
    for (x, y, nx, ny, L) in ((-12.0, -a, 0, -1, 14.0), (5.0, -a, 0, -1, 9.0), (a, -9.0, 1, 0, 16.0),
                              (a, 12.0, 1, 0, 7.0), (-a, -12.0, -1, 0, 11.0), (-4.0, a, 0, 1, 13.0)):
        pts = []
        for z in np.linspace(zc + a - 2.5, zc + a - 2.5 - L, 9):
            o = np.array([x - nx * 6.0, y - ny * 6.0, z])
            q = f.surface_point(o, (nx, ny, 0), t_max=12.0)
            if q is not None:
                pts.append(q)
        for q0, q1 in zip(pts[:-1], pts[1:]):
            f.add(Cone(q0, q1, rd), k=0.25)
        if pts:
            f.add(Sphere(pts[-1] + np.array([nx, ny, 0]) * 0.35 + (0, 0, -0.5), 0.85), k=0.35)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point((0, 0, zc), (0, 0, 1), t_max=a + 6)
    TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- floor: slime puddle ahead with a dissolving boot, a trail behind, coins
    T = H + 0.1
    gops = [("add", Ellipsoid((2.0, -a - 2.6, T), (8.0, 3.2, 0.5)), 0.0),
            ("add", Ellipsoid((-7.0, -a - 3.0, T), (2.8, 2.2, 0.45)), 1.0),
            ("add", Ellipsoid((0.0, a + 2.4, T), (11.0, 2.8, 0.45)), 0.0)]
    boot = np.array([6.5, -a - 3.2, T + 0.4])
    Rb = rot_matrix(0, 0, 25)
    gops += [("add", Box(boot + Rb @ np.array([0, -1.0, 0.4]), (1.25, 2.4, 0.7), 0.5, Rb), 0.2),  # foot
             ("add", Cone(boot + Rb @ np.array([0, 0.6, 0.8]), boot + Rb @ np.array([0.2, 1.6, 2.4]), 1.3, 1.2), 0.4),  # slumped shaft
             ("add", Box(boot + Rb @ np.array([0, -0.6, -0.15]), (1.35, 2.6, 0.22), 0.1, Rb), 0.1)]  # sole
    gops.append(("sub", Sphere(boot + Rb @ np.array([0.6, -1.8, 1.1]), 0.9), 0.2))  # dissolved toe
    ct = config.fdm_pick(0.3, 0.38)
    for (x, y) in ((-14.5, -16.0), (-12.8, -17.6), (15.5, 14.5), (17.0, -12.0)):
        gops.append(("add", _Cyl(np.array([x, y, T + ct]), np.array([0, 0, 1.0]), 0.95, ct, 0.06), 0.03))
    gf = field_from_ops(gops, config.vox(0.12), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the jelly above the base top (sword hilt excluded)."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)
