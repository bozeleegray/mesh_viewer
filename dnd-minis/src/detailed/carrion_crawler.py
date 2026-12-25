"""Carrion Crawler (#1111), Large, 50 mm base: a giant, fat, many-legged grub that feeds on the dead, reared up
beside a burst sarcophagus.

Built here:
- Body: one swept tube with relief in body coordinates: plump ring segments with a hard plate on the back of each,
  soft wrinkles below, a breathing pore on each flank and two rows of blunt warts.
- Legs: a jointed, clawed pair on every segment. The rear pairs stand on the floor, the pairs of the reared front
  part reach forward.
- Head: a domed capsule with a central suture, eyes on short stalks, a pair of toothed mandibles in front of a
  ring of jaw plates, and eight long feeler tentacles sprouting from beneath the mouth.
- Crypt floor: flagstones, a broken stone sarcophagus with its occupant's skull and ribs, the slid-off lid
  and scattered bones.

There is no SRD stat block, so the base carries the name only. The sculpt is an original design: no published
artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.arthro import jointed_ops
from detailed.canine import _n
from detailed.parts import bone_ops, skull_ops
from detailed.purple_worm import Sweep, spike
from detailed.undead import tube_chunks
from detailed.young_dragon import catmull

META = {"name": "Carrion Crawler", "diam": 50.0, "size": "L", "height": 28.0, "color": (138, 150, 96)}
TAGS = {"category": "monster", "race": "carrion crawler", "creature_type": "monstrosity", "role": "scavenger",
        "weapons": ["tentacles", "bite"], "gear": ["broken sarcophagus", "bones"], "armor": "none",
        "features": ["segmented body", "eight tentacles", "many legs", "mandibles", "eye stalks"],
        "pose": "reared up beside a broken sarcophagus, tentacles spread"}
HEAD_TOP = None


def relief(f, sw, joints, seed):
    """Displace the skin near the sweep: plump segments, back plates, belly wrinkles and pores."""
    fdm = config.FDM
    near = np.nonzero(np.abs(f.d) < 1.6)
    ax = f.axes()
    X = np.stack([ax[k][near[k]] for k in range(3)], 1)
    fine = np.linspace(0, sw.L, int(sw.L / 0.1) + 2)
    C = np.stack([np.interp(fine, sw.s, sw.P[:, k]) for k in range(3)], 1)
    _, i = cKDTree(C).query(X, workers=-1)
    s = fine[i]
    rr = np.interp(s, sw.s, sw.r)
    T, D, S = (np.stack([np.interp(s, sw.s, A[:, k]) for k in range(3)], 1) for A in (sw.T, sw.D, sw.S))
    v = X - C[i]
    s = np.clip(s + (v * T).sum(1), 0, sw.L)
    a = np.arctan2((v * S).sum(1), (v * D).sum(1))  # 0 on the spine, +-pi on the belly
    j = np.clip(np.searchsorted(joints, s, side="right") - 1, 0, len(joints) - 2)
    ln = joints[j + 1] - joints[j]
    u = np.clip((s - joints[j]) / ln, 0, 1)
    amp = np.clip(rr / 5.0, 0.4, 1.0)
    bulge = 0.95 * np.sin(math.pi * u) ** 0.55 - 0.35
    plate = 1.0 / (1.0 + np.exp((np.abs(a) - 0.95 - 0.12 * np.sin(math.pi * u)) / 0.05))
    plate = plate * np.clip((u - 0.12) / 0.08, 0, 1) * np.clip((0.93 - u) / 0.06, 0, 1)
    belly = 1.0 / (1.0 + np.exp(-(np.abs(a) - 2.0) / 0.12))
    n1, n2 = Noise3(2.2, seed), Noise3(0.7, seed + 1)
    disp = bulge + 0.36 * plate - 0.22 * belly * np.abs(np.sin(3 * math.pi * u))
    # soft creases on the bare flank, pitted plates
    flank = (1 - plate) * (1 - belly)
    disp += -0.16 * flank * np.clip(np.sin(4 * math.pi * u + 1.6 * n1(*X.T)), 0, 1) ** 2
    disp += 0.12 * n1(*X.T) + (0.04 if fdm else 0.1) * n2(*X.T)
    q = np.sqrt((rr * (np.abs(a) - 1.42)) ** 2 + ((u - 0.5) * ln) ** 2)
    disp += 0.34 * np.exp(-((q - 0.72) / 0.22) ** 2) - 0.38 * np.exp(-(q / 0.42) ** 2)
    f.d[near] -= (amp * disp).astype(np.float32)


def head(ops, C, a, up):
    """Head capsule, eyes, mandibles, jaw plates and tentacles. C: head centre, a: facing, up: crown."""
    U = _n(up - a * (up @ a))
    S = np.cross(U, -a)
    R = np.column_stack([S, a, U])
    Q = lambda x, y, z: C + S * x + a * y + U * z  # noqa: E731
    add = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    sub = lambda p, k: ops.append(("sub", p, k))  # noqa: E731
    fine = config.fdm_pick(0.3, 0.5)
    add(Ellipsoid(Q(0, 0, 0.3), (5.6, 5.2, 4.9), R), 0.9)
    for sg in (-1, 1):  # cheek lobes and brow plates
        add(Ellipsoid(Q(sg * 3.3, 1.6, -0.8), (2.5, 3.2, 2.9), R), 0.7)
        add(Ellipsoid(Q(sg * 2.3, 2.0, 3.3), (2.2, 2.6, 1.5), R @ rot_matrix(-20, sg * 22, 0)), 0.5)
    # Y-shaped suture over the crown
    for p, q in ((Q(0, -4.2, 4.0), Q(0, 0.6, 5.4)), (Q(0, 0.6, 5.4), Q(2.0, 4.6, 3.4)), (Q(0, 0.6, 5.4), Q(-2.0, 4.6, 3.4))):
        sub(Cone(p, q, 0.3), 0.2)
    # mouth: a pit ringed by jaw plates
    sub(Ellipsoid(Q(0, 5.0, -1.2), (2.5, 3.0, 2.2), R), 0.4)
    for i in range(7):
        t = 2 * math.pi * i / 7 + math.pi / 2
        e = S * math.cos(t) + U * math.sin(t) * 0.88
        b = Q(0, 4.2, -1.2) + e * 2.9
        for c in spike(b, a * 0.9 - e * 0.25, 2.5, 0.95, fine, bend=-e * 0.35):
            add(c, 0.25)
    # eyes on short, ringed stalks
    for sg in (-1, 1):
        p0, p1 = Q(sg * 3.6, 1.6, 3.4), Q(sg * 5.7, 2.9, 6.3)
        add(Cone(p0, p1, 1.25, 0.95), 0.6)
        for t in (0.45, 0.7):
            add(Sphere(p0 + (p1 - p0) * t, 1.3 - 0.15 * t), 0.15)
        d = _n(p1 - p0 + a * 1.2)
        c, g = p1 + d * 0.5, _n(a + S * sg * 0.25 - U * 0.1)  # gaze: forward and a little down
        add(Sphere(c, 1.6), 0.4)  # heavy lids, opened toward the gaze
        sub(Ellipsoid(c + g * 1.75, (1.5, 1.5, 0.95), R), 0.15)
        add(Sphere(c + g * 0.3, 1.28), 0.0)
        sub(Ellipsoid(c + g * 1.65, (0.28, 0.5, 0.75), R), 0.08)  # slit pupil
    # mandibles: heavy sickles with teeth on the inner edge
    for sg in (-1, 1):
        M = catmull([Q(sg * 4.2, 2.4, -1.4), Q(sg * 6.4, 5.6, -1.7), Q(sg * 5.4, 9.2, -2.0), Q(sg * 1.7, 11.0, -2.3)], 8)
        for c in tube_chunks(M, list(np.interp(np.linspace(0, 1, len(M)), (0, 0.35, 1), (1.7, 1.45, 0.42))), 8, exact=True):
            add(c, 0.4)
        for t in (0.5, 0.65, 0.8):
            p = M[int(t * (len(M) - 1))]
            for c in spike(p, -S * sg - a * 0.35, 2.1 - t * 0.6, 0.75, fine):
                add(c, 0.2)
    # eight tentacles from beneath the mouth: (sideways, forward, height) control points, right side mirrored
    ways = [[(1.0, 3.6, -3.6), (1.7, 6.8, -6.2), (2.7, 9.0, -9.2), (3.3, 11.2, -10.6), (3.0, 13.2, -9.2)],
            [(2.2, 3.1, -3.5), (4.8, 6.2, -5.9), (7.4, 8.2, -7.4), (9.3, 9.9, -6.0), (9.4, 10.6, -3.2)],
            [(3.2, 2.2, -3.2), (6.8, 4.2, -5.0), (10.6, 5.0, -4.6), (12.8, 5.0, -1.6), (12.4, 5.2, 1.6)],
            [(3.8, 1.0, -2.8), (7.6, 1.6, -4.2), (11.2, 1.0, -2.6), (13.2, -0.4, 1.0), (12.4, -1.6, 4.6)]]
    for sg in (-1, 1):
        for n, w in enumerate(ways):
            jig = 0.5 * np.sin(np.arange(5) * 1.9 + n + sg) * np.array([0, 0.4, 1, 1, 1])
            pts = [Q(sg * x, y + g, z - g) for (x, y, z), g in zip(w, jig)]
            P = catmull(pts, 14)
            t = np.linspace(0, 1, len(P))
            r = np.interp(t, (0, 0.2, 1), (1.25, 0.95, config.fdm_pick(0.48, 0.6)))
            r = r + 0.1 * np.sin(2 * math.pi * t * 13) * (1 - 0.5 * t)  # ringed like an earthworm
            for c in tube_chunks(P, list(r), 10, exact=True):
                add(c, 0.12)
            add(Sphere(P[-1], config.fdm_pick(0.72, 0.85)), 0.15)  # sticky club at the tip


def legs(ops, sw, joints, H):
    """A jointed pair on each segment; standing where the floor is in reach, else reaching forward."""
    for j in range(1, len(joints) - 2):
        s = 0.5 * (joints[j] + joints[j + 1])
        if s > sw.L - 1.0:
            break
        p, t, d, sd, r = sw.at(s)
        g = p[2] - H
        for sg in (-1, 1):
            e = sd * sg
            k = np.clip(r / 5.0, 0.55, 1.0)
            root = p + e * r * 0.80 - d * r * 0.48
            if g < 9.5:
                out = _n(np.array([e[0], e[1], 0.0]))
                fw = -np.array([t[0], t[1], 0.0])
                swing = 0.9 * math.sin(j * 1.7 + sg)
                foot = np.array([p[0], p[1], 0]) + out * (r + 3.3 * k) + fw * swing
                foot[2] = H + 0.35
                knee = root + out * 2.6 * k + np.array([0, 0, 0.9 * k]) + fw * swing * 0.4
                ankle = (knee + foot) / 2 + out * 0.9 * k
                pts = [root, knee, ankle, foot]
            else:
                f = -t * 0.55 - d * 0.75 + np.array([0, 0, -0.1])
                a = root + _n(e * 0.9 - d * 0.6) * 2.7
                b = a + _n(f + e * 0.25) * 2.6
                c = b + _n(f - t * 0.5 - e * 0.45) * 2.5
                pts = [root, a, b, c]
            if np.hypot(*pts[-1][:2]) > 23.0:
                q = pts[-1]
                q[:2] *= 23.0 / np.hypot(*q[:2])
            jointed_ops(ops, pts, [(1.25 * k, 1.3 * k, 1.05 * k, 0.5), (0.9 * k, 1.0 * k, 0.75 * k, 0.4),
                                   (0.72 * k, 0.66 * k, 0.45, 0.3)], up=d, k_base=0.4, k_rest=0.08)


def crypt(ops, H, rng):
    """The broken sarcophagus on its left, its occupant, the lid and scattered bones."""
    nz = Noise3(1.3, 31)
    add = lambda p, k=0.05: ops.append(("add", p, k))  # noqa: E731
    sub = lambda p, k=0.1: ops.append(("sub", p, k))  # noqa: E731
    O = np.array([13.2, -2.0, H])
    R = rot_matrix(0, 0, -4)
    Q = lambda x, y, z: O + R @ np.array([x, y, z], float)  # noqa: E731
    rough = lambda X, Y, Z: 0.14 * nz(X, Y, Z)  # noqa: E731
    hx, hy = 4.7, 11.0
    add(Displace(Box(Q(0, 0, 0.6), (hx + 0.7, hy + 0.7, 0.9), 0.2, R), rough, 0.2))
    for sg in (-1, 1):
        add(Displace(Box(Q(sg * (hx - 0.8), 0, 3.4), (0.85, hy, 3.4), 0.15, R), rough, 0.2))
        add(Displace(Box(Q(0, sg * (hy - 0.8), 3.4), (hx, 0.85, 3.4), 0.15, R), rough, 0.2))
        add(Box(Q(sg * (hx - 0.6), 0, 6.3), (1.05, hy + 0.3, 0.55), 0.15, R))  # rim moulding
        add(Box(Q(0, sg * (hy - 0.6), 6.3), (hx + 0.35, 1.05, 0.55), 0.15, R))
        for y in (-7.2, -2.4, 2.4, 7.2):  # sunken side panels
            sub(Box(Q(sg * (hx + 0.1), y, 3.4), (0.35, 1.8, 1.7), 0.15, R))
    sub(Box(Q(0, -hy, 3.4), (2.9, 0.35, 1.7), 0.15, R))
    # the near long wall broken down toward the crawler
    for y, z, e, w in ((-4.5, 6.6, 2.6, 24), (-1.2, 5.6, 2.9, -18), (2.2, 6.9, 2.4, 33)):
        sub(Displace(Box(Q(-hx, y, z), (2.0, e, e * 0.8), 0.1, R @ rot_matrix(w, 0, 0)), rough, 0.2))
    # dust and occupant: rib cage lying on its back, skull at the front end, an arm over the broken wall
    add(Displace(Ellipsoid(Q(0, 0, 1.4), (4.0, 9.8, 1.7), R), lambda X, Y, Z: 0.3 * nz(X, Y, Z), 0.3), 0.3)
    r_b = config.fdm_pick(0.42, 0.6)
    ops.extend(skull_ops(Q(0.3, -7.2, 4.0), yaw=12, pitch=-35, scale=1.05, jaw=True))
    for i, y in enumerate((-3.4, -2.0, -0.6, 0.8, 2.2)):
        w = 2.5 - 0.12 * abs(i - 1.5)
        for sg in (-1, 1):
            c = catmull([Q(0, y, 2.6), Q(sg * w, y - 0.2, 3.1), Q(sg * w * 0.95, y - 0.5, 4.7), Q(sg * 0.5, y - 0.9, 5.4)], 5)
            for q in tube_chunks(c, [r_b] * len(c), 8, exact=True):
                add(q, 0.08)
    add(Cone(Q(0, -4.6, 5.3), Q(0, 1.6, 5.3), 0.75, 0.6), 0.15)
    ops.extend(bone_ops(Q(-1.4, 5.0, 3.5), Q(-1.6, 9.0, 3.4), r=0.6))
    ops.extend(bone_ops(Q(1.4, 4.6, 3.5), Q(1.8, 9.0, 3.4), r=0.6))
    # broken lid: two slabs, one leaning on the outer foot of the coffin, one on the floor in front
    L1 = rot_matrix(0, 0, 24) @ rot_matrix(-6, 5, 0)
    c1 = np.array([1.2, -19.3, H + 0.9])
    add(Displace(Box(c1, (4.6, 2.7, 0.75), 0.15, L1), rough, 0.2))
    add(Box(c1 + L1 @ np.array([0, 0, 0.75]), (3.8, 0.55, 0.4), 0.15, L1), 0.1)
    add(Box(c1 + L1 @ np.array([0.6, 0, 0.75]), (0.55, 1.9, 0.4), 0.15, L1), 0.1)
    for _ in range(26):  # rubble along the broken wall and round the lid
        near = rng.random() < 0.6
        x, y = (rng.uniform(4.0, 7.6), rng.uniform(-9, 0)) if near else (rng.uniform(-7, 7), rng.uniform(-21.5, -15))
        g = rng.uniform(0.6, 1.2)
        add(Box((x, y, H + 0.45 * g), (g, 0.8 * g, 0.75 * g), 0.15, rot_matrix(*rng.uniform(0, 90, 3))), 0.08)
    for (x0, y0), (x1, y1) in (((-10.5, -16.5), (-6.0, -19.0)), ((-9.5, -12.0), (-5.0, -10.2)), ((9.0, 17.0), (14.0, 15.6))):
        ops.extend(bone_ops((x0, y0, H + 0.8), (x1, y1, H + 0.9), r=0.6))
    ops.extend(skull_ops(np.array([-6.0, -14.6, H + 1.9]), yaw=-35, pitch=-8, scale=0.95))


def build(seed=1111):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    h = config.vox(config.fdm_pick(0.16, 0.165))
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    aim = _n((-0.10, -0.97, -0.20))
    hc = V(-2.6, -6.6, 20.0)
    sw = Sweep([hc - aim * 1.5, hc - aim * 5.0, V(-1.6, 3.2, 18.2), V(-0.6, 7.4, 13.0), V(-0.2, 10.6, 7.6), V(-3.0, 14.0, 5.4),
                V(-8.6, 14.2, 5.0), V(-13.0, 10.4, 4.7), V(-14.8, 4.8, 4.2), V(-14.8, -1.0, 3.5), V(-13.6, -6.2, 2.7)],
               [4.2, 4.5, 4.9, 5.1, 5.1, 5.0, 4.8, 4.5, 4.0, 3.2, 2.2],
               [(0, 0, 1), (0, 0.2, 1), (0, 0.7, 1), (0, 1, 0.6), (0, 0.8, 0.8), (0, 0.2, 1)] + [(0, 0, 1)] * 5)
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 33.0), h)
    f.apply_ops([("add", tb, 0.2) for tb in tube_chunks(sw.P, list(sw.r), 12, exact=True)])
    joints = sw.rings(0.78)
    relief(f, sw, joints, seed)
    ops = []
    for j0, j1 in zip(joints[1:-2], joints[2:-1]):  # two rows of warts on the back plates
        p, t, d, sd, r = sw.at(0.5 * (j0 + j1))
        for sg in (-1, 1):
            e = d * math.cos(0.5) + sd * sg * math.sin(0.5)
            ops.append(("add", Cone(p + e * r, p + e * (r + 1.5) + t * 0.5, 0.9, 0.5), 0.35))
    legs(ops, sw, joints, H)
    p, t, d, sd, r = sw.at(sw.L)  # two short tail prongs
    for sg in (-1, 1):
        for c in spike(p + sd * sg * 0.9, t + sd * sg * 0.35 + d * 0.35, 4.6, 1.0, config.fdm_pick(0.35, 0.55), bend=d * 0.3):
            ops.append(("add", c, 0.4))
    head(ops, hc, aim, sw.D[0])
    crypt(ops, H, rng)
    f.apply_ops(ops)
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2), f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    top = f.surface_point(hc, (0, 0, 1), t_max=9.0)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m = f.to_manifold()
    base, _ = textured_base(D, "flagstone", seed=seed)
    parts = sorted((base + m).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs cut off by the rim may be dropped
        if q.volume() > 0.5:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/carrion_crawler.py",
#  "items": [
#   {"id": "detail:carrion_crawler", "name": "Carrion Crawler", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/carrion_crawler.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves", "underdark", "urban"],
#     "features": ["eight tentacles", "eye stalks", "mandibles", "many legs", "segmented body"],
#     "gear": ["bones", "broken sarcophagus"],
#     "pose": ["reared up beside a broken sarcophagus, tentacles spread"],
#     "race": ["carrion crawler"],
#     "role": ["scavenger"],
#     "weapons": ["bite", "tentacles"]}}
#  ]}
# ///
