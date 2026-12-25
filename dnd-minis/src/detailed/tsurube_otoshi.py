"""Tsurube-otoshi, Medium, 25 mm base: the well-bucket drop of Japanese folklore, a huge disembodied head
that lurks in the crown of a tall roadside tree and drops down on a rope of its own hair, like a bucket
falling into a well, onto travellers passing beneath, to snatch them up or eat them. Shown hanging from a
crooked pine branch by its long, twisted hair, swinging down toward the road with a wild-eyed grin full of
teeth. A traveller's straw hat lies dropped on the roots below.

Built directly as one signed-distance field in the 25 mm frame: a gnarled pine trunk with pine-plate bark,
buttress roots, a crooked branch and layered needle pads; a huge head hanging low and tilted (knotted brows,
forehead wrinkles, bulging eyes with heavy lids and crow's feet, a bulbous nose, big ears, nasolabial folds,
jowls, a wide deep grin with teeth and a lolling tongue) under a draped mass of hair, on an uneven rope of nine
hair locks twisted loosely round each other and the branch, with stray strands; a dropped straw hat with a
chin cord.

FDM: every surface grows by 0.2 mm.

Base (earth): a forest road under the tree.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Tsurube-otoshi", "diam": 25.0, "size": "M", "height": 21.0, "color": (150, 120, 96)}
TAGS = {"category": "monster", "race": "tsurube-otoshi", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["giant head", "hangs by its hair", "grinning teeth", "lurks in trees"],
        "pose": "dropping from a pine branch on a rope of hair"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _plate_bark(tc, nz, depth=0.15):
    """Pine-plate bark round the vertical axis through tc: vertical fissures between columns of plates, each
    column broken by staggered horizontal cracks, the plates slightly domed, with fine noise on top."""
    def fn(X, Y, Z):
        th = np.arctan2(Y - tc[1], X - tc[0])
        u = 4.0 * th / math.pi * 2 + 0.7 * nz(X * 0.8, Y * 0.8, Z * 0.35)  # 8 columns round the trunk
        col = np.floor(u)
        fu = np.abs(u - col - 0.5) * 2  # 0 mid-plate, 1 in a fissure
        v = Z * (0.8 + 0.25 * np.sin(col * 1.7)) + 0.37 * col + 0.6 * nz(X * 0.7 + 3, Y * 0.7, Z * 0.5)
        fv = np.abs(v - np.floor(v) - 0.5) * 2
        g = np.maximum(np.clip((fu - 0.4) / 0.6, 0, 1), np.clip((fv - 0.55) / 0.45, 0, 1)) ** 2
        dome = 0.0
        return depth * g + dome + 0.04 * nz(X * 2.5, Y * 2.5, Z * 2.5) - 0.05
    return fn


def build(seed=6619):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 24.5), config.vox(0.086))
    nz = Noise3(0.5, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    bark = lambda X, Y, Z: 0.13 * nz(X * 1.4, Y * 1.4, Z * 0.5) + 0.05 * nz(X * 4, Y * 4, Z * 4)
    # ---- crooked pine trunk with pine-plate bark and buttress roots
    tc = np.array([5.6, 5.0])
    trunk = spline([np.array([tc[0], tc[1], G - 0.5]), np.array([tc[0] - 0.3, tc[1] + 0.2, G + 7.0]),
                    np.array([tc[0] + 0.4, tc[1] - 0.3, G + 14.0]), np.array([tc[0] - 0.2, tc[1] + 0.3, G + 20.6])], 5)
    nT = len(trunk)
    f.add(Displace(Tube(trunk, [2.15 - 0.9 * i / (nT - 1) for i in range(nT)]), _plate_bark(tc, nz), 0.26), k=0.3)
    for a in (-150, -80, -10, 60, 140):
        r = math.radians(a + rng.uniform(-10, 10))
        d = np.array([math.cos(r), math.sin(r), 0])
        p0 = np.array([tc[0], tc[1], G + 2.4]) + d * 1.4
        L = rng.uniform(3.0, 4.6)
        Q = spline([p0, p0 + d * L * 0.5 + np.array([0, 0, -1.7]), p0 + d * L + np.array([0, 0, -2.5])], 3)
        f.add(Displace(Tube(Q, [1.0, 0.85, 0.7, 0.55, 0.45, 0.4, 0.36]), bark, 0.15), k=0.7)
    # crooked branch reaching out over the road
    br = spline([np.array([tc[0] - 0.3, tc[1], G + 16.5]), np.array([2.0, 3.2, G + 18.3]), np.array([-1.5, 0.6, G + 18.0]),
                 np.array([-4.6, -1.0, G + 19.2])], 4)
    nB = len(br)
    f.add(Displace(Tube(br, [1.05 - 0.55 * i / (nB - 1) for i in range(nB)]), bark, 0.12), k=0.4)
    # foliage: layered pine pads (flat clouds of needles) on short twigs, each with a bristling rim
    needles = lambda X, Y, Z: 0.11 * nz(X * 2.6, Y * 2.6, Z * 1.4) + 0.035 * nz(X * 6, Y * 6, Z * 3)
    pads = [(br[-1] + np.array([-0.6, -0.4, 0.5]), 2.1), (br[nB // 2] + np.array([0.3, -0.5, 1.2]), 1.6),
            (trunk[-1] + np.array([0.0, 0.0, 0.6]), 2.3), (trunk[-1] + np.array([-1.3, 0.8, -1.6]), 1.5),
            (trunk[int(nT * 0.78)] + np.array([1.6, 0.6, 0.0]), 1.5)]
    for c, s_ in pads:
        f.add(Displace(Ellipsoid(c, (s_, s_ * 0.85, 0.62)), needles, 0.16), k=0.2)  # pad
        f.add(Displace(Ellipsoid(c + np.array([0.15, 0.1, 0.45]), (s_ * 0.6, s_ * 0.5, 0.5)), needles, 0.16), k=0.2)  # upper tier
    for (c, _), p in zip(pads[:2], (br[-1], br[nB // 2])):  # twigs from the branch into the pads
        f.add(Tube([p, c], [0.45, 0.3]), k=0.15)
    # ---- the head: huge, hanging low over the road, tilted to leer down at the traveller
    hc = np.array([-1.8, -2.0, G + 7.7])
    Rh = rot_matrix(-20, 14, 16)
    S = 1.25  # scale of the face relative to the first build
    HS = 3.2 * S
    F = lambda x, y, z: hc + Rh @ (np.array([x, y, z]) * S)
    Rl = lambda rx=0, ry=0, rz=0: Rh @ rot_matrix(rx, ry, rz)
    f.add(Ellipsoid(hc, np.array([1.0, 0.92, 1.12]) * HS, Rh), k=0.3)  # cranium
    f.add(Ellipsoid(F(0, -0.7, -1.9), np.array([0.92, 0.75, 0.62]) * HS, Rh), k=0.8)  # jowls and jaw
    fy = -0.92 * 3.2
    for sx in (-1, 1):  # knotted, arched brows meeting over the nose
        f.add(Ellipsoid(F(sx * 1.15, fy + 0.4, 1.2), np.array([1.25, 0.55, 0.42]) * S, Rl(-10, 0, sx * -6) @ rot_matrix(0, sx * -14, 0)), k=0.3)
    f.add(Ellipsoid(F(0, fy + 0.3, 0.95), np.array([0.5, 0.45, 0.38]) * S, Rh), k=0.25)  # knot between the brows
    for i, dz in enumerate((1.75, 2.15, 2.55)):  # forehead wrinkles
        f.sub(Ellipsoid(F(0, fy + 0.25 + 0.18 * i, dz), np.array([1.9 - 0.25 * i, 0.12, 0.09]) * S, Rl(-10 - 6 * i, 0, 0)), k=0.06)
    for sx in (-1, 1):
        e = F(sx * 1.2, fy + 0.35, 0.45)
        f.sub(Ellipsoid(e, np.array([0.85, 0.6, 0.62]) * S, Rh), k=0.12)  # socket
        f.add(Sphere(e + Rh @ np.array([0, 0.25, 0]) * S, 0.62 * S), k=0.04)  # bulging eye
        f.sub(Sphere(e + Rh @ np.array([-sx * 0.1, -0.33, -0.12]) * S, rf(0.26)), k=0.03)  # pupil, rolled down
        f.add(Ellipsoid(F(sx * 1.2, fy + 0.15, 0.95), np.array([0.8, 0.3, 0.22]) * S, Rl(0, sx * -12, 0)), k=0.08)  # heavy lid
        f.add(Ellipsoid(F(sx * 1.25, fy + 0.3, -0.15), np.array([0.7, 0.3, 0.2]) * S, Rl(0, sx * 10, 0)), k=0.1)  # eye bag
        for j in range(3):  # crow's feet fanning from the outer corner
            a = math.radians(-35 + 35 * j)
            c0 = F(sx * 2.2, fy + 0.75, 0.45 + 0.5 * math.sin(a))
            f.sub(Ellipsoid(c0, np.array([0.5, 0.1, 0.07]) * S, Rl(0, -sx * math.degrees(a), sx * 20)), k=0.04)
        f.add(Ellipsoid(F(sx * 3.05, -0.1, 0.0), np.array([0.42, 0.85, 1.15]) * S, Rh), k=0.25)  # ear
        f.add(Ellipsoid(F(sx * 1.85, fy + 0.6, -0.95), np.array([0.95, 0.6, 0.8]) * S, Rh), k=0.4)  # cheek
        f.add(Tube([F(sx * 0.8, fy + 0.1, -0.6), F(sx * 1.6, fy + 0.35, -1.4), F(sx * 2.15, fy + 0.65, -1.95)],
                   [0.22 * S, 0.26 * S, 0.2 * S]), k=0.15)  # nasolabial fold
    f.add(Ellipsoid(F(0, fy - 0.2, -0.35), np.array([0.78, 0.72, 0.82]) * S, Rh), k=0.3)  # bulbous nose
    for sx in (-1, 1):
        f.sub(Sphere(F(sx * 0.32, fy - 0.55, -0.85), 0.24 * S), k=0.04)  # nostrils
    # a wide, deep grin with teeth and a lolling tongue
    mc = F(0, fy + 0.45, -1.95)
    f.sub(Ellipsoid(mc, np.array([2.5, 1.35, 0.95]) * S, Rl(0, 0, 0)), k=0.12)
    for row, dz in ((1, 0.55), (-1, -0.55)):
        for x in np.linspace(-1.85, 1.85, 7):
            zc = dz + row * 0.15 * (x / 1.9) ** 2  # the grin curves up at the corners
            ctr = mc + Rh @ (np.array([x, 0.45 - 0.35 * abs(x) / 1.9, zc - 0.08 * row]) * S)
            f.add(Box(ctr, np.array([0.24, 0.3, 0.3]) * S, 0.09, Rh), k=0.04)
    for sx in (-1, 1):
        f.add(Ellipsoid(mc + Rh @ (np.array([sx * 2.45, 0.2, 0.3]) * S), np.array([0.45, 0.42, 0.38]) * S, Rh), k=0.15)  # grin corners
    f.add(Ellipsoid(mc + Rh @ (np.array([0, 0.75, -0.95]) * S), np.array([2.2, 0.45, 0.32]) * S, Rh), k=0.15)  # heavy lower lip
    tq = [mc + Rh @ (np.array([0.3, 0.4, -0.3]) * S), mc + Rh @ (np.array([0.45, -0.25, -0.95]) * S),
          mc + Rh @ (np.array([0.55, -0.55, -1.9]) * S), mc + Rh @ (np.array([0.5, -0.35, -2.6]) * S)]
    Qt = spline(tq, 4)
    nt = len(Qt)
    for i in range(nt):  # the tongue: a broad flattened strap lolling over the lower lip
        w = 0.62 - 0.12 * i / (nt - 1)
        f.add(Ellipsoid(Qt[i], np.array([w, 0.28, 0.4]) * S, Rh), k=0.12)
    f.sub(Tube([Qt[1] + Rh @ np.array([0, -0.3 * S, 0]), Qt[nt - 2] + Rh @ np.array([0, -0.3 * S, 0])], [0.08, 0.08]), k=0.04)  # tongue groove
    # draped mass of hair over the back and top of the skull, with strand grooves
    strands = lambda X, Y, Z: 0.07 * nz(X * 4.0, Y * 4.0, Z * 0.9) + 0.03 * nz(X * 9, Y * 9, Z * 3)
    f.add(Displace(Ellipsoid(hc + Rh @ np.array([0, 0.55, 0.45]) * S, np.array([1.04, 0.86, 1.02]) * HS, Rh), strands, 0.11), k=0.35)
    crown = F(0, 0.3, 0.98 * 3.2)
    for j in range(13):  # locks hugging the skull, falling past the ears to a ragged fringe
        a = math.radians(-40 + 260 * j / 12) + rng.uniform(-0.08, 0.08)
        d = np.array([math.cos(a), math.sin(a), 0])
        if d[1] < -0.55:
            continue  # keep the face clear
        p0 = crown + Rh @ (d * 0.6)
        p1 = hc + Rh @ (d * HS * 1.0 + np.array([0, 0.15 * HS, 0.55 * HS]))
        p2 = hc + Rh @ (d * HS * 1.03 + np.array([0, 0.2 * HS, -0.05 * HS]))
        p3 = hc + Rh @ (d * HS * 0.88 + np.array([0, 0.2 * HS, -0.5 * HS])) + d * rng.uniform(0.0, 0.25) + np.array([0, 0, -rng.uniform(0.0, 0.5)])
        Q = spline([p0, p1, p2, p3], 4)
        f.add(Tube(Q, list(np.linspace(0.62, 0.45, len(Q)))), k=0.4)
    # rope of hair: an uneven mass of locks twisted loosely together up to the branch, wrapped round it
    hook = br[int(nB * 0.62)]
    for j in range(9):
        a0 = j * 2 * math.pi / 9 + rng.uniform(-0.3, 0.3)
        tw = rng.uniform(1.4, 2.2) * math.pi
        r_lock = rng.uniform(0.32, 0.5)
        wob = rng.uniform(0, 2 * math.pi)
        pts = []
        for t in np.linspace(0, 1, 11):
            c = crown + (hook - crown) * t
            rr = (1.15 - 0.6 * t) * (1.0 if t < 0.92 else 1.5) * (1 + 0.18 * math.sin(7 * t + wob))
            a = a0 + t * tw
            pts.append(c + np.array([rr * math.cos(a), rr * math.sin(a), 0]) + np.array([0, 0, -0.3 * (1 - t) ** 2]))
        Q = spline(pts, 3)
        f.add(Displace(Tube(Q, [r_lock * (1.15 - 0.3 * i / (len(Q) - 1)) for i in range(len(Q))]), strands, 0.11), k=0.14)
    f.add(Torus(hook, _n(br[int(nB * 0.62) + 1] - br[int(nB * 0.62) - 1]), 0.95, 0.45), k=0.15)  # wrap round the branch
    for j in range(5):  # stray strands peeling off the rope and blowing loose
        t0 = 0.15 + 0.16 * j
        c = crown + (hook - crown) * t0
        a = rng.uniform(0, 2 * math.pi)
        d = np.array([math.cos(a), math.sin(a), rng.uniform(-0.6, 0.2)])
        Q = spline([c, c + d * 1.0 + np.array([0, 0, 0.3]), c + d * 1.9 + np.array([0.2, 0, -0.5])], 3)
        f.add(Tube(Q, list(np.linspace(rf(0.3), rf(0.3), len(Q)))), k=0.1)
    HEAD_TOP = float(max(p[2] for p in trunk) + 3.0 - H)
    # ---- the traveller's dropped straw hat: woven rings, radial ribs, a knob and a chin cord
    kc = np.array([-4.2, -7.3, G + 0.35])
    kn = _n(np.array([0.25, -0.2, 1.0]))
    ku = _n(np.cross(kn, np.array([0, 1.0, 0])))
    kv = _n(np.cross(kn, ku))
    f.add(_FlatEllipse(kc, ku, kv, kn, 2.8, 2.8, 0.32), k=0.1)
    f.add(Cone(kc, kc + kn * 1.4, 1.6, 0.3), k=0.2)
    for r in np.arange(0.7, 2.7, 0.36):  # coiled straw
        f.add(Torus(kc + kn * (0.3 + max(0.0, 1.6 - r) * 0.7 * (r < 1.6)), kn, r, 0.1), k=0.02)
    for j in range(16):  # radial ribs
        a = j * 2 * math.pi / 16
        d = math.cos(a) * ku + math.sin(a) * kv
        f.add(Tube([kc + kn * 0.32 + d * 1.6, kc + kn * 0.32 + d * 2.75], [0.1, 0.1]), k=0.02)
    f.add(Sphere(kc + kn * 1.4, 0.35), k=0.1)  # knob
    c0, c1 = kc + kn * 0.2 + ku * 2.5, kc + kn * 0.2 - ku * 2.5
    Qc = spline([c0, c0 + np.array([0.6, -1.4, -0.35]), (c0 + c1) / 2 + np.array([0.0, -3.2, -0.35]),
                 c1 + np.array([-0.6, -1.4, -0.35]), c1], 4)
    Qc = [q for q in Qc if np.hypot(q[0], q[1]) < R_top - 0.9]
    Qc = [np.array([q[0], q[1], max(q[2], G + 0.05)]) for q in Qc]
    f.add(Tube(Qc, [rf(0.32)] * len(Qc)), k=0.06)  # chin cord trailing on the road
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
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the pine's crown tuft above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tsurube_otoshi.py",
#  "items": [
#   {"id": "detail:tsurube_otoshi", "name": "Tsurube-otoshi", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/tsurube_otoshi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest"],
#     "features": ["giant head", "grinning teeth", "hangs by its hair", "lurks in trees"],
#     "origin": ["japanese"],
#     "pose": ["dropping from a pine branch on a rope of hair"],
#     "race": ["tsurube-otoshi"],
#     "role": ["ambusher"]}}
#  ]}
# ///
