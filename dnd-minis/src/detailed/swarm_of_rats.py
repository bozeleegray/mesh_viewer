"""Swarm of Rats (new monster), Medium, 25 mm base: a seething heap of rats pouring out of a broken
sewer grate across wet cobbles, some climbing over the others, heads up and snapping.

Each rat is built from one parametric spline body (`rat_ops`, the swept-section technique of the
Giant Weasel at small scale): a narrow pointed snout (sturdier on FDM) with large, thin round ears,
beady eyes close to the snout, whisker pads dotted with follicles (resin), a nose and incisors, a
plump body, short legs with small feet and a long, thin, naked tail that curls away. Each rat takes a
size, a nose-up pitch, raised forepaws (rearing) or only its forequarters (emerging), and an open
mouth (a dropped lower jaw on long incisors; resin). Eight rats: one scrambling steeply up over the
others, one rearing on top of the heap, one coming up out of the drain between the broken bars, the
rest at different headings and sizes with their tails tangled. Fur: short streaks lying back along
each rat (anisotropic noise in the nearest rat's frame; resin).

Base (cobblestone, a sewer): a broken iron grate (bars and a frame, riveted, pitted with rust on
resin) over a drain pit cut into the base, with standing water rippling round the emerging rat; wet
puddles (resin; on FDM they leave webs in the cobble joints), a broken crock, a rag, a dropped coin
pouch with coins spilled from its mouth, a gnawed bone and a cheese rind.

Engraved HP 24 (SRD 5.1 Swarm of Rats).

Conventions: millimetres, Z up, the swarm faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.parts import bone_ops

META = {"name": "Swarm of Rats", "diam": 25.0, "size": "M", "height": 8.0, "color": (122, 108, 100)}
TAGS = {"category": "monster", "race": "swarm of rats", "creature_type": "beast", "role": "swarm",
        "weapons": ["bites"], "gear": ["grate", "bone", "cheese"], "armor": "none",
        "features": ["swarm", "tails", "whiskers", "climbing"], "pose": "pouring out of a drain"}


def catmull(ctrl, n=60):
    P = np.asarray(ctrl, float)
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    pts = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1], C[i], C[i + 1], C[i + 2]
        for t in np.linspace(0, 1, 12, endpoint=False):
            t2, t3 = t * t, t * t * t
            pts.append(0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    pts.append(P[-1])
    pts = np.asarray(pts)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    si = np.linspace(0, s[-1], n)
    return np.stack([np.interp(si, s, pts[:, k]) for k in range(3)], 1), si / s[-1]


def frame_at(t):
    t = _n(t)
    x = _n(np.cross(t, (0, 0, 1.0)))
    z = np.cross(x, t)
    return np.stack([x, t, z], 1)


def rat_ops(pos, yaw, head_up=0.0, tail_curl=1.0, ground=0.0, s=1.0, pitch=0.0, rear=False, emerge=False):
    """One rat: body along a short spline from the snout (local -y) to the rump, legs, ears, tail.
    pos: rump-ish centre on its support (x, y, z of the belly); yaw in degrees; ground: z of the
    floor under the feet; s: size; pitch: nose-up tilt in degrees (climbing or rearing); rear: forepaws
    raised off the ground; emerge: only the forequarters, coming up out of the drain (no hind legs or
    tail). Returns (ops, detail list of (eye pos, snout pos, frame))."""
    R = rot_matrix(0, 0, yaw) @ rot_matrix(-pitch, 0, 0)
    P = lambda q: np.asarray(pos, float) + R @ (s * np.asarray(q, float))
    rh, rf = config.r_haft, config.r_feature
    ctrl = [P((0, -4.6, 1.1 + head_up)), P((0, -3.4, 1.4 + head_up * 0.7)), P((0, -1.8, 1.6 + head_up * 0.3)),
            P((0, 0.0, 1.7)), P((0, 1.8, 1.55)), P((0, 2.8, 1.2))]
    pts, u = catmull(ctrl, n=50)
    tang = np.gradient(pts, axis=0)
    # a narrow, pointed snout (the old one read pig-like), widening behind the eyes
    sn = config.fdm_pick((0.2, 0.24, 0.4, 0.44, 0.68, 0.7), (0.3, 0.3, 0.55, 0.52, 0.8, 0.75))  # FDM keeps a sturdier snout
    prof = np.array([(0.0, sn[0], sn[1]), (0.12, sn[2], sn[3]), (0.25, sn[4], sn[5]), (0.34, 0.75, 0.75), (0.55, 1.25, 1.1),
                     (0.8, 1.35, 1.15), (1.0, 0.75, 0.7)])
    ops = []
    for i in range(0, len(pts), 2):
        w = float(np.interp(u[i], prof[:, 0], prof[:, 1]))
        hh = float(np.interp(u[i], prof[:, 0], prof[:, 2]))
        ops.append(("add", Ellipsoid(pts[i], (w * s, np.linalg.norm(tang[i]) * 1.8 + 0.15, hh * s), frame_at(tang[i])), 0.25 * s))
    Rh = frame_at(tang[8])
    for sx in (-1, 1):
        ear = pts[13] + (Rh[:, 0] * sx * 0.6 + Rh[:, 2] * 0.62) * s
        ops.append(("add", Ellipsoid(ear, np.array([0.5, 0.28, 0.55] if not config.FDM else [0.58, 0.58, 0.55]) * s, Rh @ rot_matrix(0, sx * -20, 0)), 0.1))  # large, thin round ear
    # legs: short, to the floor (or to whatever the rat stands on)
    for ui, yo in ((0.32, -1.6), (0.78, 1.2)):
        if emerge and yo > 0:
            continue
        for sx in (-1, 1):
            hip = P((sx * 0.7, yo, 1.3))
            if rear and yo < 0:  # forepaws raised and spread, clawing at the air
                ft = P((sx * 1.0, yo - 1.5, 1.0 + 0.3 * sx))
                ops.append(("add", Cone(hip, ft, rh(0.4), rh(0.33)), 0.15))
                ops.append(("add", Ellipsoid(ft + R @ np.array([0, -0.25, 0.1]), (0.3, 0.42, 0.22), R), 0.1))
                continue
            ft = P((sx * 1.05, yo - 0.4, 0.0))
            ft[2] = max(ft[2], ground) + 0.2
            ops.append(("add", Cone(hip, ft, rh(0.4), rh(0.33)), 0.15))
            ops.append(("add", Ellipsoid(ft + R @ np.array([0, -0.3, -0.05]), (0.35, 0.55, 0.22)), 0.1))
    # tail: long, thin, naked, curling away and dropping to the floor
    t0 = pts[-1]
    tail = [t0] if not emerge else []
    for k in range(1, 12):
        a = math.radians(k * 14 * tail_curl)
        q = P((math.sin(a) * 0.75 * k, 2.8 + 0.62 * k * math.cos(a * 0.5), 1.0))
        q[2] = max(ground + 0.35, t0[2] - 0.45 * k)
        tail.append(q)
    for i in range(len(tail) - 1 if not emerge else 0):
        ops.append(("add", Cone(tail[i], tail[i + 1], rh(0.42 - 0.02 * i), rh(0.4 - 0.02 * i)), 0.05))
    eyes = [(pts[8] + (Rh[:, 0] * sx * 0.48 + Rh[:, 2] * 0.22) * s, sx) for sx in (-1, 1)]  # closer to the snout
    return ops, (eyes, pts[0], Rh, s, pts, R)


def build(seed=24):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.065, 0.075))
    rf = config.r_feature
    # rats: (x, y, z of belly, yaw, head up, tail curl); the middle two climb on the others
    # (x, y, belly z, yaw, head up, tail curl, size, pitch, mouth open, rearing, emerging)
    spec = [(-4.2, -2.0, 0.0, -20, 0.6, 1.4, 1.0, 0, True, False, False),
            (3.6, -3.2, 0.0, 25, 0.4, -1.3, 0.85, 0, False, False, False),
            (0.2, -6.6, 0.0, 5, 1.1, 1.6, 1.12, 0, True, False, False),
            (-6.0, 3.6, 0.0, -60, 0.2, -1.6, 0.8, 0, False, False, False),
            (5.4, 3.2, 0.0, 70, 0.3, 1.2, 0.95, 0, True, False, False),
            (-1.4, 0.6, 2.0, -10, 0.8, -1.8, 1.0, 24, False, False, False),  # scrambling steeply up over the others
            (2.6, 0.6, 1.7, 30, 0.6, 1.5, 0.95, 42, True, True, False),  # rearing on top of the heap, forepaws up
            (1.1, 8.8, -1.9, 0, 0.6, 1.0, 0.9, 62, True, False, True)]  # coming up out of the drain
    ops, details = [], []
    for (x, y, z, yaw, up, curl, sc, pt, mo, rr, em) in spec:
        sc = config.fdm_pick(sc, max(sc, 1.0))  # no undersized rats on FDM
        o, d = rat_ops((x, y, H + z), yaw, head_up=up, tail_curl=curl, ground=H, s=sc, pitch=pt, rear=rr, emerge=em)
        ops += o
        details.append((d, mo))
    f = field_from_ops(ops, h, pad=1.2)
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.4
    n1 = Noise3(0.35, seed)
    f.d[band] = (f.d[band] + config.fdm_pick(0.03, 0.05) * np.broadcast_to(n1(X, Y, Z), f.d.shape)[band]).astype(np.float32)
    if not config.FDM:
        # fur: short streaks lying back along each rat (anisotropic noise in the nearest rat's frame)
        idx = np.nonzero(np.abs(f.d) < 0.3)
        Pb = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
        cs = np.array([d[4][len(d[4]) // 2] for d, _ in details])
        near = np.argmin(((Pb[:, None, :] - cs[None]) ** 2).sum(-1), axis=1)
        nf = Noise3(1.0, seed + 3)
        val = np.zeros(len(Pb))
        for k, (d, _) in enumerate(details):
            sel = near == k
            q = (Pb[sel] - cs[k]) @ d[5]  # into the rat's frame (local y runs nose to tail)
            val[sel] = nf(q[:, 0] / 0.16, q[:, 1] / 0.7, q[:, 2] / 0.16)
        f.d[idx] = (f.d[idx] + 0.018 * val).astype(np.float32)
    for (eyes, snout, Rh, sc, pts_, Rr), mouth in details:
        hx, hy, hz = Rh[:, 0], Rh[:, 1], Rh[:, 2]
        for e, sx in eyes:
            f.add(Sphere(e, 0.2 * sc), k=0.02)
        f.add(Sphere(snout - hy * 0.1, 0.17 * sc), k=0.04)  # nose
        if mouth and not config.FDM:  # jaws parted on the long yellow incisors
            f.add(Ellipsoid(pts_[4] - hz * 0.52 * sc - hy * 0.1, np.array([0.34, 0.75, 0.3]) * sc, Rh @ rot_matrix(14, 0, 0)), k=0.08)  # dropped lower jaw
            f.sub(Ellipsoid(pts_[3] - hz * 0.24 * sc, np.array([0.24, 0.7, 0.11]) * sc, Rh @ rot_matrix(-6, 0, 0)), k=0.04)  # the gape
            f.add(Cone(snout - hz * 0.12 + hy * 0.12, snout - hz * 0.42 + hy * 0.08, rf(0.12), rf(0.1)), k=0.01)  # upper incisors
            f.add(Cone(pts_[3] - hz * 0.62 * sc - hy * 0.1, pts_[2] - hz * 0.4 * sc - hy * 0.12, rf(0.13), rf(0.12)), k=0.02)  # lower
        else:
            f.add(Cone(snout - hz * 0.2, snout - hz * 0.45 - hy * 0.05, rf(0.1), rf(0.06)), k=0.01)  # incisors
        for sx in (-1, 1):  # whisker pads swelling each side of the snout, dotted with follicles (resin)
            wp = pts_[3] + (hx * sx * 0.3 + hz * 0.02) * sc
            if not config.FDM:
                f.add(Sphere(wp, 0.27 * sc), k=0.1)
                for j in range(3):
                    f.sub(Sphere(wp + (hx * sx * 0.25 + hy * (0.1 * j - 0.1) + hz * (0.08 - 0.08 * j)) * sc, 0.06), k=0.01)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    # ---- sewer floor: broken grate over a drain, a bone, a cheese rind
    T = H + 0.1
    gops = []
    gc = np.array([0.5, 7.8, T + 0.35])
    Rg = rot_matrix(0, 0, 8)
    bar = config.fdm_pick(0.3, 0.5)
    gops.append(("add", Box(gc, (4.4, 2.6, config.fdm_pick(0.35, 0.5)), 0.1, Rg), 0.0))  # frame
    gops.append(("sub", Box(gc + np.array([0, 0, 0.1]), (config.fdm_pick(3.8, 3.5), config.fdm_pick(2.0, 1.7), 0.6), 0.05, Rg), 0.02))
    for k in range(-3, 4):
        if k in (0, 1):
            continue  # two bars broken out
        q = gc + Rg @ np.array([k * 1.05, 0, 0])
        gops.append(("add", Box(q, (bar, 2.2, config.fdm_pick(0.3, 0.5)), 0.05, Rg), 0.02))
    gops.append(("add", Box(gc + Rg @ np.array([0.5, -2.2, 0.4]), (bar, 1.2, config.fdm_pick(0.3, 0.5)), 0.05, Rg @ rot_matrix(0, 25, 60)), 0.02))  # a bent bar
    for cx_ in (-4.0, 4.0):  # rivets at the frame corners and along the sides
        for cy_ in (-2.25, 0.0, 2.25):
            gops.append(("add", Sphere(gc + Rg @ np.array([cx_, cy_, config.fdm_pick(0.35, 0.5)]), config.fdm_pick(0.3, 0.5)), 0.03))
    if not config.FDM:  # rust pitting on the iron
        rng = np.random.default_rng(seed + 2)
        for k in range(26):
            q = gc + Rg @ np.array([rng.uniform(-4.3, 4.3), rng.choice([-2.4, 2.4]) + rng.uniform(-0.15, 0.15), 0.36])
            gops.append(("sub", Sphere(q, rng.uniform(0.08, 0.14)), 0.02))
    # wet puddles in the hollows between the cobbles: smooth, flat, glassy
    for (x, y, rx, ry, a) in ((-8.0, 5.6, 2.2, 1.4, 20), (6.8, -8.0, 1.8, 1.2, -35), (-3.6, -9.8, 1.4, 0.9, 10)) if not config.FDM else ():  # (resin: on FDM they leave webs in the cobble joints)
        gops.append(("add", Ellipsoid((x, y, T - 0.12), (rx, ry, 0.34), rot_matrix(0, 0, a)), 0.3))
    # refuse: a broken crock, a rag and a dropped coin pouch with a few coins spilled from its mouth
    gops.append(("add", Ellipsoid((-9.2, 1.4, T + 0.3), (0.9, 0.7, 0.55)), 0.1))
    if not config.FDM:
        gops.append(("sub", Ellipsoid((-9.0, 1.6, T + 0.85), (0.6, 0.4, 0.45)), 0.05))  # its broken mouth
    gops.append(("add", Box((9.4, 0.8, T + 0.15), (1.0, 0.7, 0.32), 0.12, rot_matrix(4, -5, 40)), 0.15))  # rag
    pc = np.array([-6.6, -7.8, T + 0.6])
    gops.append(("add", Ellipsoid(pc, (0.95, 0.85, 0.75)), 0.1))  # pouch
    gops.append(("add", Cone(pc + (0.4, -0.6, 0.35), pc + (0.8, -1.0, 0.45), 0.42, 0.5), 0.1))  # gathered neck
    gops.append(("add", Torus(pc + (0.45, -0.65, 0.38), _n((0.4, -0.4, 0.1)), 0.42, config.fdm_pick(0.3, 0.5)), 0.03))  # drawstring
    for (dx, dy, a) in ((1.5, -1.6, 0), (2.0, -1.0, 20), (1.2, -2.3, -15)):
        gops.append(("add", Cone(np.array([pc[0] + dx, pc[1] + dy, T + 0.05]), np.array([pc[0] + dx, pc[1] + dy, T + config.fdm_pick(0.45, 0.8)]), 0.55, 0.55), 0.02))  # coins
    gops += bone_ops((-9.4, -4.0, T + 0.3), (-7.4, -7.0, T + 0.3), r=0.4, knob=0.7)
    gops.append(("add", Box((8.6, -5.0, T + 0.4), (1.2, 0.5, 0.4), 0.15, rot_matrix(0, 0, 30)), 0.0))  # cheese rind
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    # the drain under the grate: a pit cut into the base with dark water standing in it, rippling
    df = field_from_ops([("add", Box(gc + np.array([0, 0, -0.9]), (3.3, 1.6, 1.3), 0.3, Rg), 0.0)], config.vox(0.1), pad=0.4)
    base = base - df.to_manifold()
    wops = [("add", Box(gc + np.array([0, 0, -1.98]), (3.4, 1.7, 0.33), 0.1, Rg), 0.0)]
    for rr_ in (0.9, 1.5):  # ripples round the emerging rat
        wops.append(("add", Torus(np.array([1.1, 7.6, gc[2] - 1.95]), (0, 0, 1.0), rr_, 0.36), 0.1))
    wf = field_from_ops(wops, config.vox(0.08), pad=0.4)
    return base + wf.to_manifold() + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the heap above the base top."""
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swarm_of_rats.py",
#  "items": [
#   {"id": "detail:swarm_of_rats", "name": "Swarm of Rats", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 8.0, "preview": "dnd-minis/previews/detail/swarm_of_rats.jpg", "hp": 24, "armor_class": 10, "challenge": 0.25, "stat_block": "Swarm of Rats (SRD 5.1)", "engraved": "HP 24",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "forest", "ruins", "sewer", "swamp", "urban"],
#     "features": ["climbing", "swarm", "tails", "whiskers"],
#     "gear": ["bone", "cheese", "grate"],
#     "pose": ["pouring out of a drain"],
#     "race": ["swarm of rats"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "weapons": ["bites"]}}
#  ]}
# ///
