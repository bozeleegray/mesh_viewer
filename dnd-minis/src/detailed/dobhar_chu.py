"""Dobhar-chú, Large, 50 mm base: the "water hound" of Irish folklore, a huge otter-like beast of the
loughs, larger and fiercer than any otter, said to be the king of otters. In the best-known tale it
seized a woman who had gone down to wash at the shore of Glenade Lough in Co. Leitrim, and its mate rose
whistling out of the water after her husband. Here it heaves itself out of the lough onto a shore rock,
forepaws planted, head raised and jaws open, with the woman's washing left behind on the stones.

Body: one seamless form swept along a Catmull-Rom spline with a changing section (the Giant Weasel's
method, `giant_weasel.catmull`), at hound size and otter proportions: a broad, flat skull with small ears
set low, a blunt muzzle with whisker pads, a neck as thick as the head, a long, heavy body and a thick,
tapering rudder of a tail, flattened top to bottom. The coat is short, sleek and wet (`canine.fur_pass`),
lying back along the body.

Built here:
- Head: beady eyes with a highlight bump, small round ears, a nose pad, whisker pads with whiskers (resin),
  the jaws open on canines.
- Forelegs: short and thick, the forepaws planted on the rock, webbed between the toes, with claws.
  The hindquarters are under water; only the haunches break the surface.
- Base (rocky): the lough over the back of the base, with ripple rings where the body and tail break the
  surface and a clump of reeds; a shingle shore in front with the shore rock, and the washing left on a
  flat stone: a folded linen cloth and a wooden washing beetle (bat).

FDM: no whiskers, thicker reed blades, the cloth folds and the beetle handle thicker.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Func, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bodyfur import LockFur, limb_regions, spline_regions
from detailed.canine import FlatCone, _n, fur_pass
from detailed.giant_weasel import catmull, frame_at

META = {"name": "Dobhar-chu", "diam": 50.0, "size": "L", "height": 22.0, "color": (78, 62, 46)}
TAGS = {"category": "monster", "race": "dobhar-chu", "creature_type": "monstrosity", "role": "lake hunter",
        "weapons": ["bite", "claws"], "gear": ["washing beetle", "linen"], "armor": "none",
        "features": ["giant otter", "sleek wet fur", "whiskers", "webbed paws", "rudder tail", "fangs", "lough", "reeds"],
        "pose": "climbing out of the water onto a rock, head raised, jaws open"}
# spline from the nose to the tail tip (x, y, z above the base top): the forequarters raised on the
# shore rock, the body sloping down into the lough, the tail trailing round to its left in the water
CTRL = [(0.0, -18.6, 15.6), (0.0, -16.4, 16.6), (0.0, -13.8, 16.4), (0.0, -11.4, 14.6), (0.0, -8.6, 12.4),
        (0.0, -5.0, 10.4), (0.0, -1.2, 7.6), (0.3, 2.8, 4.8), (0.9, 6.6, 2.7), (2.4, 10.4, 1.9),
        (5.4, 13.8, 1.7), (9.6, 15.4, 1.8), (13.8, 13.8, 2.4)]
WATER = 2.0  # lough surface above the base top
TOP = None


def profile(u):
    """(half width, half height) of the body section in mm at u (0 = nose, 1 = tail tip)."""
    k = np.array([(0.0, 0.6, 0.55), (0.025, 1.5, 1.25), (0.05, 2.3, 1.75), (0.085, 3.0, 2.15), (0.12, 3.1, 2.3),
                  (0.16, 3.0, 2.6), (0.22, 3.3, 3.1), (0.3, 3.9, 3.6), (0.4, 4.1, 3.7), (0.5, 3.8, 3.4),
                  (0.57, 3.1, 2.6), (0.65, 2.5, 1.7), (0.78, 1.8, 1.15), (0.9, 1.2, 0.8), (1.0, 0.45, 0.4)])
    return float(np.interp(u, k[:, 0], k[:, 1])), float(np.interp(u, k[:, 0], k[:, 2]))


def build(seed=1722):
    global TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.12, 0.13))
    rh, rf = config.r_haft, config.r_feature
    Wz = H + WATER
    pts, u = catmull([(x, y, H + z) for x, y, z in CTRL], n=360)
    tang = np.gradient(pts, axis=0)
    N = len(pts) - 1
    ops = []
    for i in range(0, len(pts), 2):
        w, hh = profile(u[i])
        ops.append(("add", Ellipsoid(pts[i], (w, np.linalg.norm(tang[i]) * 1.8 + 0.4, hh), frame_at(tang[i])), 0.9))
    # ---- forelegs: short and thick, the paws planted on the shore rock
    ROCK_TOP = H + 6.0
    legsegs, paws = [], []
    i_sh = int(0.27 * N)
    Rs = frame_at(tang[i_sh])
    for sx in (-1, 1):
        sh = pts[i_sh] + Rs[:, 0] * sx * 2.6 - Rs[:, 2] * 1.6
        el = np.array([sx * 3.6, sh[1] + 0.6, sh[2] - 3.2])
        wr = np.array([sx * 3.9, sh[1] - (2.0 if sx < 0 else 1.2), ROCK_TOP + 1.1])
        ops.append(("add", Ellipsoid(sh + np.array([sx * 0.3, 0.3, 0.8]), (1.8, 2.4, 2.8), rot_matrix(-20, 0, 0)), 1.0))  # shoulder
        ops.append(("add", Cone(sh, el, 1.9, 1.5), 0.9))
        ops.append(("add", Cone(el, wr, 1.5, 1.15), 0.6))
        pc = wr + np.array([sx * 0.15, -1.0, -0.65])
        ops.append(("add", Ellipsoid(pc, (1.6, 1.9, 0.62), rot_matrix(0, 0, sx * 8)), 0.5))  # webbed paw
        for tk in range(5):
            a = math.radians(sx * 8 + (tk - 2) * 17)
            d = np.array([math.sin(a), -math.cos(a), 0.0])
            ops.append(("add", Sphere(pc + d * 1.75 + np.array([0, 0, 0.05]), 0.42), 0.2))  # toe beads
        paws.append((pc, sx))
        legsegs += [(sh, el, 1.9), (el, wr, 1.5)]
    # ---- haunches breaking the surface, the hind legs below it
    i_hp = int(0.52 * N)
    Rh_ = frame_at(tang[i_hp])
    for sx in (-1, 1):
        hp = pts[i_hp] + Rh_[:, 0] * sx * 2.4
        ops.append(("add", Ellipsoid(hp + np.array([sx * 0.4, 0, -0.6]), (2.0, 3.0, 2.6), rot_matrix(25, 0, 0)), 1.0))
        ops.append(("add", Cone(hp, np.array([sx * 4.0, hp[1] - 1.0, H + 0.2]), 1.8, 1.3), 0.8))
    f = field_from_ops(ops, h, pad=2.0)
    # ---- coat: short, sleek, wet fur lying back along the body
    regions = spline_regions(pts, u, profile, [
        (0.0, 0.06, 0.3, 0.5, 0.02),    # muzzle
        (0.06, 0.2, 0.5, 1.1, 0.07),    # skull and neck
        (0.2, 0.55, 0.6, 1.5, 0.1),     # body: wet locks
        (0.55, 1.0, 0.45, 0.9, 0.05),   # tail: short, sleek
    ], seed, pieces=5, droop=0.2, pad=1.0)
    regions += limb_regions(legsegs, seed + 40, 0.45, 0.9, 0.06)
    body_fur = LockFur([], (0, 0.9, -0.4), 0.55, 1.3, 0.08, seed + 70)
    quiet = [(pts[0], pts[int(0.03 * N)], 1.2)] + [(pc, pc + np.array([0, -1.8, 0]), 1.4) for pc, _ in paws]
    fur_pass(f, regions, body_fur, quiet=quiet, band=0.9)
    # ---- claws
    for pc, sx in paws:
        for tk in range(5):
            a = math.radians(sx * 8 + (tk - 2) * 17)
            d = np.array([math.sin(a), -math.cos(a), 0.0])
            b = pc + d * 2.05 + np.array([0, 0, 0.05])
            f.add(Cone(b, b + d * 0.75 + np.array([0, 0, -0.35]), rh(0.24), rf(0.1)), k=0.04)
    # ---- head: beady eyes, small round ears, nose pad, whisker pads and whiskers, the jaws open
    ih = int(0.07 * N)
    Rh = frame_at(tang[ih])
    hx, hy, hz = Rh[:, 0], Rh[:, 1], Rh[:, 2]
    w, hh = profile(u[ih])
    for sx in (-1, 1):
        e = pts[ih] + hx * sx * (w - 0.55) + hz * 0.95 - hy * 0.3
        f.add(Sphere(e, 0.62), k=0.1)
        f.add(Sphere(e + hx * sx * 0.32 - hy * 0.25 + hz * 0.28, 0.24), k=0.03)  # highlight bump
        ea = pts[int(0.125 * N)] + hx * sx * 2.75 + hz * 1.3
        f.add(Ellipsoid(ea, (0.55, 0.75, 0.8), Rh), k=0.25)  # small round ear set low
        f.sub(Sphere(ea - hy * 0.45 + hx * sx * 0.15, 0.36), k=0.06)
        wp = pts[int(0.022 * N)] + hx * sx * 0.95 - hz * 0.15
        f.add(Sphere(wp, 0.7), k=0.25)  # whisker pad
        for zz in (0.3, -0.05, -0.4):  # whisker pores
            f.sub(Sphere(wp + hx * sx * 0.55 + hz * zz - hy * 0.1, 0.12), k=0.02)
    if not config.FDM:  # whiskers: raised strands laid along the cheeks, fanning back
        i0, i1 = int(0.02 * N), int(0.09 * N)
        R0, R1 = frame_at(tang[i0]), frame_at(tang[i1])
        w0, w1 = profile(u[i0])[0], profile(u[i1])[0]
        for sx in (-1, 1):
            for zz0, zz1 in ((0.25, 0.85), (0.0, 0.1), (-0.25, -0.75)):
                a0 = pts[i0] + R0[:, 0] * sx * (w0 - 0.1) + R0[:, 2] * zz0
                a1 = pts[i1] + R1[:, 0] * sx * (w1 - 0.15) + R1[:, 2] * zz1
                f.add(Cone(a0, a1, rf(0.18), rf(0.16)), k=0.03)
    f.add(Ellipsoid(pts[0] - hy * 0.2 + hz * 0.3, (0.75, 0.5, 0.45), Rh), k=0.15)  # nose pad
    for sx in (-1, 1):
        f.sub(Sphere(pts[0] - hy * 0.55 + hz * 0.3 + hx * sx * 0.32, 0.17), k=0.03)  # nostrils
    up = pts[int(0.035 * N)] - hz * 0.95
    f.sub(Ellipsoid(up + hy * 0.3, (0.95, 2.1, 0.5), Rh), k=0.1)  # palate
    hinge = pts[int(0.09 * N)] - hz * 1.2
    ja = math.radians(34.0)
    dj = _n(-hy * math.cos(ja) - hz * math.sin(ja))
    nj = np.cross(hx, -dj)
    jt = hinge + dj * 3.4
    f.add(Cone(hinge, jt, 1.25, rh(0.85)), k=0.4)  # lower jaw
    f.add(Ellipsoid(hinge + dj * 1.6 - nj * 0.3, (1.3, 0.9, 1.6), Rh), k=0.4)  # chin and throat
    for sx in (-1, 1):
        q = up + hx * sx * 0.62 - hy * 1.25
        f.add(Cone(q, q - hz * 0.95, rf(0.28), rf(0.12)), k=0.03)  # upper canine
        ql = jt + hx * sx * 0.48 + nj * 0.45 - dj * 0.35
        f.add(Cone(ql, ql + nj * 0.85, rf(0.26), rf(0.12)), k=0.03)  # lower canine
        for t in (0.3, 0.55):  # cheek teeth along the jaw
            qt = hinge + dj * (3.4 * t + 0.8) + hx * sx * 0.75 + nj * 0.6
            f.add(Cone(qt, qt + nj * 0.35, rf(0.22), rf(0.14)), k=0.03)
    # clip at the water: the lough surface covers everything below it
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (Wz - 0.5) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(pts[int(0.12 * N)], (0, 0, 1), t_max=6.0)
    TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()

    # ---- ground: the lough over the back, a shingle shore in front, the shore rock and the washing
    rng = np.random.default_rng(seed)
    nz = Noise3(1.0, seed + 3)
    wn = Noise3(1.4, seed + 7)
    shore = lambda x: -1.2 + 1.4 * np.sin(0.21 * x + 0.8) + 0.5 * np.sin(0.53 * x + 2.0)  # noqa: E731
    rings = [(0.6, 5.2, 1.0), (1.8, 9.0, 0.7), (13.0, 13.6, 0.8), (-12.0, 12.0, 0.5)]

    def water(X, Y, Z):
        rip = 0.06 * wn(X, Y, Z * 0 + 1.0)
        for (rx, ry, a) in rings:
            q = np.sqrt((X - rx) ** 2 + (Y - ry) ** 2)
            rip = rip + a * 0.16 * np.cos(q * 2 * math.pi / 1.8) * np.exp(-q / 4.0)
        # the surface shelves down to the shingle at the water's edge instead of ending in a step
        level = H + 0.25 + (WATER - 0.25) * np.clip((Y - shore(X)) / 3.5, 0.0, 1.0) ** 0.7
        return np.maximum(Z - (level + rip), np.maximum((H - 0.6) - Z, (shore(X) - 0.6) - Y))
    gops = [("add", Func(water, (-R_top, -6.0, H - 0.7), (R_top, R_top, Wz + 0.6)), 0.0)]
    crag = lambda n: (lambda X, Y, Z: 0.5 * n(X, Y, Z) - 0.2 * np.abs(n(X * 1.8, Y * 1.8, Z * 1.8)))  # noqa: E731
    # the shore rock under the forepaws: a broad, flat-topped boulder
    gops.append(("add", Displace(Ellipsoid((0.0, -12.0, H + 2.6), (7.0, 4.6, 3.6), rot_matrix(4, -3, 8)),
                                 crag(Noise3(2.2, seed + 4)), 0.6), 0.0))
    gops.append(("add", Displace(Ellipsoid((-1.0, -12.4, H + 3.9), (5.6, 3.6, 2.2)), crag(Noise3(1.8, seed + 5)), 0.35), 0.8))
    gops.append(("add", Displace(Ellipsoid((5.4, -8.0, H + 1.0), (2.6, 2.2, 1.8)), crag(Noise3(1.5, seed + 6)), 0.4), 0.5))
    # shingle along the shore
    for k in range(40):
        x, y = rng.uniform(-R_top, R_top), rng.uniform(-R_top, 2.5)
        if np.hypot(x, y) > R_top - 1.2 or y > shore(x) + 1.6 or np.hypot(x / 8.0, (y + 12.0) / 5.4) < 1.0:
            continue
        if np.hypot(x + 11.5, y + 9.5) < 5.0:  # keep clear of the washing stone
            continue
        r = rng.uniform(0.6, 1.3)
        gops.append(("add", Ellipsoid((x, y, H + 0.05), (r, r * rng.uniform(0.6, 0.9), r * 0.5), rot_matrix(0, 0, rng.uniform(0, 180))), 0.2))
    # the washing stone with the washing left on it: a folded linen cloth and a wooden washing beetle
    ws = np.array([-11.5, -9.5, H])
    gops.append(("add", Displace(Box(ws + np.array([0, 0, 0.8]), (4.2, 3.2, 1.2), 0.9, rot_matrix(0, 0, -18)),
                                 crag(Noise3(1.6, seed + 8)), 0.3), 0.3))
    Rw = rot_matrix(0, 0, -24)
    st = H + 2.0  # top of the washing stone
    cc = ws + Rw @ np.array([-0.6, 0.4, 0.0])
    fold_t = config.fdm_pick(0.5, 0.7)
    for k in range(3):  # three layers of the folded cloth, each a little smaller
        gops.append(("add", Box(cc + Rw @ np.array([0.1 * k, -0.08 * k, 0]) + np.array([0, 0, st + fold_t * (k + 0.5)]),
                                (2.4 - 0.15 * k, 1.8 - 0.1 * k, fold_t * 0.5), 0.25, Rw), 0.08))
    # a corner of the cloth hanging over the stone edge, draped to the shingle
    hc0 = cc + Rw @ np.array([-2.3, -1.2, 0]) + np.array([0, 0, st + 0.3])
    gops.append(("add", Box(hc0 + Rw @ np.array([-0.5, -0.3, -0.8]), (0.55, 1.3, 1.2), 0.25, Rw @ rot_matrix(0, 25, 0)), 0.2))
    # washing beetle: a flat paddle with a round handle, lying across the stone toward the water
    Rb = rot_matrix(0, 0, 40)
    bc = ws + Rb @ np.array([0.0, -2.6, 0]) + np.array([2.6, 0.6, st + 0.5])
    gops.append(("add", Box(bc, (1.1, 2.4, 0.42), 0.3, Rb), 0.0))
    hd = Rb @ np.array([0, 1.0, 0])
    gops.append(("add", Cone(bc + hd * 2.3, bc + hd * 5.2 + np.array([0, 0, -0.4]), rh(0.5), rh(0.42)), 0.15))
    gops.append(("add", Sphere(bc + hd * 5.3 + np.array([0, 0, -0.42]), rh(0.55)), 0.1))  # knob
    gops.append(("add", Cone(bc + hd * 5.2 + np.array([0, 0, -0.4]), bc + hd * 5.3 + np.array([0, 0, -1.4]), rh(0.45), rh(0.45)), 0.1))
    # reeds in the water at the back right
    for (rx, ry, n) in ((-14.0, 9.0, 9), (-8.0, 17.0, 6)):
        for k in range(n):
            a = 2 * math.pi * k / n + rng.uniform(-0.3, 0.3)
            g0 = np.array([rx + rng.uniform(-1.2, 1.2), ry + rng.uniform(-1.2, 1.2), Wz - 0.4])
            lean = np.array([math.cos(a) * 0.09, math.sin(a) * 0.09, 1.0])
            L = rng.uniform(6.0, 10.5)
            mid = g0 + lean * L * 0.55
            tip = g0 + _n(lean + np.array([math.cos(a) * 0.12, math.sin(a) * 0.12, 0])) * L
            side = np.array([-math.sin(a), math.cos(a), 0.0])
            t_bl = config.fdm_pick(0.8, 1.15)
            gops.append(("add", FlatCone(g0, mid, config.fdm_pick(0.75, 0.9), config.fdm_pick(0.6, 0.8), t_bl, side, rr=0.1), 0.06))
            gops.append(("add", FlatCone(mid, tip, config.fdm_pick(0.6, 0.8), config.fdm_pick(0.4, 0.7), t_bl, side, rr=0.1), 0.04))
        c = np.array([rx + 0.2, ry, Wz + 8.0])
        gops.append(("add", Cone(np.array([rx + 0.2, ry, Wz - 0.4]), c, rh(0.5), rh(0.45)), 0.1))  # a bulrush
        gops.append(("add", Ellipsoid(c + np.array([0, 0, 1.4]), (0.75, 0.75, 1.7)), 0.15))
        gops.append(("add", Cone(c + np.array([0, 0, 2.9]), c + np.array([0, 0, 4.0]), rh(0.4), rf(0.2)), 0.05))
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.7) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.broadcast_to(np.hypot(Xg, Yg), ground.d.shape) - (R_top - 0.15)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + ground.to_manifold() + m_body
    parts = out.decompose()
    if len(parts) > 1:  # drop any crumb that does not touch the figure or the base
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Crown of the head above the base top."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dobhar_chu.py",
#  "items": [
#   {"id": "detail:dobhar_chu", "name": "Dobhar-chu", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/dobhar_chu.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["hills", "water"],
#     "features": ["fangs", "giant otter", "lough", "reeds", "rudder tail", "sleek wet fur", "webbed paws", "whiskers"],
#     "gear": ["linen", "washing beetle"],
#     "origin": ["irish"],
#     "pose": ["climbing out of the water onto a rock, head raised, jaws open"],
#     "race": ["dobhar-chu"],
#     "role": ["lake hunter"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
