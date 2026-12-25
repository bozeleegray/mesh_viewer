"""Mikoshi-nyudo, Medium, 25 mm base: the looking-over monk of Japanese folklore, a shaven-headed priest
who appears at night by walls and fences; the more one looks up at him, the taller he grows, his neck
stretching up to peer down over the top of whatever the traveller hides behind. He stands behind a bamboo
fence, his robe and short body ordinary, but his neck rises in a long, sinuous S high over the fence, his big
bald head hanging down over the top to leer at the viewer with a wide grin and bulging eyes.

Built directly as one signed-distance field in the 25 mm frame: a bamboo fence (posts, horizontal rails,
vertical culms with nodes, bindings); the monk behind it (robe with a kesa, sleeves, hands gripping the top
rail), a long sinuous neck with throat folds rising from his collar and arching over, a big bald head
(heavy brow, bulging eyes, broad nose, wide grin with teeth, long earlobes) hanging down on the near side.

Base (earth): a lane beside the fence.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Dress, Torus
from detailed.undead import Tube, spline

META = {"name": "Mikoshi-nyudo", "diam": 25.0, "size": "M", "height": 21.0, "color": (140, 120, 100)}
TAGS = {"category": "monster", "race": "mikoshi-nyudo", "creature_type": "fey", "role": "omen",
        "weapons": [], "gear": ["kesa"], "armor": "none",
        "features": ["stretching neck", "bald monk", "leering grin", "peers over fences"],
        "pose": "behind a bamboo fence, neck arching over to leer down"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=6262):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 22.5), config.vox(0.075))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    fp = config.fdm_pick
    # ---- bamboo fence across the base: uneven culms, a few leaning, a gap with a broken culm, a lantern on the gate post
    fy = 0.0
    FH = 9.0
    for x in (-9.0, 0.0):
        f.add(Cone(np.array([x, fy, G - 0.4]), np.array([x, fy, G + FH + 0.6]), 0.65, 0.6), k=0.1)  # posts
    gp = np.array([9.0, fy, G])  # the taller gate post, with a lantern hung from an arm
    f.add(Cone(gp - np.array([0, 0, 0.4]), gp + np.array([0, 0, FH + 2.6]), 0.75, 0.66), k=0.1)
    arm = [gp + np.array([0, 0, FH + 2.0]), gp + np.array([0, -1.4, FH + 2.1])]
    f.add(Tube(arm, [fp(0.3, 0.45)] * 2), k=0.08)
    lc = arm[1] + np.array([0, 0, -1.6])
    f.add(Cone(arm[1], lc + np.array([0, 0, 0.9]), rf(0.15), rf(0.15)), k=0.03)  # cord
    f.add(Ellipsoid(lc, (0.75, 0.75, 0.95)), k=0.05)  # paper lantern
    for dz in (-0.55, -0.18, 0.18, 0.55):
        f.add(Torus(lc + np.array([0, 0, dz]), (0, 0, 1.0), 0.75 * math.sqrt(1 - (dz / 0.95) ** 2), fp(0.12, 0.22)), k=0.03)  # its hoops
    for dz in (-0.95, 0.95):
        f.add(Cone(lc + np.array([0, 0, dz * 0.9]), lc + np.array([0, 0, dz * 1.1]), 0.42, 0.42), k=0.04)
    for z in (G + 2.5, G + 6.0, G + FH - 0.3):
        f.add(Cone(np.array([-10.5, fy - 0.7, z]), np.array([10.5, fy - 0.7, z]), fp(0.35, 0.5), fp(0.35, 0.5)), k=0.08)  # rails
    for x in np.arange(-10.0, 10.5, fp(0.85, 1.2)):  # vertical culms
        if -5.3 < x < -3.9:
            continue  # a gap where culms have fallen out
        h = FH - rng.uniform(0.0, 1.1)
        lean = np.array([rng.uniform(-0.25, 0.25), 0, 0]) if rng.uniform() < 0.3 else np.zeros(3)
        top = np.array([x, fy, G + h]) + lean * h * 0.15
        f.add(Cone(np.array([x, fy, G - 0.4]), top, fp(0.36, 0.5), fp(0.34, 0.48)), k=0.04)
        for z in np.arange(G + 1.5, G + h - 0.3, 2.2):
            t = (z - G) / h
            f.add(Torus(np.array([x, fy, z]) + lean * h * 0.15 * t, (0, 0, 1.0), fp(0.36, 0.5), fp(0.1, 0.18)), k=0.02)  # nodes
    bx = -3.85  # a broken culm in the gap, snapped off with a splintered top
    f.add(Cone(np.array([bx, fy, G - 0.4]), np.array([bx, fy, G + 3.6]), fp(0.36, 0.5), fp(0.35, 0.5)), k=0.04)
    for j in range(4):
        a_ = j * math.pi / 2 + 0.4
        q = np.array([bx + 0.18 * math.cos(a_), fy + 0.18 * math.sin(a_), G + 3.5])
        f.add(Cone(q, q + np.array([0.1 * math.cos(a_), 0.1 * math.sin(a_), rng.uniform(0.5, 1.1)]), fp(0.18, 0.28), rf(0.12)), k=0.03)
    top_piece = np.array([bx - 1.4, fy - 1.6, G + 0.3])
    f.add(Cone(top_piece, top_piece + np.array([2.4, -1.2, 0.1]), fp(0.34, 0.5), fp(0.34, 0.5)), k=0.05)  # the snapped-off length lying on the ground
    for x in (-9.0, 0.0, 9.0):
        for z in (G + 2.5, G + 6.0, G + FH - 0.3):
            f.add(Torus(np.array([x, fy - 0.4, z]), (1.0, 0, 0.3), 0.55, fp(0.15, 0.22)), k=0.03)  # bindings
    # ---- the monk behind the fence: robe folds, a kesa strap, a rosary looped over one hand, his straw hat fallen behind
    mx, my = 1.5, 3.4
    f.add(Dress((mx, my), 2.2, 1.8, G + 8.0, G + 0.0, flare=0.12, folds=(0.2, 12), hem_amp=0.12, bead=0.3, seed=seed), k=0.2)
    ch = np.array([mx, my, G + 9.2])
    f.add(Ellipsoid(ch, (2.3, 1.7, 1.9)), k=0.6)
    for j in range(6):  # deep robe folds falling from the chest
        a_ = math.radians(-150 + 50 * j + rng.uniform(-8, 8))
        r0 = np.array([mx + 2.0 * math.cos(a_), my + 1.6 * math.sin(a_), G + 8.0])
        r1 = np.array([mx + 3.0 * math.cos(a_ + 0.05), my + 2.5 * math.sin(a_ + 0.05), G + 0.6])
        f.add(Tube([r0, (r0 + r1) / 2 + np.array([math.cos(a_) * 0.2, math.sin(a_) * 0.2, 0]), r1], [0.4, rng.uniform(0.45, 0.6), 0.55]), k=0.6)
    f.add(Tube([ch + np.array([1.8, -1.0, 1.0]), ch + np.array([-1.2, -1.5, -1.6])], [0.45, 0.45]), k=0.15)  # kesa strap
    for sx in (-1, 1):  # arms forward, hands gripping the top rail
        sh = ch + np.array([sx * 2.1, 0, 0.6])
        hd = np.array([mx + sx * 2.0, fy - 0.3, G + FH - 0.1])
        f.add(Tube([sh, sh + np.array([sx * 0.4, -1.4, -0.5]), hd], [0.8, 0.65, 0.48]), k=0.3)
        f.add(Ellipsoid(sh + np.array([sx * 0.4, -0.9, -1.3]), (0.7, 0.9, 1.2)), k=0.3)  # sleeve
        f.add(Ellipsoid(hd + np.array([0, -0.2, 0.25]), (0.55, 0.5, 0.45)), k=0.15)
        for j in range(4):
            f.add(Cone(hd + np.array([-0.3 + 0.2 * j, -0.4, 0.3]), hd + np.array([-0.3 + 0.2 * j, -0.75, -0.25]), rf(0.2), rf(0.18)), k=0.04)  # fingers over the rail
        if sx < 0:  # a rosary looped over this wrist, hanging down the near side of the fence
            loop = [hd + np.array([-0.5 + 1.1 * t / math.pi, -0.75 - 0.15 * math.sin(t), 0.1 - 2.2 * math.sin(t)]) for t in np.linspace(0, math.pi, 13)]
            for q in loop:
                f.add(Sphere(q, fp(0.28, 0.4)), k=0.06)  # beads, hanging in a swag from the wrist
            f.add(Tube(loop, [rf(0.12)] * len(loop)), k=0.03)
            tas = loop[6] + np.array([0, 0, -0.35])
            f.add(Cone(tas, tas + np.array([0, 0, -1.0]), 0.3, 0.42), k=0.08)  # its tassel
    hat = np.array([4.8, 6.6, G + 0.2])
    f.add(Cone(hat, hat + _n(np.array([0.3, 0.4, 1.0])) * 1.2, 2.3, 0.3), k=0.15)  # his straw hat, fallen behind him
    # ---- the long sinuous neck: tapering toward the head, creased at its bends, an Adam's apple, cords down the throat
    nk = spline([ch + np.array([0, -0.3, 1.4]), ch + np.array([0.6, 0.4, 5.0]), ch + np.array([-0.8, -0.6, 9.0]),
                 np.array([0.0, fy - 1.2, G + 19.0]), np.array([-0.6, fy - 3.4, G + 17.2])], 5)
    nn = len(nk)
    nr_ = [1.05 - 0.33 * i / (nn - 1) for i in range(nn)]
    f.add(Tube(nk, nr_), k=0.3)
    for i in range(2, nn - 2):
        d = _n(nk[i + 1] - nk[i - 1])
        cur = (nk[i + 1] - nk[i]) - (nk[i] - nk[i - 1])
        if np.linalg.norm(cur) < 1e-3:
            continue
        inner = _n(cur - np.dot(cur, d) * d)  # the inside of the bend, where the skin bunches
        side = np.cross(d, inner)
        if i % 2 == 0:
            arc = [nk[i] + (inner * math.cos(t) + side * math.sin(t)) * (nr_[i] + 0.05) for t in np.linspace(-1.0, 1.0, 7)]
            f.sub(Tube(arc, [fp(0.12, 0.17)] * 7), k=0.04)  # a crease
            arc2 = [nk[i] + d * 0.32 + (inner * math.cos(t) + side * math.sin(t)) * (nr_[i] + 0.02) for t in np.linspace(-0.8, 0.8, 6)]
            f.add(Tube(arc2, [fp(0.14, 0.2)] * 6), k=0.06)  # the fold of skin between creases
    th_dir = []
    for i in range(nn):  # the throat: the underside of the arching neck
        d = _n(nk[min(i + 1, nn - 1)] - nk[max(i - 1, 0)])
        down = np.array([0, -0.4, -1.0])
        th_dir.append(_n(down - np.dot(down, d) * d))
    for sx in (-1, 1):  # neck cords
        sideax = [_n(np.cross(_n(nk[min(i + 1, nn - 1)] - nk[max(i - 1, 0)]), th_dir[i])) for i in range(nn)]
        cord = [nk[i] + (th_dir[i] * 0.55 + sideax[i] * sx * 0.65) * nr_[i] for i in range(nn // 2, nn - 1)]
        f.add(Tube(cord, [fp(0.2, 0.28)] * len(cord)), k=0.15)
    ia = nn - 4
    f.add(Ellipsoid(nk[ia] + th_dir[ia] * nr_[ia] * 0.85, (0.4, 0.4, 0.45)), k=0.2)  # Adam's apple
    # big bald head hanging down over the near side: gaunt, heavy-lidded, staring, an ominous grin
    hc = nk[-1] + np.array([0, -1.0, -1.4])
    Rh = rot_matrix(25, 0, 0)
    f.add(Ellipsoid(hc, (1.85, 1.8, 2.1), Rh), k=0.3)
    fy_ = hc[1] - 1.7
    f.add(Ellipsoid(np.array([hc[0], fy_ + 0.35, hc[2] + 0.75]), (1.7, 0.5, 0.45)), k=0.25)  # heavy brow
    for sx in (-1, 1):
        f.sub(Ellipsoid(hc + np.array([sx * 1.55, -0.6, 0.55]), (0.45, 0.7, 0.6)), k=0.25)  # hollow temple
        f.sub(Ellipsoid(np.array([hc[0] + sx * 1.0, fy_ + 0.75, hc[2] - 0.75]), (0.45, 0.4, 0.5)), k=0.2)  # sunken cheek
        f.add(Ellipsoid(np.array([hc[0] + sx * 1.15, fy_ + 0.55, hc[2] - 0.15]), (0.45, 0.3, 0.32)), k=0.12)  # sharp cheekbone
        e = np.array([hc[0] + sx * 0.72, fy_ + 0.35, hc[2] + 0.2])
        f.sub(Ellipsoid(e, (0.55, 0.42, 0.42)), k=0.12)  # deep socket
        f.add(Sphere(e + np.array([0, 0.12, 0]), 0.38), k=0.04)  # staring eye
        f.sub(Sphere(e + np.array([0, -0.26, -0.08]), fp(0.17, 0.2)), k=0.02)  # pupil
        f.add(Ellipsoid(e + np.array([0, -0.05, 0.22]), (0.52, 0.3, 0.24), rot_matrix(0, -sx * 8, 0)), k=0.06)  # heavy upper lid, half closed
        f.add(Ellipsoid(e + np.array([0, -0.1, -0.33]), (0.45, 0.2, 0.14)), k=0.06)  # baggy lower lid
        f.add(Ellipsoid(hc + np.array([sx * 1.85, 0.3, -0.5]), (fp(0.35, 0.46), 0.6, 1.2)), k=0.2)  # long earlobe
    f.add(Cone(np.array([hc[0], fy_ + 0.2, hc[2] - 0.1]), np.array([hc[0], fy_ - 0.3, hc[2] - 0.7]), 0.3, 0.48), k=0.2)  # long nose
    mc = np.array([hc[0], fy_ + 0.45, hc[2] - 1.25])
    grin = [mc + np.array([x, 0.1 * abs(x), 0.35 * (x / 1.2) ** 2]) for x in (-1.2, -0.6, 0.0, 0.6, 1.2)]
    f.sub(Tube(grin, [0.18, 0.3, 0.33, 0.3, 0.18]), k=0.05)  # thin, wide grin
    for x in (-0.6, -0.2, 0.2, 0.6):
        f.add(Box(mc + np.array([x, 0.15, 0.1 + 0.35 * (x / 1.2) ** 2]), np.array([fp(0.17, 0.2), 0.25, 0.25]), 0.05), k=0.02)  # teeth
    HEAD_TOP = float(max(p[2] for p in nk) + 1.05 - H)
    # ---- a startled traveller's dropped lantern on the near side, its pole lying beside it
    dl = np.array([-3.2, -6.6, G + 0.72])
    da = _n(np.array([1.0, 0.35, 0.0]))
    f.add(Ellipsoid(dl, (0.95, 0.72, 0.72), np.column_stack([da, np.array([-da[1], da[0], 0]), np.array([0, 0, 1.0])])), k=0.1)  # paper lantern on its side
    for k_ in (-0.55, -0.18, 0.18, 0.55):
        f.add(Torus(dl + da * k_, da, 0.72 * math.sqrt(1 - (k_ / 0.95) ** 2), fp(0.12, 0.22)), k=0.03)
    for k_ in (-0.92, 0.92):
        f.add(Cone(dl + da * k_, dl + da * k_ * 1.15, 0.4, 0.4), k=0.04)
    f.add(Cone(dl + da * 1.1, dl + da * 1.1 + np.array([2.6, -1.0, -0.4]), fp(0.22, 0.4), fp(0.22, 0.4)), k=0.05)  # the pole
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
    """Top of the arching neck above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mikoshi_nyudo.py",
#  "items": [
#   {"id": "detail:mikoshi_nyudo", "name": "Mikoshi-nyudo", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/mikoshi_nyudo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["bald monk", "leering grin", "peers over fences", "stretching neck"],
#     "gear": ["kesa"],
#     "origin": ["japanese"],
#     "pose": ["behind a bamboo fence, neck arching over to leer down"],
#     "race": ["mikoshi-nyudo"],
#     "role": ["omen"]}}
#  ]}
# ///
