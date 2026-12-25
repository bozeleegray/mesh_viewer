"""Gorgon, Large, 50 mm base: a great bull clad in overlapping plates of iron, head lowered and horns
forward, snorting a rolling cloud of petrifying vapour from its nostrils across the ground in front of
it, where a fleeing goat has already turned to stone mid-leap.

Body: a deep-chested, humped bull swept along a spline (the Giant Lizard's technique) on four
legs with cloven hooves (`minotaur.hoof_ops`) and the Minotaur's bull head (`minotaur.bull_head_ops`)
with its ringed horns, lowered and turned a little. Armour: rows of overlapping iron plates over the
back, flanks, neck and legs (flat, bevelled slabs, each set with a row of rivets along its upper edge),
a heavy plated crest over the hump, and a tufted tail with a plated root.

Vapour: two jets from the nostrils swelling into a billowing cloud of lumpy puffs that rolls along the
ground and envelops the stone goat.

Detail pass (#750): the plates are staggered and shingled (varied sizes, each tipped so its trailing
edge overlaps the next row); iron bands down the neck, a riveted shaffron on the brow, and greaves with
rolled rims on the lower legs; the legs are shaped (forearm and gaskin muscle, knee and hock joints,
fetlocks); the tail is a heavy taper; the kit's horns are replaced by heavier ones that sweep out and
curve hard forward, and the nostrils flare; the cloud is lighter and the stone goat stands at its edge.

Base (rocky): cracked ground, rubble and the petrified goat (a stocky goat body caught mid-leap,
cracked across, its hind hooves still on the ground).

Engraved HP 114 (SRD 5.1 Gorgon).

Conventions: millimetres, Z up, the gorgon faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.giant_lizard import catmull, frame_at
from detailed.minotaur import bull_head_ops, hoof_ops, oval_horn_ops

META = {"name": "Gorgon", "diam": 50.0, "size": "L", "height": 26.0, "color": (110, 112, 116)}
TAGS = {"category": "monster", "race": "gorgon", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["gore", "hooves", "petrifying breath"], "gear": ["petrified goat"], "armor": "plate",
        "features": ["iron plates", "rivets", "horns", "petrifying breath", "cloven hooves", "tail tuft"],
        "pose": "head lowered, breathing vapour"}
# spine: from the poll over the hump to the tail root
CTRL = [(0.0, -10.5, 19.0), (0.0, -7.0, 21.5), (0.0, -2.5, 22.0), (0.0, 2.5, 20.5), (0.0, 7.5, 19.5), (0.0, 10.0, 18.5)]
HEAD_TOP = None


def profile(u):
    k = np.array([(0.0, 3.0, 3.4), (0.18, 5.6, 6.2), (0.38, 6.2, 6.6), (0.62, 5.4, 5.6), (0.85, 5.0, 5.2), (1.0, 3.6, 3.6)])
    return float(np.interp(u, k[:, 0], k[:, 1])), float(np.interp(u, k[:, 0], k[:, 2]))


def build(seed=1114):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.13)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pts, u = catmull([(x, y, H + z) for x, y, z in CTRL], n=220)
    tang = np.gradient(pts, axis=0)
    ops, det = [], []
    for i in range(0, len(pts), 2):
        w, hh = profile(u[i])
        Rm = frame_at(tang[i])
        ops.append(("add", Ellipsoid(pts[i] - Rm[:, 2] * 0.6 * hh, (w, np.linalg.norm(tang[i]) * 1.8 + 0.3, hh), Rm), 1.0))
    ops.append(("add", Ellipsoid((0, -4.0, Z(22.5)), (5.0, 5.0, 3.6)), 1.6))  # the hump
    ops.append(("add", Ellipsoid((0, -8.0, Z(12.0)), (3.4, 3.6, 4.0)), 1.4))  # dewlap and brisket
    # ---- legs: four, straight-ish, on cloven hooves
    legs = {("f", 1): ((3.4, -6.2, Z(14.0)), (3.8, -7.6, Z(8.0)), (3.9, -8.6, Z(4.6))),
            ("f", -1): ((-3.4, -6.2, Z(14.0)), (-3.6, -5.0, Z(8.0)), (-3.7, -4.0, Z(4.6))),
            ("h", 1): ((3.6, 7.2, Z(15.0)), (3.8, 5.4, Z(9.0)), (3.9, 8.0, Z(4.6))),
            ("h", -1): ((-3.6, 7.2, Z(15.0)), (-3.8, 6.2, Z(9.0)), (-3.9, 9.6, Z(4.6)))}
    for (fh, sx), (a, b, c) in legs.items():
        a, b, c = (np.asarray(p, float) for p in (a, b, c))
        ops += [("add", Cone(a, b, 3.0, 2.0), 1.2), ("add", Cone(b, c, 2.0, 1.6), 0.6)]
        ax = _n(b - a)
        ops.append(("add", Ellipsoid(a + (b - a) * 0.3 + np.array([sx * 0.5, 0, 0]), (2.9, 2.6, 3.6),
                                     rot_matrix(math.degrees(math.atan2(ax[1], -ax[2])), 0, 0)), 1.0))  # forearm / gaskin muscle
        ops.append(("add", Sphere(b + np.array([0, -0.35 if fh == "f" else 0.45, 0]), 2.15), 0.4))  # knee / hock joint
        ops.append(("add", Sphere(c + np.array([0, 0, 0.9]), 1.85), 0.4))  # fetlock
        ho, hd = hoof_ops(c, (0.0, -1.0, 0.0), H + 0.1, s=1.0)
        ops += ho
        det += hd
    # ---- head: the Minotaur's bull head, lowered, horns forward
    hc = np.array([0.6, -15.0, Z(14.0)])
    hR = rot_matrix(38, 0, 0) @ rot_matrix(0, 0, -12)
    hs_ = 1.5
    hb, hdd, hinfo = bull_head_ops(hc, hR, s=hs_, jaw_open=10.0)
    hdd = hdd[:-54]  # drop the kit's horns (the last two oval_horn_ops runs, 27 ops each): this bull's are heavier
    sq = lambda q: np.array([q[0], q[1] if q[1] > -1.5 else -1.5 + (q[1] + 1.5) * 0.68, q[2]])  # noqa: E731  (the kit's muzzle squash)
    P = lambda q: hc + hR @ (hs_ * sq(np.asarray(q, float)))  # noqa: E731
    horns = []
    for sx in (-1, 1):  # heavy horns sweeping out from the poll, then curving hard forward and up, like a charging bull's
        h0, h1, h2 = P((sx * 1.6, -0.4, 1.9)), P((sx * 5.6, -0.2, 2.8)), P((sx * 4.6, -6.2, 4.4))
        hdd += oval_horn_ops(h0, h1, h2, 1.75 * hs_, hR @ np.array([0, 0, 1.0]), flat=0.75)
        horns.append((h0, h1, h2))
        hdd.append(("add", Ellipsoid(P((sx * 1.45, -5.1, -0.75)), np.array((0.8, 0.85, 0.78)) * hs_, hR), 0.3))  # flared nostril wing
        hdd.append(("sub", Ellipsoid(P((sx * 1.05, -5.6, -1.0)), np.array((0.36, 0.5, 0.42)) * hs_, hR), 0.12))  # deep nostril
    hinfo["horns"] = horns
    # an iron shaffron riveted over the brow, between the horns
    hdd.append(("add", Box(P((0, -1.6, 1.75)), np.array((1.5, 2.0, config.fdm_pick(0.35, 0.5))) * hs_, 0.25, hR @ rot_matrix(-12, 0, 0)), 0.2))
    for j in range(4):
        hdd.append(("add", Sphere(P((-1.6 + 1.07 * j, -0.2, 2.35)), rf(0.3)), 0.05))
    ops += hb
    det += hdd
    ops.append(("add", Cone(pts[0] + np.array([0, 0, -2.0]), hc + hR @ np.array([0, 2.0, 0]) * 1.5, 3.4, 2.8), 1.4))  # neck
    # ---- tail with a tuft
    t0 = np.array([0.0, 11.0, Z(19.0)])
    tail = [t0, np.array([0.5, 13.0, Z(15.0)]), np.array([1.2, 13.4, Z(9.0)]), np.array([1.6, 12.8, Z(5.5)])]
    tr = [1.5, 1.15, 0.9, 0.75]  # a heavy root tapering down, not a stick
    for i_, (a, b) in enumerate(zip(tail[:-1], tail[1:])):
        ops.append(("add", Cone(a, b, tr[i_], tr[i_ + 1]), 0.5))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(34.0)), h)  # the whole base: plates and vapour reach past the body
    f.apply_ops(ops)
    for op, p, k in det:
        f.apply(p, op, k)
    for i in range(9):  # tail tuft
        a = 2 * math.pi * i / 9
        d = _n(np.array([math.cos(a) * 0.5, math.sin(a) * 0.5, -1.0]))
        f.add(Cone(tail[-1] + d * 0.3, tail[-1] + d * rng.uniform(2.0, 3.0), rf(0.55), _tip(0.12)), k=0.25)
    # horn rings
    for h0, h1, h2 in hinfo["horns"]:
        for t in (0.1, 0.2, 0.3, 0.4):
            c = (1 - t) ** 2 * h0 + 2 * (1 - t) * t * h1 + t * t * h2
            tg = _n(2 * (1 - t) * (h1 - h0) + 2 * t * (h2 - h1))
            f.sub(Torus(c, tg, 1.75 * 1.5 * (1 - t) ** 1.15 * 0.9 + 0.08, 0.18), k=0.05)
    # ---- iron plates: rows of bevelled slabs over the body, each riveted along its upper edge
    plates = []
    for i in range(int(0.06 * len(pts)), int(0.97 * len(pts)), 9):
        Rm = frame_at(tang[i])
        w, hh = profile(u[i])
        for a in np.radians(np.arange(-80, 81, 32) + (16 if (i // 9) % 2 else 0)):
            d = _n(Rm[:, 2] * math.cos(a) + Rm[:, 0] * math.sin(a))
            p = f.surface_point(pts[i] - Rm[:, 2] * 0.6 * hh, d, t_max=14.0)
            if p is not None:
                plates.append((p, d, Rm[:, 1]))
    for (fh, sx), (a, b, c) in legs.items():  # plates on the upper legs
        a, b = np.asarray(a, float), np.asarray(b, float)
        for t in (0.3, 0.65):
            q = a + (b - a) * t
            d = _n(np.array([sx, -0.3 if fh == "f" else 0.3, 0.2]))
            p = f.surface_point(q, d, t_max=6.0)
            if p is not None:
                plates.append((p, d, _n(b - a)))
    tplate = config.fdm_pick(0.7, 1.0)
    for p, d, along in plates:
        sd = _n(np.cross(d, along))
        up = _n(np.cross(sd, d))  # in-plane, toward the head / up the limb
        sc = rng.uniform(0.85, 1.2)  # varied sizes
        # shingled like scale armour: each plate tipped so its trailing edge lifts and overlaps the next row
        M = np.stack([sd, up, d], 1) @ rot_matrix(-10, rng.uniform(-6, 6), 0)
        c = p + d * 0.05 + M @ np.array([rng.uniform(-0.3, 0.3), 0, 0])
        f.add(Box(c, (2.3 * sc, 2.1 * sc, tplate * 0.5), 0.3, M), k=0.12)
        for j in range(3):
            f.add(Sphere(c + M @ np.array([(-1.2 + 1.2 * j) * sc, 1.25 * sc, tplate * 0.5]), rf(0.3)), k=0.05)  # rivets
    # neck plates: overlapping bands of iron down the top and sides of the neck
    n0, n1 = pts[0] + np.array([0, 0, -1.0]), hc + hR @ np.array([0, 2.6, 0.6]) * 1.5
    for t in np.linspace(0.12, 0.85, 4):
        q = n0 + (n1 - n0) * t
        ax = _n(n1 - n0)
        for a in np.radians((-70, -25, 25, 70)):
            u_, v_, _w = frame(ax)
            d0 = _n(np.array([0, 0, 1.0]) - ax * ax[2])
            dd = _n(d0 * math.cos(a) + _n(np.cross(ax, d0)) * math.sin(a))
            pp = f.surface_point(q, dd, t_max=6.0)
            if pp is not None:
                sd = _n(np.cross(dd, ax))
                M = np.stack([sd, _n(np.cross(sd, dd)), dd], 1) @ rot_matrix(-10, 0, 0)
                f.add(Box(pp + dd * 0.05, (1.9, 1.8, tplate * 0.5), 0.3, M), k=0.12)
                f.add(Sphere(pp + dd * (0.05 + tplate * 0.5) + M @ np.array([0, 1.05, 0]), rf(0.3)), k=0.05)
    # greaves: iron sheaths over the front of each lower leg, with rolled rims and rivets
    for (fh, sx), (a, b, c) in legs.items():
        b, c = np.asarray(b, float), np.asarray(c, float)
        ax = _n(c - b)
        fwd = _n(np.array([0, -1.0, 0]) - ax * (-ax[1]))
        for t in np.linspace(0.18, 0.78, 4):
            q = b + (c - b) * t
            pp = f.surface_point(q, fwd, t_max=4.0)
            if pp is not None:
                sd = _n(np.cross(fwd, ax))
                M = np.stack([sd, -ax, fwd], 1)
                f.add(Box(pp - fwd * 0.2, (1.7, 0.95, tplate * 0.5 + 0.2), 0.3, M), k=0.25)
        for t, rr in ((0.12, 2.05), (0.84, 1.75)):  # rolled rims
            f.add(Torus(b + (c - b) * t, ax, rr, config.fdm_pick(0.3, 0.5)), k=0.15)
        for t in (0.3, 0.55):
            pp = f.surface_point(b + (c - b) * t, fwd, t_max=4.0)
            if pp is not None:
                f.add(Sphere(pp, rf(0.32)), k=0.05)
    # heavy plated crest over the hump
    for k_ in range(6):
        q = np.array([0, -7.0 + 1.8 * k_, Z(26.4 - 0.25 * abs(k_ - 2))])
        p = f.surface_point(q - np.array([0, 0, 4.0]), (0, 0, 1), t_max=10.0)
        if p is not None:
            f.add(Box(p + np.array([0, 0, 0.8]), (0.7, 1.0, 1.4), 0.25, rot_matrix(-12, 0, 0)), k=0.3)
    # ---- the petrifying vapour: jets from the nostrils swelling into a cloud rolling over the ground
    nose = hinfo["nose"]
    cloud_c = np.array([0.0, -16.8, Z(3.0)])
    for sx in (-1, 1):
        n0 = nose + hR @ np.array([sx * 0.8, -0.5, -0.4]) * 1.5
        for t in np.linspace(0, 1, 6):
            q = n0 + (cloud_c + np.array([sx * 1.5, 3.0, 2.0]) - n0) * t
            f.add(Sphere(q + rng.normal(0, 0.15, 3), 0.55 + 1.0 * t), k=0.4)
    nV = Noise3(1.0, seed + 7)
    for _ in range(15):  # a lighter cloud, rolling forward and to the right, so the stone goat stands clear at its edge
        q = cloud_c + np.array([rng.uniform(-3.0, 6.0), rng.uniform(-2.6, 3.0), rng.uniform(-1.6, 2.2)])
        q[2] = max(q[2], Z(1.2))
        r = rng.uniform(1.3, 2.4)
        f.add(Displace(Sphere(q, r), lambda X, Y, Z_: 0.2 * nV(X, Y, Z_), 0.25), k=0.6)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3)).astype(np.float32)
    m_fig = f.to_manifold()
    global HEAD_TOP
    HEAD_TOP = float(m_fig.bounding_box()[5] - H)  # top of the crest
    # ---- the petrified goat mid-leap inside the cloud, and rubble
    nS = Noise3(0.6, seed + 9)
    stone = lambda X, Y, Z_: 0.06 * nS(X, Y, Z_)  # noqa: E731
    gc = np.array([-11.0, -14.5, Z(5.2)])
    gR = rot_matrix(-18, 0, 150)  # leaping away to the front-left
    G = lambda q: gc + gR @ np.asarray(q, float)  # noqa: E731
    gops = [("add", Displace(Ellipsoid(G((0, 0, 0)), (1.6, 3.0, 1.7), gR), stone, 0.1), 0.0),
            ("add", Displace(Ellipsoid(G((0, -3.0, 1.4)), (0.8, 1.3, 0.9), gR @ rot_matrix(30, 0, 0)), stone, 0.1), 0.5)]
    for sx in (-1, 1):
        gops.append(("add", Cone(G((sx * 0.4, -3.4, 2.1)), G((sx * 0.8, -2.0, 3.6)), rf(0.3), _tip(0.12)), 0.1))  # horns
        gops.append(("add", Cone(G((sx * 0.8, -1.8, -0.6)), G((sx * 0.9, -3.6, 0.6)), 0.45, 0.35), 0.2))  # forelegs tucked
        hk = G((sx * 0.8, 1.8, -0.8))
        gops.append(("add", Cone(hk, np.array([hk[0] + 0.4 * sx, hk[1] + 1.0, Z(0.3)]), 0.5, 0.42), 0.2))  # hind legs pushing off
    gops.append(("sub", Cone(G((-2.0, 0.4, 1.5)), G((2.0, -0.4, -1.5)), 0.14), 0.03))  # a crack across the stone
    for c, r in (((14.0, -12.0), 1.2), ((-16.0, 6.0), 1.0), ((12.0, 14.0), 0.9), ((-12.0, 15.0), 1.1)):
        gops.append(("add", Displace(Ellipsoid((c[0], c[1], Z(0.3)), (r * 1.3, r, r * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))), stone, 0.1), 0.2))
    ground = field_from_ops(gops, config.vox(0.09), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the crest over the hump above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gorgon.py",
#  "items": [
#   {"id": "detail:gorgon", "name": "Gorgon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/gorgon.jpg", "hp": 114, "armor_class": 19, "challenge": 5.0, "stat_block": "Gorgon (SRD 5.1)", "engraved": "HP 114",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["monstrosity"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["desert", "forest", "grassland", "hills", "plane-of-earth"],
#     "features": ["cloven hooves", "horns", "iron plates", "petrifying breath", "rivets", "tail tuft"],
#     "gear": ["petrified goat"],
#     "origin": ["greek", "roman"],
#     "pose": ["head lowered, breathing vapour"],
#     "race": ["gorgon"],
#     "role": ["brute"],
#     "weapons": ["gore", "hooves", "petrifying breath"]}}
#  ]}
# ///
