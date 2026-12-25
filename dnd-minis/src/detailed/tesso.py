"""Tesso, Medium, 25 mm base: the iron rat of Japanese folklore, the vengeful spirit of the monk Raigo of Mii-dera,
who starved himself to death in rage and returned as a giant rat with teeth of iron and a body of stone, leading
eighty-four thousand rats to devour the sutras and Buddhist statues of the rival Enryaku-ji. It crouches on a heap
of torn sutra scrolls in a temple, gnawing a scroll held in its forepaws, a monk's rosary still about its neck,
while smaller rats swarm over the scrolls around it.

Built directly as one signed-distance field in the 25 mm frame: a huge rat with a hunched, stony body, coarse
fur ridges, heavy haunches, a long scaly tail curling round the base, clawed forepaws gripping a scroll, a long
snout with whiskers, round ears, beady eyes and great iron incisors; a prayer-bead rosary on its neck; a heap of
unrolled sutra scrolls with wooden rollers; a toppled wooden sutra box; four smaller rats.

Base (flagstone): a temple floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Tesso", "diam": 25.0, "size": "M", "height": 13.0, "color": (110, 100, 95)}
TAGS = {"category": "monster", "race": "tesso", "creature_type": "monstrosity", "role": "vengeful spirit",
        "weapons": [], "gear": ["rosary"], "armor": "none",
        "features": ["giant rat", "iron teeth", "rat swarm", "torn sutras"],
        "pose": "crouched on a heap of sutra scrolls gnawing one"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _frame(d):
    """Rotation whose local y axis is along d (local x horizontal)."""
    v = _n(d)
    u = np.cross(v, (0, 0, 1.0))
    u = _n(u) if np.linalg.norm(u) > 1e-6 else np.array([1.0, 0, 0])
    return np.column_stack([u, v, np.cross(u, v)])


def _rat(f, p, yaw, s, fp):
    """A small rat at p (ground level) facing yaw (deg), scale s: body, head with snout, ears, eyes, legs, tail."""
    a = math.radians(yaw)
    d = np.array([math.sin(a), -math.cos(a), 0])
    sd = np.array([math.cos(a), math.sin(a), 0])
    b = p + np.array([0, 0, 0.8 * s])
    f.add(Ellipsoid(b, (0.8 * s, 1.3 * s, 0.68 * s), rot_matrix(0, 0, yaw)), k=0.2)
    f.add(Ellipsoid(b - d * 0.7 * s + np.array([0, 0, -0.05 * s]), (0.85 * s, 0.8 * s, 0.68 * s), rot_matrix(0, 0, yaw)), k=0.3)  # rump
    h = b + d * 1.35 * s + np.array([0, 0, 0.3 * s])
    f.add(Ellipsoid(h, (0.55 * s, 0.62 * s, 0.5 * s), rot_matrix(0, 0, yaw)), k=0.25)  # head
    f.add(Cone(h + d * 0.3 * s, h + d * 1.15 * s + np.array([0, 0, -0.2 * s]), fp(0.42, 0.5) * s, fp(0.18, 0.44) * s), k=0.15)  # snout
    f.add(Sphere(h + d * 1.2 * s + np.array([0, 0, -0.2 * s]), fp(0.17, 0.44) * s), k=0.05)  # nose
    for sx in (-1, 1):
        e = h + sd * sx * 0.48 * s + np.array([0, 0, 0.45 * s]) - d * 0.15 * s
        f.add(Ellipsoid(e, (fp(0.34, 0.45) * s, fp(0.19, 0.45) * s, fp(0.38, 0.45) * s), rot_matrix(0, sx * 25, yaw)), k=0.08)  # ears
        f.add(Sphere(h + d * 0.5 * s + sd * sx * 0.38 * s + np.array([0, 0, 0.15 * s]), fp(0.13, 0.2) * s), k=0.03)  # eyes
        for fb in (1, -1):  # legs, planted on the ground
            lp = b + d * fb * 0.65 * s + sd * sx * 0.55 * s
            f.add(Tube([lp + np.array([0, 0, -0.1 * s]), p + d * fb * 0.75 * s + sd * sx * 0.65 * s + np.array([0, 0, -0.1])],
                       [fp(0.3, 0.52) * s, fp(0.28, 0.5) * s]), k=0.1)
            f.add(Ellipsoid(p + d * (fb * 0.75 + 0.2) * s + sd * sx * 0.65 * s + np.array([0, 0, 0.0]), (fp(0.3, 0.5) * s, 0.45 * s, fp(0.22, 0.45) * s), rot_matrix(0, 0, yaw)), k=0.08)  # paws
    tl = b - d * 1.3 * s + np.array([0, 0, -0.2 * s])
    T = spline([tl, tl - d * 1.0 * s + sd * 0.5 * s + np.array([0, 0, -0.45 * s]), p - d * 3.2 * s + sd * 1.4 * s + np.array([0, 0, 0.1])], 3)
    f.add(Tube(T, np.linspace(fp(0.32, 0.55), fp(0.28, 0.52), len(T)).tolist()), k=0.08)


def build(seed=2727):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    fp = config.fdm_pick
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.0), config.vox(0.07))
    nz = Noise3(0.8, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    # ---- heap of unrolled sutra scrolls: wooden rollers, columns of written characters, curling torn edges
    th = fp(0.4, 0.5)
    for n_, (x, y, yaw, L, z) in enumerate(((0.5, 1.0, 15, 13.0, 0.0), (-1.5, -2.0, -30, 11.0, 0.5), (2.5, 3.5, 70, 10.0, 0.6), (-3.0, 3.0, 110, 9.0, 0.3))):
        c = np.array([x, y, G + z + 0.2])
        Rs = rot_matrix(rng.uniform(-4, 4), 0, yaw)
        a = math.radians(yaw)
        d = np.array([math.cos(a), math.sin(a), 0])
        ax = np.array([-math.sin(a), math.cos(a), 0])
        f.add(Box(c, (L / 2, 1.4, th), 0.1, Rs), k=0.15)  # paper strip
        sp, gw = fp(0.6, 1.1), fp(0.12, 0.25)
        for t in np.arange(-L / 2 + 1.0, L / 2 - 0.8, sp):  # written columns
            f.sub(Box(c + d * t + np.array([0, 0, th]), (gw / 2, 1.05, 0.13), 0.02, Rs), k=0.02)
        torn = n_ in (0, 2) and not config.FDM
        for e in (-1, 1):
            if torn and e == 1:
                for q_ in (-0.95, 0.35):  # ragged torn end
                    f.sub(Sphere(c + d * (L / 2 + 0.3 - 0.3 * abs(q_)) + ax * q_, 0.75), k=0.25)
                continue
            q = c + d * e * L / 2 + np.array([0, 0, 0.35])
            f.add(Tube([q - ax * 1.7, q + ax * 1.7], [0.55, 0.55]), k=0.08)  # roller / rolled end
        ce = c + ax * 1.35 + np.array([0, 0, th * 0.6])
        f.add(Tube([ce - d * L * 0.3, ce + d * L * 0.15], [fp(0.3, 0.46), fp(0.34, 0.5)]), k=0.1)  # curling edge
    f.add(Box(np.array([-6.5, -4.5, G + 1.0]), (2.0, 1.4, 1.2), 0.15, rot_matrix(0, 25, 35)), k=0.1)  # toppled sutra box
    f.sub(Box(np.array([-6.5, -4.5, G + fp(1.9, 2.2)]), (fp(1.1, 0.95), fp(0.5, 0.38), 1.2), 0.1, rot_matrix(0, 25, 35)), k=0.05)
    # ---- the great rat, reared up on its haunches
    P0, N = np.array([0.5, 3.0, G + 2.6]), np.array([0.5, -0.2, G + 8.0])
    TS = spline([P0, np.array([0.5, 2.1, G + 4.6]), np.array([0.5, 0.9, G + 6.6]), N], 3)
    TR = np.linspace(3.0, 1.55, len(TS))
    f.add(Displace(Tube(TS, TR.tolist()), lambda X, Y, Z: 0.12 * nz(X * 1.5, Y * 1.5, Z * 1.5), 0.15), k=0.6)  # stony body
    for sx in (-1, 1):
        f.add(Ellipsoid(np.array([0.5 + sx * 2.1, 2.7, G + 2.1]), (1.5, 2.3, 1.9)), k=0.7)  # haunches
        hf = np.array([0.5 + sx * 2.4, 0.9, G + 0.35])
        f.add(Box(hf, (0.65, 1.5, fp(0.35, 0.48)), 0.3, rot_matrix(0, 0, -sx * 8)), k=0.3)  # hind feet
        for k_ in (-1, 0, 1):
            tp = hf + np.array([k_ * 0.4, -1.5, 0.0])
            f.add(Cone(tp, tp + np.array([k_ * 0.15, -0.55, -0.2]), fp(0.2, 0.32), rf(0.12)), k=0.05)  # toe claws
    # layered, swept-back fur clumps over the back, shoulders and flanks
    ax_ = _n(N - P0)
    bk = _n(np.cross(ax_, (1, 0, 0)))
    for i, t in enumerate(np.linspace(0.1, 0.94, 9)):
        j = int(t * (len(TS) - 1))
        A, r = TS[j], TR[j]
        for phi in np.linspace(-120, 120, 9) + (13 if i % 2 else 0):
            dr = math.cos(math.radians(phi)) * bk + math.sin(math.radians(phi)) * np.array([1.0, 0, 0])
            pp = A + dr * (r - 0.25) + rng.normal(0, 0.12, 3)
            q = pp - ax_ * rng.uniform(1.2, 1.7) + dr * 0.45
            f.add(Tube([pp, (pp + q) / 2 + dr * 0.1, q], [fp(0.4, 0.55), fp(0.36, 0.52), fp(0.22, 0.45)]), k=0.22)
    # head raised, gnawing the scroll held up in its forepaws
    hc = np.array([0.5, -1.6, G + 9.0])
    f.add(Ellipsoid(hc, (1.6, 1.9, 1.5)), k=0.7)
    for phi in (-60, -20, 20, 60):  # fur swept back off the crown
        dr = _n(np.array([math.sin(math.radians(phi)), 0.6, 0.8]))
        pp = hc + dr * 1.2
        f.add(Tube([pp, pp + np.array([0, 1.3, -0.5]) + dr * 0.3], [fp(0.4, 0.52), fp(0.25, 0.45)]), k=0.12)
    sn = hc + np.array([0, -2.8, -1.1])
    f.add(Cone(hc + np.array([0, -0.6, -0.2]), sn, 1.15, 0.45), k=0.4)  # long snout
    f.add(Sphere(sn + np.array([0, -0.2, 0.05]), 0.38), k=0.1)  # nose
    for sx in (-1, 1):
        f.add(Ellipsoid(hc + np.array([sx * 1.3, 0.4, 1.4]), (0.8, fp(0.38, 0.56), 0.85), rot_matrix(0, sx * 20, 0)), k=0.15)  # round ears
        if not config.FDM:
            f.sub(Ellipsoid(hc + np.array([sx * 1.3, 0.02, 1.45]), (0.5, 0.12, 0.55), rot_matrix(0, sx * 20, 0)), k=0.05)
        f.add(Sphere(hc + np.array([sx * 0.85, -1.2, 0.5]), 0.32), k=0.04)  # beady eyes
        f.add(Ellipsoid(hc + np.array([sx * 0.9, -1.15, 0.78]), (0.45, 0.3, fp(0.12, 0.22)), rot_matrix(0, -sx * 20, 0)), k=0.05)  # brow
        for k_ in range(3):  # whiskers
            d = _n(np.array([sx * 1.0, -0.3, 0.25 - 0.25 * k_]))
            w0 = sn + np.array([sx * 0.35, 0.3, 0.1])
            f.add(Cone(w0, w0 + d * 1.6, fp(0.17, 0.46), rf(0.15)), k=0.03)
    for sx in (-1, 1):  # great iron incisors, banded, jutting from the snout
        tq = sn + np.array([sx * 0.27, 0.05, -1.0])
        Rt = rot_matrix(12, 0, 0)
        f.add(Box(tq, (fp(0.25, 0.33), fp(0.22, 0.3), 0.85), 0.07, Rt), k=0.05)
        for zb in (0.35, -0.15):  # iron bands
            f.add(Box(tq + Rt @ np.array([0, 0, zb]), (fp(0.25, 0.33) + 0.09, fp(0.22, 0.3) + 0.09, fp(0.08, 0.12)), 0.03, Rt), k=0.02)
    f.add(Box(sn + np.array([0, 0.25, -0.55]), (0.62, 0.35, 0.35), 0.2), k=0.15)  # gum line
    sc = sn + np.array([0, 0.25, -2.1])
    f.add(Tube([sc + np.array([-1.8, 0, 0]), sc + np.array([1.8, 0, 0])], [0.65, 0.65]), k=0.1)  # scroll it gnaws
    for (ox, L_, tilt) in ((1.3, 2.0, 15),):  # torn sheets hanging from the gnawed scroll
        top = sc + np.array([ox, -0.35, 0.0])
        bot = top + np.array([0.1 * ox, -math.sin(math.radians(tilt)) * L_, -math.cos(math.radians(tilt)) * L_])
        f.add(Box((top + bot) / 2, (0.55, L_ / 2, fp(0.3, 0.46)), 0.12, _frame(bot - top)), k=0.12)
    for sx in (-1, 1):
        S = np.array([0.5 + sx * 1.6, -0.4, G + 6.9])
        E = np.array([0.5 + sx * 2.1, -2.0, G + 5.5])
        pw = sc + np.array([sx * 1.05, 0.15, 0.3])
        f.add(Tube([S, E, pw], [0.9, 0.6, 0.48]), k=0.3)
        for k_ in range(3):
            d = _n(np.array([sx * 0.25 * (k_ - 1) - sx * 0.2, -0.7, -1.0]))
            f.add(Cone(pw, pw + d * 0.85, fp(0.2, 0.3), rf(0.15)), k=0.04)  # claws
    # rosary of the monk it was, hanging at its throat
    nk = np.array([0.5, -0.6, G + 7.0])
    for jb in range(22):
        a = jb * 2 * math.pi / 22
        pb = nk + np.array([1.95 * math.cos(a), 1.65 * math.sin(a), 1.8 * math.sin(a)])
        if config.FDM and jb % 2:
            continue
        f.add(Sphere(pb, fp(0.36, 0.55)), k=0.05)
    if config.FDM:  # beads strung on a cord so nothing sits in a crevice
        RL = [nk + np.array([1.95 * math.cos(a), 1.65 * math.sin(a), 1.8 * math.sin(a)]) for a in np.linspace(0, 2 * math.pi, 23)]
        f.add(Tube(RL, [0.45] * len(RL)), k=0.1)
    gb = nk + np.array([0, -1.85, -1.95])
    f.add(Sphere(gb, 0.48), k=0.05)  # guru bead
    f.add(Tube([gb, gb + np.array([0, -0.1, -1.0])], [fp(0.3, 0.42), fp(0.36, 0.48)]), k=0.04)  # tassel
    # long scaly tail curling round the base, ringed
    tb = np.array([0.5, 5.2, G + 1.4])
    T = spline([tb, np.array([3.6, 7.6, G + 0.85]), np.array([8.0, 4.5, G + 0.3]), np.array([9.4, -1.0, G + 0.3]), np.array([7.5, -6.0, G + 0.25])], 4)
    TRt = np.linspace(0.85, fp(0.4, 0.5), len(T))
    f.add(Tube(T, TRt.tolist()), k=0.15)
    for i in range(2, len(T) - 1):
        f.sub(Torus(T[i], _n(T[i + 1] - T[i - 1]), TRt[i] + 0.02, fp(0.08, 0.1)), k=0.02)
    HEAD_TOP = float(hc[2] + 2.2 - H)
    # ---- smaller rats swarming over the scrolls
    for (x, y, yaw, s) in ((-5.5, 1.0, 60, 1.0), (4.5, -5.5, -30, 0.95), (-2.0, -7.0, 60, 0.9), (-4.0, 6.5, 200, 0.95)):
        _rat(f, np.array([x, y, G + 0.1]), yaw, s * fp(1.0, 1.25), fp)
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
    base, _ = textured_base(META["diam"], "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the rat's ears above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tesso.py",
#  "items": [
#   {"id": "detail:tesso", "name": "Tesso", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/tesso.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["temple"],
#     "features": ["giant rat", "iron teeth", "rat swarm", "torn sutras"],
#     "gear": ["rosary"],
#     "origin": ["japanese"],
#     "pose": ["crouched on a heap of sutra scrolls gnawing one"],
#     "race": ["tesso"],
#     "role": ["vengeful spirit"]}}
#  ]}
# ///
