"""Amabie, Medium, 25 mm base: the sea spirit of Japanese folklore that rose glowing from the sea off Higo
in 1846 and foretold six years of good harvests, and an epidemic, telling people to draw its picture and
show it to the sick. It has a bird's beak, diamond-shaped eyes, long hair falling to the ground and a scaly
body that ends in three finned tails. It stands on a rock among breaking waves, its hair streaming down
over its shoulders to the rock, its three tails splayed beneath it.

Built directly as one signed-distance field in the 25 mm frame: a tapered, scaly body (scale rows cut as
staggered overlapping arcs), three tails curving out onto the rock each ending in a forked fluke with fin
rays, a round head with a pointed beak, diamond eyes and a brow ridge, and long hair in locks from the crown
down to the rock (which also carries the figure for printing); curling wave crests with foam round the
rock.

Base (rocky): a sea rock among waves.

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

META = {"name": "Amabie", "diam": 25.0, "size": "M", "height": 16.0, "color": (150, 176, 170)}
TAGS = {"category": "monster", "race": "amabie", "creature_type": "fey", "role": "prophet",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["bird beak", "diamond eyes", "long hair", "scales", "three tails"],
        "pose": "standing on a sea rock among waves"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=1846):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), config.vox(0.075))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- sea rock and waves
    f.add(Displace(Ellipsoid(np.array([0.0, 0.8, G + 0.4]), (6.0, 5.0, 2.1)), lambda X, Y, Z: 0.3 * nz(X * 0.5, Y * 0.5, Z * 0.5), 0.35), k=0.6)
    RT = G + 2.2
    for j in range(7):  # smooth, layered waves curling in toward the rock, lace foam on their crests
        a = math.radians(-150 + 45 * j + rng.uniform(-10, 10))
        rr = rng.uniform(8.0, 9.6)
        c = np.array([rr * math.cos(a), rr * math.sin(a), G + 0.05])
        tdir = np.array([-math.sin(a), math.cos(a), 0])
        inward = -_n(np.array([c[0], c[1], 0]))
        ang = math.degrees(math.atan2(tdir[1], tdir[0]))
        f.add(Ellipsoid(c, (2.7, 1.4, 0.6), rot_matrix(0, 0, ang)), k=0.6)  # broad swell
        f.add(Ellipsoid(c + inward * 0.35 + np.array([0, 0, 0.45]), (2.2, 0.85, 0.55), rot_matrix(0, 0, ang)), k=0.4)  # second layer
        crest = [c + tdir * t + inward * (0.65 + 0.12 * math.cos(t * 1.3)) + np.array([0, 0, 0.95 - 0.08 * t * t]) for t in np.linspace(-1.8, 1.8, 9)]
        f.add(Tube(crest, [0.38, 0.45, 0.5, 0.52, 0.52, 0.52, 0.5, 0.45, 0.38]), k=0.25)  # the crest rolling over
        lip = [q + inward * 0.45 + np.array([0, 0, -0.15]) for q in crest[2:-2]]
        f.add(Tube(lip, [rf(0.3)] * len(lip)), k=0.15)  # its curling lip
        if not config.FDM:
            for i in range(9):  # lace foam: shallow bubble dimples along the crest
                q = crest[1 + (i % 7)] + tdir * rng.uniform(-0.2, 0.2) + inward * rng.uniform(-0.25, 0.25) + np.array([0, 0, 0.5])
                f.sub(Sphere(q + np.array([0, 0, 0.12]), 0.24), k=0.04)
    # ---- three tails splayed on the rock
    hip = np.array([0.0, 0.5, RT + 2.0])
    for j, a in enumerate((-140, -40, 90)):  # splayed wide so the three "legs" read from the front
        r = math.radians(a)
        d = np.array([math.cos(r), math.sin(r), 0])
        L = 5.6 if j < 2 else 4.8
        end = hip + d * L + np.array([0, 0, -1.7])
        Q = spline([hip, hip + d * 1.9 + np.array([0, 0, -1.6]), hip + d * (L - 1.2) + np.array([0, 0, -2.05]), end], 4)
        n = len(Q)
        f.add(Tube(Q, [1.25 - 0.7 * i / (n - 1) for i in range(n)]), k=0.6)
        for i in range(1, n - 1, 2):  # scale bands on the tails
            f.add(Torus(Q[i], _n(Q[i + 1] - Q[i - 1]), 1.25 - 0.7 * i / (n - 1), 0.1), k=0.05)
        side = _n(np.cross(d, np.array([0, 0, 1.0])))
        up = np.array([0, 0, 1.0])
        ft = config.fdm_pick(0.3, 0.5)
        rays = []
        for k_ in range(7):  # fan-shaped fluke: rays spread over 110 degrees, tilted up a little
            t = (k_ - 3) / 3.0
            rd = _n(d * math.cos(t * 0.95) + side * math.sin(t * 0.95) + up * 0.25)
            rays.append(rd)
            f.add(Cone(end, end + rd * 1.9, rf(0.22), rf(0.15)), k=0.05)
        for k_ in range(6):  # webbing between the rays, short of their tips: a scalloped edge
            md = _n(rays[k_] + rays[k_ + 1])
            wd = _n(np.cross(up, md))
            M = np.stack([wd, np.cross(md, wd), md], 1)
            f.add(Ellipsoid(end + md * 0.85, (0.42, ft, 0.85), M), k=0.08)
    # ---- tapered scaly body
    body = Ellipsoid(np.array([0.0, 0.4, RT + 5.4]), (2.0, 1.75, 3.6))
    f.add(body, k=0.6)
    for row in range(9):  # staggered scale arcs all round, larger toward the tail
        z = RT + 3.0 + row * 0.62
        sc_ = 1.3 - 0.06 * row
        for i in range(-9, 10):
            a = (i + 0.5 * (row % 2)) * 0.33 * sc_
            if abs(a) > math.pi:
                continue
            rz = 1 - ((z - (RT + 5.4)) / 3.6) ** 2
            if rz <= 0.1:
                continue
            px = 2.0 * math.sqrt(rz) * math.sin(a)
            py = 0.4 - 1.75 * math.sqrt(rz) * math.cos(a)
            c = np.array([px, py, z])
            nrm = _n(np.array([math.sin(a), -math.cos(a), 0]))
            tz = _n(np.cross(nrm, np.array([-nrm[1], nrm[0], 0.0])) + 1e-6)
            if tz[2] < 0:
                tz = -tz
            M = np.stack([np.array([-nrm[1], nrm[0], 0.0]), nrm, tz], 1)
            f.add(Ellipsoid(c + nrm * 0.06 + np.array([0, 0, -0.2 * sc_]), (0.33 * sc_, config.fdm_pick(0.16, 0.2), 0.3 * sc_), M @ rot_matrix(-25, 0, 0)), k=0.05)  # shingled scale plate
    for sx in (-1, 1):  # lateral line down each flank
        ll = []
        for z in np.linspace(RT + 2.6, RT + 7.8, 9):
            rz = max(1 - ((z - (RT + 5.4)) / 3.6) ** 2, 0.05)
            ll.append(np.array([sx * 2.0 * math.sqrt(rz) + sx * 0.05, 0.4, z]))
        f.add(Tube(ll, [rf(0.18)] * len(ll)), k=0.08)
    # ---- head: round, pointed beak, diamond eyes, brow
    hc = np.array([0.0, 0.1, RT + 10.2])
    f.add(Cone(np.array([0, 0.3, RT + 8.4]), hc + np.array([0, 0.1, -1.2]), 1.15, 1.05), k=0.4)  # neck
    f.add(Ellipsoid(hc, (1.85, 1.75, 1.75)), k=0.3)
    bk = hc + np.array([0, -1.6, -0.35])
    f.add(Tube(spline([bk, bk + np.array([0, -1.3, -0.15]), bk + np.array([0, -2.2, -0.5]), bk + np.array([0, -2.5, -0.95])], 3),
               [0.62, 0.55, 0.47, 0.4, 0.33, rf(0.28), rf(0.24), rf(0.22), rf(0.2), rf(0.18)]), k=0.15)  # long beak, hooked at the tip
    f.add(Cone(bk + np.array([0, 0.1, -0.35]), bk + np.array([0, -1.1, -0.75]), 0.42, rf(0.16)), k=0.12)  # lower beak
    f.sub(Cone(bk + np.array([0, -0.2, -0.2]), bk + np.array([0, -1.4, -0.55]), 0.08), k=0.02)  # beak gape line
    for sx in (-1, 1):
        e = hc + np.array([sx * 0.8, -1.45, 0.35])
        f.add(Box(e, np.array([0.52, 0.22, 0.52]), 0.05, rot_matrix(0, 45, sx * 25)), k=0.05)  # large diamond eye
        f.sub(Sphere(e + np.array([sx * 0.05, -0.32, 0]), rf(0.22)), k=0.02)  # pupil
        f.add(Ellipsoid(hc + np.array([sx * 0.8, -1.3, 0.95]), (0.65, 0.25, 0.18), rot_matrix(0, sx * 12, 0)), k=0.08)  # brow
    HEAD_TOP = float(hc[2] + 1.75 - H)
    # ---- long hair: locks from the crown down over the shoulders and back to the rock
    for j in range(11):  # looser, wavy locks with gaps between them, some stopping short
        a = math.radians(-115 + 230 * j / 10 + 90 + rng.uniform(-6, 6))
        d = np.array([math.cos(a), math.sin(a), 0])
        if d[1] < -0.55:
            continue
        sd = np.array([-d[1], d[0], 0])
        zend = RT + (0.3 if j % 3 else rng.uniform(2.5, 4.0))
        pts = []
        for t in np.linspace(0, 1, 7):
            z = hc[2] + 1.3 + (zend - hc[2] - 1.3) * t
            rad = 1.2 + 2.2 * t ** 0.7 + 0.25 * t
            wob = 0.35 * math.sin(t * 9.0 + j) * t
            pts.append(np.array([0, 0.4 * t, 0]) + np.array([hc[0], hc[1], z]) + d * rad + sd * wob)
        Q = spline(pts, 3)
        f.add(Tube(Q, [max(0.5 - 0.15 * i / (len(Q) - 1), rf(0.3)) for i in range(len(Q))]), k=0.12)
    f.add(Ellipsoid(hc + np.array([0, 0.4, 1.1]), (1.8, 1.7, 1.0)), k=0.3)  # hair crown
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
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/amabie.py",
#  "items": [
#   {"id": "detail:amabie", "name": "Amabie", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/amabie.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["coast", "water"],
#     "features": ["bird beak", "diamond eyes", "long hair", "scales", "three tails"],
#     "origin": ["japanese"],
#     "pose": ["standing on a sea rock among waves"],
#     "race": ["amabie"],
#     "role": ["prophet"]}}
#  ]}
# ///
