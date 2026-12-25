"""Efreeti, Large, 50 mm base: a towering genie of elemental fire, its muscled torso rising from a
roaring column of flame that licks down to a floor of cracked obsidian, the right fist raising a great
scimitar, the left palm cupping a ball of fire.

Body on the human kit (the Djinni's frame). Below the waist: a billowing, noise-displaced funnel of fire covered
in flame tongues (`flameskull.lick`) swirling up it and racing over the floor, smoke at its foot. Head: a cruel
bearded face (scowling brows, glowing orbs in deep sockets, a sneer baring fangs, a braided beard point), heavy
ridged horns hooking up at the tips, a bald crown with a crest of flames. Brass: three-ridged armlets with a boss
and stone, rimmed cuffs, a chain belt and a sun medallion on a chain. A swirling fireball over the left palm; a
broad curved scimitar.

Base: clusters of faceted obsidian shards, cracked obsidian slabs with lava seams, brass coins spilled from a
toppled brazier.

Engraved HP 200 (SRD 5.1 Efreeti).

Conventions: millimetres, Z up, the efreeti faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bandit_captain import scimitar_ops
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.mummy import Band
from detailed.human import arm_ops, fist_ops, head_ops, open_hand_ops, solve_pose, torso_ops
from detailed.flameskull import lick

META = {"name": "Efreeti", "diam": 50.0, "size": "L", "height": 50.0, "color": (190, 84, 52)}
TAGS = {"category": "monster", "race": "efreeti", "creature_type": "elemental", "role": "noble",
        "weapons": ["scimitar", "fireball"], "gear": ["scimitar", "arm bands", "chain belt", "coins", "brazier"],
        "armor": "none", "features": ["fire tail", "horns", "beard", "flame crest", "fangs"], "pose": "scimitar raised, fireball in hand"}
HEAD_TOP = None


def build(seed=2002):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.65, "pelvis": (0.0, 1.0, Z(20.0)), "pelvis_rot": (0, 0, -8), "chest_rot": (-6, 0, -6),
            "head_rot": (2, 0, 14), "span_mul": 1.1, "head_scale": 1.0,
            "ankle": {-1: (-2.0, 1.0, Z(8.0)), 1: (2.0, 1.0, Z(8.0))},
            "hand": {-1: (-8.0, 0.0, Z(46.0)), 1: (14.0, -6.0, Z(32.0))},
            "elbow_pole": {-1: (-1.0, 0.3, -0.4), 1: (0.6, 0.4, -1.0)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=-0.2, chest_mul=1.18)
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)  # noqa: E731
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.12)
    # ---- the fire column: a billowing funnel of flame, a roaring mass of tongues swirling up it, smoke at the floor
    top_c = Pp((0, 0, -0.2))
    bot = np.array([1.5, 2.0, Z(0.8)])
    nf = Noise3(1.6, seed + 4)
    ops.append(("add", Displace(Cone(top_c, bot + np.array([0, 0, 1.2]), 3.0 * s, 1.8), lambda X, Y, Z_: 0.55 * nf(X, Y, Z_ * 0.6), 0.55), 1.0))
    for j in range(46):  # tongues all over the funnel, swirling up and round it
        t = rng.uniform(0.0, 1.0) if j > 5 else j / 5
        a = rng.uniform(0, 2 * math.pi)
        c = top_c + (bot - top_c) * t
        r = (3.0 * s) * (1 - t) + 1.5 * t
        root = c + np.array([r * math.cos(a), r * math.sin(a), 0]) * 0.85
        tang = np.array([-math.sin(a), math.cos(a), 0.0])
        d = _n(np.array([math.cos(a) * 0.45, math.sin(a) * 0.45, 1.0]) + tang * 0.35)
        lick(ops, root, d, rng.uniform(4.0, 7.5) * (1 - 0.45 * t), rf(1.45 - 0.5 * t), rng, curl=tang + np.array([0, 0, 0.8]),
             fork=j % 3 == 0, n=8)
    for j in range(10):  # tongues racing out over the floor
        a = 2 * math.pi * j / 10 + rng.uniform(-0.2, 0.2)
        root = bot + np.array([1.4 * math.cos(a), 1.4 * math.sin(a), -0.3])
        lick(ops, root, (math.cos(a), math.sin(a), 0.45), rng.uniform(2.8, 4.6), rf(0.9), rng, curl=(0, 0, 1.0), fork=j % 2 == 0, n=7)
    ns = Noise3(1.1, seed + 6)
    for j in range(8):  # smoke billowing round the foot of the column
        a = 2 * math.pi * j / 8 + 0.4
        c = bot + np.array([3.0 * math.cos(a), 3.0 * math.sin(a), 0.6 + 0.8 * (j % 3)])
        for _ in range(3):
            q = c + rng.normal(size=3) * np.array([0.7, 0.7, 0.5])
            rr = rng.uniform(1.0, 1.6)
            ops.append(("add", Displace(Ellipsoid(q, (rr * 1.15, rr, rr * 0.9)), lambda X, Y, Z_, rr=rr: 0.22 * rr * ns(X, Y, Z_), 0.22 * rr), 0.4))
    hb, hd, P = head_ops(J, ears=True, hair=None, jaw=1.12)
    ops += hb
    det = list(hd)
    # ---- right fist raising the scimitar overhead; left hand open, palm up
    hR = J[("hand", -1)]
    sax = _n(np.array([0.5, -0.35, 0.8]))
    fb, fd = fist_ops(hR, -sax, _n(hR - J[("elbow", -1)]), s=1.65, rh=config.r_haft(0.55))
    ops += fb
    det += fd
    sc = scimitar_ops(hR, sax, np.array([0.15, -1.0, 0.1]), 12.5, 1.95)  # the broad flat to the front
    hL = J[("hand", 1)]
    ops += open_hand_ops(hL, _n(hL - J[("elbow", 1)]), np.array([0, 0, 1.0]), s=1.65, spread=1.4)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(62.0)), h)
    f.apply_ops(ops + sc)
    for op, p, k in det:
        f.apply(p, op, k)
    hs = J["hs"]
    Rh = J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    # ---- face: a cruel scowl (brows driven down to the nose), glowing eyes, a sneer baring fangs; beard, moustache
    for sx in (-1, 1):
        f.add(Ellipsoid(P((sx * 0.55, -1.98, 0.45)), np.array([0.62, 0.3, 0.2]) * hs, Rh @ rot_matrix(0, -sx * 24, 0)), k=0.25)  # scowling brow
        ec = P((sx * 0.6, -2.05, 0.08))
        f.sub(Sphere(ec, 0.34 * hs), k=0.1)  # deep socket
        f.add(Sphere(ec + Rh @ np.array([0, -0.06, 0]) * hs, 0.26 * hs), k=0.03)  # the glowing eye, a smooth orb
        f.add(Cone(P((sx * 0.35, -2.25, -0.6)), P((sx * 0.85, -1.95, -0.9)), rf(0.14 * hs), rf(0.1 * hs)), k=0.08)  # sneer line
    f.add(Cone(P((0, -2.1, 0.65)), P((0, -2.25, 0.25)), 0.22 * hs, 0.18 * hs), k=0.2)  # furrow between the brows
    f.sub(E((0, -2.3, -1.45), (0.62, 0.3, 0.18)), k=0.08)  # the sneering mouth
    for sx in (-1, 1):
        f.add(Cone(P((sx * 0.32, -2.32, -1.32)), P((sx * 0.3, -2.36, -1.62)), rf(0.13 * hs), _tip(0.08)), k=0.03)  # upper fangs
    f.add(E((0, -1.3, -2.1), (1.3, 1.0, 1.0)), k=0.5)  # full beard
    f.add(Cone(P((0, -1.6, -2.8)), P((0, -1.5, -4.0)), rf(0.7 * hs), rf(0.4 * hs)), k=0.3)  # pointed beard
    for j in range(5):  # braid bands on the beard point
        f.sub(Torus(P((0, -1.58, -2.9 - 0.2 * j)), Rh @ np.array([0, 0.08, -1.0]), (0.62 - 0.05 * j) * hs, 0.06), k=0.03)
    for sx in (-1, 1):
        f.add(Cone(P((sx * 0.1, -2.35, -1.2)), P((sx * 1.05, -2.0, -1.75)), rf(0.28 * hs), rf(0.18 * hs)), k=0.1)  # moustache
    for sx in (-1, 1):  # heavy horns: a thick ridged base sweeping out and back, the tips hooking up and forward
        hb_ = [P((sx * 1.0, -1.2, 1.6)), P((sx * 3.0, -0.2, 2.4)), P((sx * 2.9, 1.9, 3.6)), P((sx * 2.2, 0.9, 5.0))]
        hp_ = [(1 - t) ** 3 * hb_[0] + 3 * (1 - t) ** 2 * t * hb_[1] + 3 * (1 - t) * t * t * hb_[2] + t ** 3 * hb_[3] for t in np.linspace(0, 1, 14)]
        hr_ = [max(rf(0.3), 0.95 * hs * (1 - t) ** 1.1 + 0.25 * t) for t in np.linspace(0, 1, 14)]
        for i in range(13):
            f.add(Cone(hp_[i], hp_[i + 1], hr_[i], hr_[i + 1]), k=0.15 if i else 0.3)
        for i in range(1, 10):
            f.sub(Torus(hp_[i], hp_[i + 1] - hp_[i - 1], hr_[i] + 0.02, 0.09), k=0.04)  # ridges
        f.add(Cone(P((sx * 0.55, -2.0, -1.6)), P((sx * 0.7, -2.25, -0.95)), rf(0.24 * hs), _tip(0.12)), k=0.05)  # lower fangs
    cops = []
    for j in range(7):  # crest of flames over the bald crown
        a = math.radians(-60 + 120 * j / 6)
        q = P((0.9 * math.sin(a), -0.6 + 1.6 * math.cos(a) * 0.3 + 0.8 * j / 6, 2.1))
        lick(cops, q, (0.2 * math.sin(a), 0.35, 1.0), rng.uniform(2.2, 3.4), rf(0.65), rng, curl=(0, 1.0, 0.6), fork=False, n=7)
    f.apply_ops(cops)
    # ---- chain belt, arm bands, wrist cuffs
    for j in range(18):
        a = 2 * math.pi * j / 18
        f.add(Torus(Pp((3.0 * math.cos(a), 2.3 * math.sin(a), 1.2)), J["Rp"] @ np.array([-math.sin(a), math.cos(a), 0]), 0.6, rf(0.26)), k=0.05)
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ac_ = sh + (el - sh) * 0.55
        ax_ = _n(el - sh)
        for dz in (-0.45, 0.0, 0.45):  # a broad brass armlet: three ridges
            f.add(Torus(ac_ + ax_ * dz, ax_, 1.12 * s, rf(0.34)), k=0.06)
        o_ = f.surface_point(ac_, _n(np.cross(ax_, (0, 0, 1)) * -sx + np.array([0, -0.6, 0])), t_max=5.0)
        if o_ is not None:  # a boss with a set stone
            nrm_ = _n(o_ - ac_)
            f.add(Ellipsoid(o_ + nrm_ * 0.25, (0.85, 0.85, 0.85)), k=0.1)
            f.add(Sphere(o_ + nrm_ * 0.75, 0.5), k=0.05)
        f.add(Cone(wr - (wr - el) * 0.2, wr - (wr - el) * 0.02, 0.9 * s, 0.85 * s), k=0.1)
        for t_ in (0.25, 0.75):
            f.add(Torus(wr - (wr - el) * (0.2 - 0.18 * t_), wr - el, 0.9 * s, rf(0.3)), k=0.04)  # cuff rims
    # ---- a medallion on a heavy chain: a sun disc with a flame emblem
    Rc = J["Rc"]
    mc = J["chest"] + Rc @ np.array([0, 0, 0.0]) * s
    md = f.surface_point(mc, Rc @ np.array([0, -1.0, 0.25]), t_max=8.0)
    if md is not None:
        nm = _n(md - mc)
        prev = None
        for t in np.linspace(-1, 1, 13):  # the chain round the neck
            o = J["neck"] + Rc @ np.array([2.0 * t, -0.2, -0.9 + 1.4 * t * t]) * s
            q = f.surface_point(J["neck"] - Rc @ np.array([0, 0, 1.0]) * s * 0.5, o - (J["neck"] - Rc @ np.array([0, 0, 1.0]) * s * 0.5), t_max=8.0)
            if q is not None:
                if prev is not None:
                    f.add(Cone(prev, q, rf(0.35)), k=0.06)
                prev = q
        f.add(Band(md + nm * 0.2, nm, 1.85, 1.85, 0.32), k=0.12)  # the flat disc
        f.add(Torus(md + nm * 0.52, nm, 1.6, rf(0.3)), k=0.04)  # its rim
        for j in range(8):
            a = 2 * math.pi * j / 8
            e = _n(np.cross(nm, (0, 0, 1))) * math.cos(a) + _n(np.cross(nm, np.cross(nm, (0, 0, 1)))) * math.sin(a)
            f.add(Cone(md + nm * 0.55 + e * 0.5, md + nm * 0.55 + e * 1.2, rf(0.3), rf(0.3)), k=0.03)  # rays
        f.add(Ellipsoid(md + nm * 0.55, (0.6, 0.6, 0.6)), k=0.05)  # the central stone
    # ---- the fireball on the open palm
    fc = hL + np.array([0, 0, 4.0])  # a big ball of fire floating clear of the fingers
    nfb = Noise3(0.9, seed + 8)
    swirl = lambda X, Y, Z_: 0.38 * np.sin(5.0 * np.arctan2(Y - fc[1], X - fc[0]) + 2.2 * (Z_ - fc[2]) + 1.6 * nfb(X, Y, Z_))  # noqa: E731
    f.add(Displace(Sphere(fc, 2.7), swirl, 0.4), k=0.3)
    fops = []
    for j in range(7):  # flames streaming up off the ball
        a = 2 * math.pi * j / 7
        lick(fops, fc + np.array([1.6 * math.cos(a), 1.6 * math.sin(a), 1.4]), (0.35 * math.cos(a), 0.35 * math.sin(a), 1.0),
             rng.uniform(2.4, 3.6), rf(0.9), rng, curl=(-math.sin(a), math.cos(a), 1.0), fork=False, n=7)
    for j in range(3):  # wisps of flame rising from the palm into the ball
        a = 2 * math.pi * j / 3 + 0.5
        lick(fops, hL + np.array([0.5 * math.cos(a), 0.5 * math.sin(a), 0.3]), (0.2 * math.cos(a), 0.2 * math.sin(a), 1.0),
             2.6, rf(0.55), rng, curl=(-math.sin(a), math.cos(a), 1.0), fork=False, n=6)
    f.apply_ops(fops)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(J["crown"][2] - H)  # the bald crown, under the flame crest
    m_fig = f.to_manifold()
    # ---- obsidian: glassy faceted shards in clusters, cracked slabs with lava welling in the seams between them,
    # a toppled brazier and spilled coins
    gops = []
    for cx, cy, n_ in ((-14.0, 6.0, 6), (13.0, -10.0, 5), (12.0, 11.0, 4)):
        for i in range(n_):
            Rr = rot_matrix(rng.uniform(-25, 25), rng.uniform(-25, 25), rng.uniform(0, 180))
            hgt = rng.uniform(2.0, 5.0)
            c = np.array([cx + rng.uniform(-1.8, 1.8), cy + rng.uniform(-1.8, 1.8), Z(hgt * 0.35)])
            prism = Box(c, np.array([rng.uniform(0.5, 0.9), rng.uniform(0.6, 1.1), hgt * 0.5]), 0.02, Rr)
            nc = (Rr @ rot_matrix(rng.uniform(30, 50), 0, rng.uniform(0, 180)))[:, 2]  # a slanted cut makes the sharp top
            p0 = c + Rr @ np.array([0, 0, hgt * 0.42])
            lo_, hi_ = prism.bbox()
            gops.append(("add", Func(lambda X, Y, Z_, pr=prism, nc=nc, p0=p0: np.maximum(pr(X, Y, Z_), (X - p0[0]) * nc[0] + (Y - p0[1]) * nc[1] + (Z_ - p0[2]) * nc[2]),
                                     lo_, hi_), 0.0))  # a faceted shard
    for j in range(7):  # obsidian slabs, their edges cracked open on lava
        a = 2 * math.pi * j / 7 + 0.2
        c = np.array([1.5 + 9.5 * math.cos(a), 2.0 + 9.5 * math.sin(a), Z(0.15)])
        Rr = rot_matrix(0, 0, math.degrees(a) + rng.uniform(-20, 20))
        gops.append(("add", Box(c, np.array([rng.uniform(1.8, 2.8), rng.uniform(1.4, 2.2), 0.35]), 0.05, Rr), 0.05))
    for j in range(9):  # lava seams: molten beads welling up along the cracks
        a = 2 * math.pi * j / 9 + 0.5
        p0 = np.array([1.5 + 4.5 * math.cos(a), 2.0 + 4.5 * math.sin(a), Z(0.05)])
        pts = [p0]
        for _ in range(6):
            a += rng.uniform(-0.4, 0.4)
            pts.append(pts[-1] + np.array([math.cos(a), math.sin(a), 0.0]) * rng.uniform(1.2, 2.0))
        for q0, q1 in zip(pts[:-1], pts[1:]):
            gops.append(("add", Cone(q0, q1, 0.5, 0.45), 0.25))
    bc = np.array([-12.0, -9.0, Z(1.4)])
    ba = _n(np.array([1.0, -0.3, 0.0]))
    gops += [("add", Cone(bc - ba * 1.4, bc + ba * 1.4, 1.5, 2.0), 0.1), ("sub", Cone(bc + ba * 0.4, bc + ba * 1.8, config.fdm_pick(1.0, 0.6), config.fdm_pick(1.6, 1.05)), 0.1)]
    for _ in range(14):
        a, r = rng.uniform(-0.8, 0.8), rng.uniform(2.0, 6.0)
        c = bc + np.array([math.cos(a) * r, math.sin(a) * r * 0.8 - 1.0, -1.1])
        gops.append(("add", Cone(c, c + np.array([0, 0, 0.3]), 0.55, 0.55), 0.03))  # coins
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (horns, flame crest and scimitar excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/efreeti.py",
#  "items": [
#   {"id": "detail:efreeti", "name": "Efreeti", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/efreeti.jpg", "hp": 200, "armor_class": 17, "challenge": 11.0, "stat_block": "Efreeti (SRD 5.1)", "engraved": "HP 200",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["fire", "slashing"],
#     "environment": ["desert", "mountain", "plane-of-fire"],
#     "features": ["beard", "fangs", "fire tail", "flame crest", "horns"],
#     "gear": ["arm bands", "brazier", "chain belt", "coins", "scimitar"],
#     "immunity": ["fire"],
#     "pose": ["scimitar raised, fireball in hand"],
#     "race": ["efreeti"],
#     "role": ["noble"],
#     "weapons": ["fireball", "scimitar"]}}
#  ]}
# ///
