"""Swarm of Crawling Claws, Medium, 25 mm base: severed hands boiling out of a robbed grave.

Swarm: twelve hands. They scuttle on arched fingers down a heap of broken earth and up both faces of the headstone behind it. One
stands on the stone's crown on its wrist stump, fingers hooked at the viewer; one breaks out of the ground with a
dagger in its fist; one shins up the grave robber's shovel. Two have rotted down to the bones.
All come from one parametric hand (`hand`), in a crawling, clawing or gripping pose, left or right, fleshed or bare.

Base (earth): the leaning headstone with a carved winged skull, the heap, the shovel and a dropped purse of coins.

The hands are about twice the size true to scale, so that each finger prints. The scene is original.

Conventions: millimetres, Z up, the swarm comes toward -Y. In a hand's own frame the fingers point to -y and the back
of the hand to +z; the floor it crawls on is z = 0.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Displace, Ellipsoid, Field, Func, Local, Noise3, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Swarm of Crawling Claws", "diam": 25.0, "size": "M", "height": 25.5, "color": (150, 156, 138)}
TAGS = {"category": "monster", "race": "swarm of crawling claws", "creature_type": "undead", "role": "swarm",
        "weapons": ["claws", "dagger"], "gear": ["headstone", "shovel", "purse"], "armor": "none",
        "features": ["swarm", "severed hands", "wrist stumps", "exposed bone", "climbing"],
        "pose": "pouring out of a robbed grave and up its headstone"}
UP = np.array([0, 0, 1.0])

# finger: root x, root y, length factor
FINGERS = ((-1.32, -1.25, 0.9), (-0.45, -1.6, 1.06), (0.45, -1.55, 1.0), (1.3, -1.15, 0.8))


def place(at, heading, normal, s=1.0):
    """Frame of a hand standing at `at` on a surface with that normal, fingers pointing along heading."""
    z = _n(np.asarray(normal, float))
    h = np.asarray(heading, float)
    y = -_n(h - z * (h @ z))
    return Local(at, np.stack([np.cross(y, z), y, z], 1), s)


def hand(f, L, rng, pose="crawl", side=1, bare=False, ring=False):
    """One severed hand in the frame L. side: +1 has the thumb at +x, -1 at -x."""
    rf = config.r_feature
    s = L.s
    P = lambda x, y, z: L.p((side * x, y, z))  # noqa: E731
    grip = pose == "grip"
    zp = {"crawl": 2.05, "claw": 0.0, "grip": 0.0}[pose]  # height of the palm
    rw = 0.5 if bare else 0.62

    # ---- wrist and palm
    if bare:
        for x, y, _ in FINGERS:
            f.add(Tube([P(x, y, zp + 0.25), P(x * 0.8, 0.1, zp + 0.25), P(x * 0.55, 1.5, zp + 0.1)], [0.52 * s, 0.42 * s, 0.5 * s]), 0.1)
        f.add(L.ell((0, 0.2, zp - 0.1), (1.3, 1.6, 0.45)), 0.15)  # dried sinew holds the bones together
        f.add(L.ell((0, 1.75, zp), (1.0, 0.7, 0.62)), 0.2)
    else:
        f.add(L.ell((0, -0.1, zp), (1.75, 1.95, 0.85)), 0.2)
        f.add(L.ell((side * 1.0, 0.45, zp - 0.3), (0.85, 1.25, 0.75), rot_matrix(0, 0, side * 22)), 0.4)  # ball of the thumb
        f.add(Tube([P(0, 1.2, zp), P(0, 2.3, zp + 0.05), P(0, 3.5, zp + 0.25)], [1.1 * s, 0.95 * s, 1.12 * s]), 0.4)
        for x, y, _ in FINGERS:  # tendons fanning over the back
            f.add(Tube([P(x, y, zp + 0.52), P(x * 0.7, 0.1, zp + 0.78), P(x * 0.3, 1.7, zp + 0.72)], [0.34 * s, 0.24 * s, 0.24 * s]), 0.12)
        for a in np.arange(0, 6.2, 1.05) + rng.uniform(0, 1):  # torn cuff of skin
            c, d = math.cos(a), math.sin(a)
            f.add(Tube([P(0.75 * c, 3.1, zp + 0.2 + 0.75 * d), P(0.95 * c, 3.8 + rng.uniform(0, 0.55), zp + 0.25 + 0.95 * d)], [0.5 * s, rf(0.42)]), 0.15)
        f.sub(L.ell((0, 4.2, zp + 0.3), (0.72, 0.75, 0.72)), 0.1)
    for x, z, l in ((-0.42, 0.1, 4.9), (0.42, 0.35, 4.5)):  # the two bones of the forearm
        a, b = P(x, 1.8, zp + z * 0.5), P(x * 1.1, l - (0.8 if bare else 0), zp + z)
        f.add(Tube([a, b], [rf(0.38), rf(0.42)]), 0.06)
        f.add(Sphere(b, rf(0.5)), 0.08)

    # ---- fingers
    lift = rng.integers(0, 4) if pose == "crawl" else -1
    for i, (x, y, k) in enumerate(FINGERS):
        j = rng.uniform(-0.18, 0.18, 3)
        if grip:  # round a haft along x at y = -2.05, z = -1.25
            x *= 0.94
            Q = [P(x, y, 0.1), P(x, -3.0, 0.05), P(x, -3.45, -1.4), P(x, -2.35, -2.55), P(x, -1.3, -2.25)]
        elif pose == "claw":
            sp = 1.0 + 0.62 * k
            Q = [P(x, y, 0.1), P(x * sp, y - 2.1 * k, 0.75 + j[0]), P(x * sp * 1.18, y - 3.7 * k + j[1], -0.35), P(x * sp * 1.12, y - 4.2 * k, -1.9)]
        else:
            r = 1.0 + (0.25 if i in (0, 3) else 0.1)
            up = 1.15 if i == lift else 0.0
            Q = [P(x, y, zp + 0.15), P(x * r + j[0], y - 1.55 * k, zp + 0.95 + j[1] + 0.4 * up), P(x * r * 1.12 + j[0], y - 2.9 * k, 1.55 + up),
                 P(x * r * 1.15 + j[0], y - 3.35 * k + j[2] - 0.4 * up, 0.05 + up)]
        n = len(Q)
        rs = np.linspace(rw, rw * 0.8, n) * s
        f.add(Tube(Q, [max(r, rf(0.4)) for r in rs]), 0.1)
        for q, r in zip(Q[:-1], rs):  # knuckles
            f.add(Sphere(q, r * (1.3 if bare else 1.07)), 0.1)
        d = _n(Q[-1] - Q[-2])
        if not grip:  # black nail grown into a claw
            f.add(Tube([Q[-1] - d * 0.1, Q[-1] + d * 0.5 * s], [rf(0.45), rf(0.36)]), 0.05)
        if ring and i == 1:
            m = Q[0] * 0.5 + Q[1] * 0.5
            f.add(Torus(m, _n(Q[1] - Q[0]), rs[0] + 0.1, rf(0.27)), 0.03)
            f.add(Sphere(m + L.R[:, 2] * (rs[0] + 0.35), 0.45), 0.05)
    # ---- thumb
    if grip:
        Q = [P(1.2, 0.6, -0.2), P(2.15, -0.7, -1.1), P(1.75, -2.0, -2.45), P(0.6, -3.0, -2.7)]
    elif pose == "claw":
        Q = [P(1.1, 0.8, -0.2), P(2.7, -0.3, -0.2), P(3.5, -1.7, -0.9), P(3.2, -2.6, -1.8)]
    else:
        Q = [P(1.1, 0.7, zp - 0.1), P(2.5, 0.0, zp + 0.1), P(3.1, -1.1, 1.1), P(3.0, -1.7, 0.05)]
    rs = np.array([0.72, 0.62, 0.58, 0.48]) * s * (0.82 if bare else 1)
    f.add(Tube(Q, [max(r, rf(0.4)) for r in rs]), 0.15)
    for q, r in zip(Q[1:-1], rs[1:]):
        f.add(Sphere(q, r * (1.3 if bare else 1.06)), 0.1)
    if not grip:
        d = _n(Q[-1] - Q[-2])
        f.add(Tube([Q[-1] - d * 0.1, Q[-1] + d * 0.45 * s], [rf(0.45), rf(0.36)]), 0.05)


def build(seed=1051):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    V = lambda p: np.asarray(p, float) + (0, 0, H)  # noqa: E731
    rf, fdm = config.r_feature, config.FDM
    rng = np.random.default_rng(seed)
    f = Field((-R_b, -R_b, H - 0.7), (R_b, R_b, H + 27.5), config.vox(0.129))
    n1, n2 = Noise3(1.7, seed), Noise3(0.6, seed + 1)

    # ---- headstone: round-topped slab leaning back, chipped, with a winged skull
    S = Local(V((0.4, 4.0, 0)), rot_matrix(0, 0, 5) @ rot_matrix(-7, 4, 0))
    HW, HT, SH = 4.7, 1.35, 10.6  # half width, half thickness, height of the shoulders

    def stone(X, Y, Z):
        dx, dy, dz = X - S.c[0], Y - S.c[1], Z - S.c[2]
        x, y, z = (S.R[0, i] * dx + S.R[1, i] * dy + S.R[2, i] * dz for i in range(3))
        flat = np.where(z > SH, np.sqrt(x * x + np.maximum(z - SH, 0) ** 2) - HW, np.abs(x) - HW)
        q = np.maximum(flat + 0.3, 0) ** 2 + np.maximum(np.abs(y) - HT + 0.3, 0) ** 2
        d = np.sqrt(q) + np.minimum(np.maximum(flat + 0.3, np.abs(y) - HT + 0.3), 0) - 0.3
        rim = np.maximum(np.abs(flat + 0.95) - 0.22, np.abs(np.abs(y) - HT) - 0.25)  # line cut round both faces
        return np.maximum(np.maximum(d, -rim), -z - 1) + 0.1 * n1(X, Y, Z) + 0.05 * n2(X, Y, Z)
    f.add(Func(stone, S.c - (8, 5, 1), S.c + (8, 6, 16.5)))
    f.sub(S.ell((4.6, -0.6, 12.6), (1.3, 1.6, 1.0), rot_matrix(0, 35, 0)), 0.1)  # chips
    f.sub(S.ell((-4.9, 0.8, 6.3), (0.9, 1.4, 1.2)), 0.1)
    for y0, g in ((-HT, -1), (HT, 1)):
        c = np.array([0, y0, 10.6])
        f.add(S.ell(c + (0, 0, 0.35), (1.45, 0.65, 1.35)), 0.1)
        f.add(S.ell(c + (0, 0, -0.95), (0.85, 0.55, 0.75)), 0.15)
        for s in (-1, 1):
            f.sub(S.ell(c + (s * 0.6, g * 0.6, 0.2), (0.42, 0.55, 0.45)), 0.05)
            for k, (a, l) in enumerate(((28, 2.5), (4, 2.6), (-22, 2.1))):  # wing feathers
                a = math.radians(a)
                r = c + (s * 1.3, 0, 0.35 - 0.45 * k)
                f.add(Tube([S.p(r), S.p(r + (s * l * math.cos(a), 0, l * math.sin(a)))], [0.45, rf(0.4)]), 0.04)
        f.sub(S.ell(c + (0, g * 0.6, -0.4), (0.2, 0.45, 0.3)), 0.04)
    crack = [S.p(p) for p in ((-4.8, HT, 8.0), (-2.6, HT, 7.0), (-1.6, HT, 5.2), (0.8, HT, 4.6), (1.6, HT, 2.4))]
    f.sub(Tube(crack, [0.3, 0.26, 0.26, 0.22, 0.18]), 0.03)

    # ---- heap of broken earth in front of the stone, and clods
    def heap(X, Y, Z):
        x, y, z = X - 0.2, Y - 0.6, Z - H
        top = 5.6 * np.exp(-(x / 5.6) ** 2 - (y / 4.6) ** 2) + 1.2 * np.exp(-(x / 8.5) ** 2 - ((y - 3) / 5.5) ** 2)
        top = top - 0.7 * np.clip((np.sqrt(X * X + Y * Y) - 8.8) / 2.2, 0, 1)  # the base texture takes over at the rim
        return (z - top + 0.35 * n1(X, Y, Z) + 0.16 * n2(X, Y, Z)) * 0.68
    f.add(Func(heap, (-R_b, -R_b, H - 0.7), (R_b, R_b, H + 7.6)), 0.15)

    def ground(x, y):
        """World point on whatever stands at (x, y) among the earthworks."""
        z = 5.6 * math.exp(-((x - 0.2) / 5.6) ** 2 - ((y - 0.6) / 4.6) ** 2) + 1.2 * math.exp(-((x - 0.2) / 8.5) ** 2 - ((y - 3.6) / 5.5) ** 2)
        return V((x, y, max(z, 0.2)))

    def slope(x, y):
        e = 0.6
        gx = (ground(x + e, y)[2] - ground(x - e, y)[2]) / (2 * e)
        gy = (ground(x, y + e)[2] - ground(x, y - e)[2]) / (2 * e)
        return _n([-gx, -gy, 1.0])
    for x, y, r in ((-4.6, -9.6, 0.8), (1.2, -10.4, 0.7), (9.6, -4.4, 0.8), (-10.4, 1.5, 0.75), (4.8, 9.6, 0.9), (-3.2, 10.3, 0.8)):
        f.add(Displace(Sphere(V((x, y, 0.35)), r), lambda X, Y, Z: 0.22 * n2(X, Y, Z), 0.25), 0.15)

    # ---- the swarm on the ground: x, y, heading (degrees, 0 = toward the viewer, + = to its left), size, side, bare
    for x, y, a, s, side, bare, ring in ((-0.4, -5.3, 4, 1.05, 1, False, True), (-5.0, -3.4, -48, 0.95, -1, False, False),
                                         (4.9, -2.8, 62, 0.97, 1, True, False), (-6.0, 2.2, -97, 0.9, 1, False, False),
                                         (1.0, 7.9, 98, 0.9, -1, False, False), (-0.4, -0.9, -84, 1.0, -1, False, False)):
        a = math.radians(a)
        hand(f, place(ground(x, y), (math.sin(a), -math.cos(a), 0), slope(x, y), s), rng, "crawl", side, bare, ring)
    # ---- climbing the stone: position in the stone's frame, heading there, face
    for p, h, n, s, side, bare in (((2.7, -HT, 7.4), (0.22, 0, 1), (0, -1, 0), 0.95, -1, False), ((-HW, 0.0, 8.6), (0, 0, 1), (-1, 0, 0), 0.92, 1, True),
                                   ((2.0, HT, 7.8), (0.3, 0, 1), (0, 1, 0), 0.98, 1, False)):
        hand(f, place(S.p(p), S.R @ np.array(h, float), S.R @ np.array(n, float), s), rng, "crawl", side, bare)
    # ---- on the crown, reared up on its stump
    top = S.p((-0.3, 0, SH + HW))
    h = _n([-0.12, -0.1, 1.0])
    hand(f, place(top + h * 3.5, h, (0.1, 1.0, 0.1), 1.12), rng, "claw", 1)

    # ---- grave robber's shovel, with a hand shinning up it
    a, b = V((7.7, 4.0, -0.3)), V((8.5, 5.2, 19.0))
    d = _n(b - a)
    f.add(Tube([a, b], [rf(0.62), rf(0.62)]), 0.05)
    side = _n(np.cross(d, (0.3, 1.0, 0)))
    f.add(Tube([b - side * 1.7, b + side * 1.7], [0.62, 0.62]), 0.15)
    B = Local(a, np.stack([side, _n(np.cross(d, side)), d], 1))
    f.add(B.box((0, 0, 1.6), (1.9, 0.6, 1.9), 0.35), 0.1)
    f.add(B.cone((0, 0, 3.0), (0, 0, 5.0), 0.95, 0.7), 0.3)
    # grip frame: haft along local x, so x = the shaft and the wrist hangs out behind
    y = _n(np.array([-0.3, -1.0, -0.45]) - d * (np.array([-0.3, -1.0, -0.45]) @ d))
    R = np.stack([d, y, np.cross(d, y)], 1)
    q = a + d * 12.2
    hand(f, Local(q - R @ np.array([0, -2.05, -1.25]) * 0.95, R, 0.95), rng, "grip", 1)

    # ---- fist breaking out of the ground with a dagger
    w = V((4.2, -8.3, 0.3))
    y = -_n([0.1, -0.12, 1.0])  # knuckles up
    x = np.array([-0.85, -0.45, 0.3])
    x = _n(x - y * (x @ y))
    R = np.stack([x, y, np.cross(x, y)], 1)
    G = Local(w - R @ np.array([0, 3.0, 0]), R, 1.0)
    hand(f, G, rng, "grip", 1)
    c = lambda t, u=0.0, v=0.0: G.p((t, -2.05 + u, -1.25 + v))  # noqa: E731
    f.add(Tube([c(-2.7), c(2.4)], [0.62, 0.62]), 0.04)
    f.add(Sphere(c(-2.8), 0.85), 0.05)
    f.add(Tube([c(2.45, -1.5), c(2.45, 1.5)], [0.48, 0.48]), 0.05)
    f.add(Ellipsoid(c(2.4), (6.4, 1.15, config.fdm_pick(0.58, 0.66)), R), 0.03)  # leaf-shaped blade
    for k in range(7):  # earth thrown up round the wrist
        t = k * 0.9
        f.add(Displace(Sphere(w + (1.6 * math.cos(t), 1.6 * math.sin(t), -0.2), 0.75), lambda X, Y, Z: 0.2 * n2(X, Y, Z), 0.25), 0.2)

    # ---- dropped purse with spilt coins
    p = V((-8.2, 6.2, 0.9))
    f.add(Displace(Ellipsoid(p, (1.7, 1.5, 1.25)), lambda X, Y, Z: 0.12 * n1(X, Y, Z), 0.15), 0.1)
    f.add(Tube([p + (0.9, 0.6, 0.4), p + (1.9, 1.3, 0.3)], [0.6, 1.0]), 0.2)
    for x, y, t in ((-5.2, 8.2, 8), (-6.3, 9.0, -10), (-4.6, 9.3, 14)):
        C = Local(V((x, y, 0.45)), rot_matrix(t, t * 0.6, 0))
        f.add(C.ell((0, 0, 0), (0.85, 0.85, 0.42)), 0.03)

    if fdm:
        f.d -= 0.1
    # ---- trim to the base
    X, Y, Zg = f.grid()
    Zf = np.broadcast_to(Zg, f.d.shape)
    rad = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2), f.d.shape)
    f.d = np.maximum(f.d, (H - 0.6) - Zf).astype(np.float32)
    f.d = np.where(Zf < H + 0.4, np.maximum(f.d, rad - (R_top - 0.15)), f.d).astype(np.float32)
    f.d = np.maximum(f.d, rad - (R_b - 0.05)).astype(np.float32)
    f.fill_voids()
    base, _ = textured_base(D, "earth", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return max(parts, key=lambda q: q.volume())


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swarm_of_crawling_claws.py",
#  "items": [
#   {"id": "detail:swarm_of_crawling_claws", "name": "Swarm of Crawling Claws", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.5, "preview": "dnd-minis/previews/detail/swarm_of_crawling_claws.jpg", "hp": 49, "armor_class": 12, "challenge": 3.0, "stat_block": "Swarm of Crawling Claws (SRD 5.2)", "engraved": "HP 49",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic"],
#     "environment": ["laboratory", "ruins", "shadowfell", "tomb", "urban"],
#     "features": ["climbing", "exposed bone", "severed hands", "swarm", "wrist stumps"],
#     "gear": ["headstone", "purse", "shovel"],
#     "immunity": ["necrotic", "poison"],
#     "pose": ["pouring out of a robbed grave and up its headstone"],
#     "race": ["swarm of crawling claws"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "weapons": ["claws", "dagger"]}}
#  ]}
# ///
