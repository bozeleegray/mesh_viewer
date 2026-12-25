"""Fire Elemental (new monster, #661), Large, 50 mm base. A towering figure of living flame: the lower
body is a twisting column of fire that flares out over the ground into a ring of licking flames,
narrows at the waist and swells into a broad chest and shoulders. Flame streaks run up the whole
body in twisting tongues. The head is a skull-like mask of fire with hollow ember eyes, a gaping
mouth and a mane of long flame tongues streaming back and up. The right arm is raised, cradling a
fireball in an open, clawed hand of flame; the left arm swings forward and out, its fingers
trailing off into tongues of fire. Flames peel off the shoulders and the back. Base: cracked,
scorched flagstone with glowing embers. Engraved HP 102 (SRD 5.1 Fire Elemental).

Detail pass: the arms, shoulders and chest are broken up with ridged, upward-stretched flame noise
(faded out over the face) and more flame sheets (round the neck and thickly along the arms), so they
read as licking flame instead of smooth anatomy; the mane has four rows layered in depth and swept
hard back, the nape row running down into the back flames; a large burning patch of embers with
flames licking up off it where the log has caught; noise-cut flecks are dropped from the mesh."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.elemental import Vortex, _n, blade_ops, flame_ops, groove_cutter, ground_manifold, rock, tube_ops
from detailkit.sdf import Displace

META = {"name": "Fire Elemental", "diam": 50.0, "size": "L", "height": 45.0, "color": (196, 146, 108)}
TAGS = {"category": "monster", "race": "fire elemental", "creature_type": "elemental", "role": "brute",
        "weapons": ["fireball"], "gear": [], "armor": "none",
        "features": ["flame body", "flame hair", "ember eyes", "no legs"], "pose": "casting"}


def build(seed=63):
    D = META["diam"]
    R, H, _ = base_dims(D)
    h = config.vox(0.146)
    g = H + 0.1
    rf = config.r_haft

    def radius(Z):
        t = (Z - g)
        return 3.6 + 6.4 * np.exp(-t / 2.4) + 2.6 * np.clip((t - 8.0) / 10.0, 0.0, 1.0) ** 1.5

    def axis(Z):
        t = np.clip((Z - g) / 20.0, 0.0, 1.0)
        return 0.9 * np.sin(t * 2.4), 0.6 * t

    nz = Noise3(1.8, seed)
    noise = lambda X, Y, Z: nz(X, Y, Z * 0.35)  # stretched upward: flickering streaks
    amp_fn = lambda th, Z: 0.16 * np.clip((g + 24.0 - Z) / 7.0, 0.0, 1.0)  # flutes fade into the chest
    col = Vortex(g - 0.8, g + 24.0, radius, axis, lobes=8, amp_fn=amp_fn, twist=0.22, noise=noise, namp=0.35,
                 rmax=11.5, lip=0.55)
    ops = [("add", col, 0.0)]
    # ---- chest and shoulders
    ops.append(("add", Displace(Ellipsoid((0.4, 0.6, g + 22.5), (6.6, 4.8, 5.8), rot_matrix(-8, 0, 0)), noise, 0.45), 2.2))
    ops.append(("add", Displace(Ellipsoid((0.2, -0.6, g + 27.6), (8.2, 5.0, 3.8), rot_matrix(-10, 0, 0)), noise, 0.4), 1.8))
    sh = {-1: np.array([-7.6, -0.6, g + 28.4]), 1: np.array([7.8, 0.2, g + 27.8])}
    for sx, c in sh.items():
        ops.append(("add", Ellipsoid(c, (3.2, 3.0, 2.8)), 1.4))
    ops.append(("add", Cone((0.2, -0.8, g + 29.0), (0.4, -1.8, g + 32.0), 2.6, 2.2), 1.2))  # neck
    # ---- head: a flame-skull mask, looking a little up
    hc = np.array([0.4, -2.6, g + 34.4])
    hR = rot_matrix(10, 0, 0)
    ops.append(("add", Ellipsoid(hc, (3.3, 3.5, 3.9), hR), 1.0))
    ops.append(("add", Ellipsoid(hc + (0, -1.4, -2.6), (2.5, 2.2, 1.6), hR), 0.8))  # jaw
    ops.append(("add", Ellipsoid(hc + (0, -2.4, 1.2), (3.2, 1.3, 1.0), hR), 0.6))  # brow
    # ---- right arm raised, open hand cradling a fireball
    ar = [sh[-1] + (-0.8, 0, 0.4), (-12.0, -1.6, g + 27.0), (-15.0, -3.6, g + 32.0), (-15.0, -5.0, g + 36.0)]
    ops += tube_ops(ar, 2.6, 1.9, n=6, k=0.9)
    hand_r = np.array([-14.8, -5.4, g + 37.0])
    ops.append(("add", Ellipsoid(hand_r, (2.0, 1.8, 1.0), rot_matrix(-10, 0, 0)), 0.7))
    ball = hand_r + (0.2, -0.4, 4.0)
    ops.append(("add", Sphere(ball, 3.1), 0.6))
    for i, a in enumerate(np.linspace(0, 2 * math.pi, 5, endpoint=False)):  # fingers curled up round the ball
        b = hand_r + (2.0 * math.cos(a + 0.3), 2.0 * math.sin(a + 0.3), 0.6)
        tip = ball + 2.9 * _n((math.cos(a + 0.3), math.sin(a + 0.3), -0.2))
        ops.append(("add", Cone(b, tip, 0.75, rf(0.5)), 0.3))
    # ---- left arm forward and out, fingers trailing into flame
    al = [sh[1] + (0.8, 0, 0.3), (12.8, -2.4, g + 24.5), (15.0, -7.5, g + 22.0), (15.6, -11.0, g + 21.5)]
    ops += tube_ops(al, 2.5, 1.8, n=6, k=0.9)
    hand_l = np.array([15.8, -12.6, g + 21.6])
    ops.append(("add", Ellipsoid(hand_l, (1.9, 1.6, 1.0), rot_matrix(0, -20, 0)), 0.7))
    for i, sx in enumerate((-1.2, -0.4, 0.4, 1.2)):
        root = hand_l + (sx, -1.0, 0.0)
        ops += blade_ops(root, (sx * 0.25, -0.6, 0.9 + 0.1 * i), 3.8 + 0.5 * (i % 2), 0.75, (sx * 0.4, 0.3, 0.3), (0, -1.0, 0.2), k=0.25, n=5)
    f = field_from_ops(ops, h, pad=3.0)
    # ---- the smooth upper body broken up: ridged, upward-stretched flame noise over the arms, the
    # shoulders and the chest (faded out over the face), so they read as licking flame, not anatomy
    band = np.abs(f.d) < 1.0
    idx = np.nonzero(band)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    def seg_dist(P, pts):
        best = np.full(len(P), 1e9)
        for a, b in zip(pts[:-1], pts[1:]):
            a, b = np.asarray(a, float), np.asarray(b, float)
            ab = b - a
            t = np.clip(((P - a) @ ab) / (ab @ ab), 0, 1)
            best = np.minimum(best, np.linalg.norm(P - (a + t[:, None] * ab), axis=1))
        return best
    w_arm = np.clip(1.0 - (np.minimum(seg_dist(P, ar), seg_dist(P, al)) - 2.2) / 1.6, 0, 1)
    w_chest = np.clip((P[:, 2] - (g + 18.0)) / 4.0, 0, 1) * np.clip(1.0 - (np.linalg.norm(P - hc, axis=1) - 3.5) / 2.0, 0, 1) ** 0
    w_face = np.clip((np.linalg.norm(P - hc, axis=1) - 4.2) / 1.5, 0, 1)
    w = np.maximum(w_arm, w_chest) * w_face
    nr = Noise3(1.3, seed + 21)
    ridged = 0.5 - np.abs(nr(P[:, 0], P[:, 1], P[:, 2] * 0.3))
    f.d[idx] = (f.d[idx] - config.fdm_pick(0.55, 0.45) * w * ridged).astype(np.float32)
    # ---- face: hollow ember eyes, gaping mouth
    for sx in (-1, 1):
        e = hc + hR @ np.array([sx * 1.35, -3.0, 0.4])
        f.sub(Ellipsoid(e, (0.95, 1.3, 0.85), hR), k=0.3)
        f.add(Sphere(e + hR @ np.array([0, 1.0, 0]), 0.62), k=0.25)  # ember, fused to the back of the socket
    f.sub(Ellipsoid(hc + hR @ np.array([0, -3.4, -2.2]), (1.5, 1.5, 1.2), hR), k=0.4)
    # ---- fireball swirl grooves
    for j in range(3):
        a0 = j * 2 * math.pi / 3
        pts = [ball + 3.15 * _n((math.cos(a0 + t), math.sin(a0 + t), 0.9 * (t - 1.2))) for t in np.linspace(0, 2.4, 6)]
        for op, p, k in tube_ops(pts, config.fdm_pick(0.35, 0.45), config.fdm_pick(0.3, 0.45), n=5, op="sub", k=0.1):
            f.apply(p, op, k)
    # ---- flames: blade-section tongues, flat face outward, merging at their roots
    rng = np.random.default_rng(seed)

    def radial(q, c=(0.4, 0.4)):
        v = np.array([q[0] - c[0], q[1] - c[1], 0.0])
        return _n(v) if np.linalg.norm(v) > 1e-3 else np.array([0, -1.0, 0])

    flames = []  # (root, direction, length, half-width, sway, face)
    # mane: three rows from brow to nape, sweeping back; the nape row runs down into the back flames
    # four rows, layered in depth and swept hard back: the front row rises off the brow, the rows
    # behind lie lower and longer, and the nape row runs down into the flames on the back
    for row, (ry, rz, n_, ln, back) in enumerate(((-1.8, 3.0, 5, 5.6, 1.0), (0.2, 3.3, 6, 7.4, 1.6), (2.2, 2.0, 6, 8.2, 2.3),
                                                  (3.4, -0.6, 5, 7.6, 3.0))):
        for i in range(n_):
            a = math.radians(-75 + 150 * i / (n_ - 1))
            root = hc + hR @ np.array([2.9 * math.sin(a), ry + 0.4 * math.cos(a), rz - 0.8 * (1 - math.cos(a))])
            d = _n((0.55 * math.sin(a), back + 0.3 * rng.uniform(), 1.0 - 0.3 * row))
            sw = (0.9 * math.sin(a) + rng.uniform(-0.5, 0.5), 0.8, 0)
            flames.append((root, d, ln + 1.4 * math.cos(a) + rng.uniform(-0.6, 0.6), 1.3, sw,
                           radial(root, (hc[0], hc[1])) + (0, 0, 0.3)))
    for sx, c in sh.items():  # shoulders
        for j in range(4):
            root = c + (sx * (0.4 + 0.6 * j), 0.6 + 0.9 * j, 1.5 - 0.2 * j)
            flames.append((root, (sx * 0.4, 0.45, 1.0), 5.2 - 0.6 * j, 1.35, (sx * 0.8, 0.4, 0), (sx * 1.0, 0.3, 0)))
    for j in range(7):  # back
        root = np.array([-4.2 + 1.4 * j, 4.4, g + 21.0 + 1.2 * (j % 2)])
        flames.append((root, (0.15 * (j - 3), 0.8, 1.0), 6.4 + rng.uniform(-0.8, 0.8), 1.45, (0.4 * (j - 3), 0, 0), (0, 1.0, 0.2)))
    for j in range(9):  # sheets licking up over the upper chest and round the neck
        a = math.radians(-160 + 40 * j + rng.uniform(-8, 8))
        z = g + 22.0 + 2.0 * (j % 3)
        q = f.surface_point(np.array([0.4, 0.4, z]), (math.cos(a), math.sin(a), 0.0), t_max=12.0)
        if q is not None:
            o = np.array([math.cos(a), math.sin(a), 0.0])
            flames.append((q - o * 0.7, o * 0.2 + (0, 0, 1.0), 3.8 + rng.uniform(-0.4, 1.0), 1.3,
                           (-math.sin(a) * 0.7, math.cos(a) * 0.7, 0), o))
    for j in range(13):  # flame sheets rising over the chest and belly
        a = math.radians(-170 + 27.7 * j + rng.uniform(-6, 6))
        z = g + 16.5 + 2.6 * (j % 4)
        q = f.surface_point(np.array([0.4, 0.4, z]), (math.cos(a), math.sin(a), 0.0), t_max=12.0)
        if q is not None:
            o = np.array([math.cos(a), math.sin(a), 0.0])
            flames.append((q - o * 0.6, o * 0.35 + (0, 0, 1.0), 4.6 + rng.uniform(-0.6, 1.0), 1.5,
                           (-math.sin(a) * 0.8, math.cos(a) * 0.8, 0), o))
    for arm, lift in ((ar, (0.0, 0.6, 1.0)), (al, (0.2, 0.7, 1.0))):  # ragged flames streaming off the arms
        cpts = [np.asarray(p_, float) for p_ in arm]
        for j in range(9):
            t = 0.08 + 0.1 * j
            i0 = min(int(t * (len(cpts) - 1)), len(cpts) - 2)
            q0 = cpts[i0] + (cpts[i0 + 1] - cpts[i0]) * (t * (len(cpts) - 1) - i0)
            d = _n(np.asarray(lift) + rng.uniform(-0.25, 0.25, 3))
            root = q0 + d * 1.2
            flames.append((root - d * 0.5, d, 3.4 + rng.uniform(0, 1.8), 1.15, (rng.uniform(-0.6, 0.6), 0.5, 0),
                           _n(np.cross(d, cpts[i0 + 1] - cpts[i0]))))
    for j in range(14):  # tongues licking up the column
        a = j * 2 * math.pi / 14 + 0.2
        z = g + 3.0 + 3.5 * (j % 3)
        rr = float(radius(np.array(z)))
        cx, cy = (float(v) for v in axis(np.array(z)))
        o = np.array([math.cos(a), math.sin(a), 0])
        root = np.array([cx, cy, z]) + (rr - 0.7) * o
        flames.append((root, o * 0.45 + (0, 0, 1.0), 5.4 + rng.uniform(-1, 1), 1.4,
                       (-math.sin(a) * 0.9, math.cos(a) * 0.9, 0), o))
    for j in range(13):  # ring of flames round the foot of the column
        a = j * 2 * math.pi / 13
        o = np.array([math.cos(a), math.sin(a), 0])
        root = np.array([8.8 * math.cos(a), 8.8 * math.sin(a), g + 0.3])
        flames.append((root, o * 0.15 + (0, 0, 1.0), 4.8 + 1.8 * (j % 2), 1.45,
                       (-math.sin(a) * 0.8, math.cos(a) * 0.8, 0), o))
    for root, d, ln, w, sw, face in flames:
        for op, p_, k in blade_ops(root, d, ln, w * 1.9, sw, face, k=0.6, n=5, flat=0.3):
            f.apply(p_, op, k)
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    # ---- ground: embers, a charred log, scorch cracks
    gops = []
    for i, (x, y) in enumerate([(-15.0, -11.0), (-12.0, -15.5), (14.0, 14.0), (18.0, 6.0), (-18.0, 4.0),
                                (5.0, -19.0), (-8.0, 18.0), (11.0, -17.5)]):
        gops.append(("add", rock((x, y, H + 0.1), (0.9, 0.8, 0.6), seed=seed + 70 + i, amp=0.2, cell=0.7), 0.15))
    gops += tube_ops([(-19.0, 9.0, H + 0.8), (-14.5, 14.0, H + 0.9), (-10.0, 17.5, H + 0.8)], 1.2, 1.0, n=6, k=0.2)  # charred log
    # a larger burning patch where the log has caught: a bed of embers with flames licking up off it
    bp = np.array([-13.0, 13.5, H])
    gops.append(("add", Displace(Ellipsoid(bp + (0, 0, -0.1), (5.0, 3.4, 0.9), rot_matrix(0, 0, -40)),
                                 lambda X, Y, Z: 0.3 * Noise3(0.8, seed + 13)(X, Y, Z), 0.3), 0.5))
    rngp = np.random.default_rng(seed + 31)
    for j in range(9):
        a = 2 * math.pi * j / 9 + rngp.uniform(-0.2, 0.2)
        rr = rngp.uniform(0.6, 3.2)
        root = bp + np.array([rr * math.cos(a) * 1.3, rr * math.sin(a), 0.4]) @ rot_matrix(0, 0, 40).T
        o = np.array([math.cos(a), math.sin(a), 0.0])
        gops += blade_ops(root, o * 0.25 + (0, 0, 1.0), 2.6 + rngp.uniform(0, 2.2), 0.95, (-o[1] * 0.6, o[0] * 0.6, 0),
                          o, k=0.4, n=5, flat=0.42)
    pn = Noise3(1.6, seed + 5)
    # a sword half melted: blade slumping into a puddle of metal, crossguard and grip intact
    s0, s1 = np.array([7.0, 15.5, H + 0.75]), np.array([16.0, 11.0, H + 0.6])
    sd = _n(s1 - s0)
    sR = np.stack([sd, np.cross((0, 0, 1.0), sd), (0, 0, 1.0)], 1)
    gops.append(("add", Ellipsoid(s0 + sd * 3.6 - (0, 0, 0.4), (3.8, 0.75, config.fdm_pick(0.6, 0.75)), sR), 0.2))  # blade, bedded into the ground
    gops.append(("add", Displace(Ellipsoid(s0 + sd * 7.6 - (0, 0, 0.5), (2.0, 1.6, 0.9), sR), lambda X, Y, Z: 0.2 * pn(X * 2, Y * 2, Z), 0.2), 0.6))  # melt puddle
    gops.append(("add", Cone(s0 - np.cross((0, 0, 1.0), sd) * 1.8, s0 + np.cross((0, 0, 1.0), sd) * 1.8, config.r_haft(0.5)), 0.15))  # crossguard
    gops.append(("add", Cone(s0, s0 - sd * 2.6, config.r_haft(0.55)), 0.1))  # grip
    gops.append(("add", Sphere(s0 - sd * 2.9, 0.75), 0.1))  # pommel
    # a helm sagging as it melts, its rim run out into a puddle
    hm = np.array([-15.5, -8.5, H + 0.3])
    gops.append(("add", Ellipsoid(hm + (0, 0, 0.6), (2.6, 2.4, 2.2), rot_matrix(0, 18, 0)), 0.3))
    gops.append(("add", Displace(Ellipsoid(hm + (2.4, 0.6, -0.6), (2.6, 2.0, 0.9)), lambda X, Y, Z: 0.2 * pn(X * 2, Y * 2, Z), 0.2), 0.7))
    gops.append(("add", Ellipsoid(hm + (-0.6, -2.1, 0.9), (1.6, 0.6, 0.5), rot_matrix(0, 0, -10)), 0.3))  # nose guard
    # scorch: a crust of char flakes baked onto the flagstones
    sn = Noise3(0.9, seed + 9)
    for x, y, rx, ry, rz in [(-9.0, 17.0, 4.0, 2.4, 30), (17.5, -3.0, 3.2, 2.2, -60), (-18.5, -1.5, 2.6, 1.8, 80),
                             (4.0, -17.5, 3.4, 2.0, 10)]:
        gops.append(("add", Displace(Ellipsoid((x, y, H - 0.3), (rx, ry, 0.85), rot_matrix(0, 0, rz)),
                                     lambda X, Y, Z: 0.25 * np.abs(sn(X, Y, Z)), 0.25), 0.4))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    ground.sub(Ellipsoid(hm + (0.3, -1.9, 1.2), (1.4, 0.7, 0.4)), k=0.1)  # eye slit of the helm
    for i in range(6):  # char checks across the log
        t = 0.15 + 0.14 * i
        q = np.array([-19.0 + 9.0 * t, 9.0 + 8.5 * t, H + 2.0])
        ground.sub(Cone(q + (-0.7, 0.5, 0), q + (0.7, -0.5, 0), 0.25), k=0.05)
    ground.d = np.maximum(ground.d, (H - 0.7) - np.broadcast_to(ground.grid()[2], ground.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    cops = []
    for a in np.linspace(0.5, 2 * math.pi + 0.5, 5, endpoint=False):
        p0 = np.array([11.0 * math.cos(a), 11.0 * math.sin(a), H + 0.25])
        p1 = np.array([20.5 * math.cos(a + 0.25), 20.5 * math.sin(a + 0.25), H + 0.25])
        cops.append((p0, p1, 0.5, 0.25))
    cracks = groove_cutter(cops)
    m = (base - cracks) + ground.to_manifold() + m_body
    parts = m.decompose()
    if len(parts) > 1:  # drop zero-volume slivers the crack cutter can leave on flagstone ridges
        from manifold3d import OpType
        m = Manifold.batch_boolean([q for q in parts if q.volume() > 0.5], OpType.Add)  # (and noise-cut flecks)
    return m


def measure_height(m):
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fire_elemental.py",
#  "items": [
#   {"id": "detail:fire_elemental", "name": "Fire Elemental", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 45.0, "preview": "dnd-minis/previews/detail/fire_elemental.jpg", "hp": 102, "armor_class": 13, "challenge": 5.0, "stat_block": "Fire Elemental (SRD 5.1)", "engraved": "HP 102",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["fire"],
#     "environment": ["laboratory", "plane-of-fire"],
#     "features": ["ember eyes", "flame body", "flame hair", "no legs"],
#     "immunity": ["fire", "poison"],
#     "pose": ["casting"],
#     "race": ["fire elemental"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["brute"],
#     "weapons": ["fireball"]}}
#  ]}
# ///
