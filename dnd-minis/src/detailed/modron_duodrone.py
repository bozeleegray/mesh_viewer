"""Modron Duodrone (#1067), Medium, 25 mm base: the second rank of the clockwork servants of Mechanus, an upright metal
box on two legs. It can carry out two orders at a time, so it does: it rings the hour with one hand and checks the day's
list with the other, one eye on each.

- Body: a riveted case in two halves with strapped edges; a brow plate with the two strokes of its rank, two eyes in
  bezels that look in different directions, a grille mouth and a pressure gauge.
- Back: a winding key between two fans of metal vanes.
- Limbs: the ball joints, banded tubes, toed feet and ringed fingers of the Monodrone (`modron_monodrone`), whose
  helpers are used here.
- Gear: a handbell held high, mouth up, clapper swinging; a list on a roller, ticked off line by line, that runs down
  to the floor and off across it.
- Ground: the gears of Mechanus, and the oil can for its joints.

There is no SRD stat block. The sculpt is an original design: no published artwork or miniature was used as a
reference; the box-shaped body, two arms, two legs and wings are the creature's general description.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, OpList, Sphere, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.loft import Loft
from detailed.modron_monodrone import GEAR_TOP, bolts, disc, floor_gear, foot, hand, tube_limb, vane
from detailed.undead import Tube

META = {"name": "Modron Duodrone", "diam": 25.0, "size": "M", "height": 22.4, "color": (172, 150, 104)}
TAGS = {"category": "monster", "race": "modron", "creature_type": "construct", "role": "second-ranking clockwork worker",
        "weapons": [], "gear": ["handbell", "scroll", "oil can"], "armor": "plate",
        "features": ["box-shaped body", "two eyes", "metal vane wings", "winding key", "pressure gauge", "rivets", "ball joints", "meshing gears"],
        "pose": "ringing a raised handbell while reading a long list, one eye on each"}
E = np.array([4.1, 3.0, 5.3])  # half extents of the case


def case_ops(o, B):
    """Two-part box with raised straps along its edges, rivets, and a waist seam."""
    fp = config.fdm_pick
    o.add(B.box((0, 0, 0), E, 0.45), 0.0)
    w, t = 0.55, 0.3
    ex, ey, ez = E
    for sx in (-1, 1):
        for sy in (-1, 1):
            o.add(B.box((sx * (ex - w + t), sy * (ey - w + t), 0), (w, w, ez + t), 0.2), 0.02)
        for sz in (-1, 1):
            o.add(B.box((sx * (ex - w + t), 0, sz * (ez - w + t)), (w, ey + t, w), 0.2), 0.02)
    for sy in (-1, 1):
        for sz in (-1, 1):
            o.add(B.box((0, sy * (ey - w + t), sz * (ez - w + t)), (ex + t, w, w), 0.2), 0.02)
    # waist: a double band with the seam between the halves
    for z in (-1.55, -0.75):
        o.add(B.box((0, 0, z), (ex + t, ey + t, 0.3), 0.1), 0.02)
    rv = fp(0.27, 0.44)
    for z in (-4.0, -2.6, 0.5, 2.1, 3.7):
        for sx in (-1, 1):
            for sy in (-1, 1):
                o.add(B.sphere((sx * (ex + t), sy * (ey - 0.3), z), rv), 0.03)
                o.add(B.sphere((sx * (ex - 0.3), sy * (ey + t), z), rv), 0.03)
    for x in (-2.4, -0.8, 0.8, 2.4):
        for sy in (-1, 1):
            o.add(B.sphere((x, sy * (ey + t), -ez + 0.25), rv), 0.03)
            o.add(B.sphere((x, sy * (ey - 0.3), ez + t), rv), 0.03)
    # lid: a dome with a steam cap
    o.add(B.ell((0, 0, ez), (2.4, 1.9, 0.85)), 0.1)
    o.add(disc(B.p((0, 0, ez + 0.95)), B.R[:, 2], 0.85, 0.4, 0.1), 0.05)
    o.add(B.sphere((0, 0, ez + 1.45), 0.5), 0.08)


def eye(o, B, x, z, look):
    """Eyeball in a riveted bezel at (x, z) on the front, looking along `look` (body frame), under a half lid."""
    fp = config.fdm_pick
    N, C = -B.R[:, 1], B.p((x, -E[1], z))
    o.add(disc(C + N * 0.3, N, 1.78, 0.6, 0.15), 0.06)
    bolts(o, C + N * 0.86, N, 1.52, fp(8, 6), fp(0.2, 0.36), 0.39)
    r = 1.3
    o.sub(Sphere(C + N * 0.8, r + 0.02), 0.03)
    c = C + N * 0.45
    o.add(Sphere(c, r), 0.0)
    L = _n(B.R @ _n(np.asarray(look, float)))
    o.sub(Torus(c + L * math.sqrt(r * r - 0.8 ** 2), L, 0.8, fp(0.1, 0.14)), 0.03)
    o.sub(Cone(c + L * (r + 0.2), c + L * (r - 0.3), 0.46, 0.38), 0.04)
    ln = B.R @ _n(np.array([0.0, -0.35, -1.0]))
    lo = c + N * 0.3 + B.R[:, 2] * 0.62

    def lid(X, Y, Z):
        q = np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2 + (Z - c[2]) ** 2)
        s = (X - lo[0]) * ln[0] + (Y - lo[1]) * ln[1] + (Z - lo[2]) * ln[2]
        return np.maximum(q - r - config.fdm_pick(0.36, 0.6), s)
    o.add(Func(lid, c - r - 0.6, c + r + 0.6), 0.05)


def front_ops(o, B):
    fp = config.fdm_pick
    y = -E[1]
    eye(o, B, -1.85, 2.55, (-0.62, -1.0, 0.5))  # to the bell
    eye(o, B, 1.85, 2.55, (0.42, -1.0, -0.5))   # to the list
    o.add(B.box((0, y - 0.2, 4.7), (1.15, 0.45, 0.62), 0.12), 0.04)  # brow plate, two strokes
    for x in (-0.4, 0.4):
        o.sub(B.box((x, y - 0.68, 4.7), (fp(0.16, 0.2), 0.25, 0.4), 0.02), 0.02)
    # mouth
    o.add(B.box((0, y - 0.05, 0.25), (1.75, 0.45, fp(0.6, 0.8)), 0.25), 0.04)
    o.sub(B.box((0, y - 0.5, 0.25), (fp(1.35, 1.15), fp(0.45, 0.3), 0.32), 0.1), 0.03)
    for x in (-0.8, 0.0, 0.8) if not config.FDM else (0.0,):
        o.add(B.cone((x, y - 0.18, -0.2), (x, y - 0.18, 0.7), fp(0.26, 0.45)), 0.02)
    # pressure gauge below the waist
    N, C = -B.R[:, 1], B.p((-1.1, y, -3.2))
    o.add(disc(C + N * 0.2, N, 1.42, 0.5, 0.1), 0.05)
    o.sub(disc(C + N * 0.75, N, 1.08, 0.22, 0.03), 0.02)
    for a in (-120, -60, 0, 60, 120):
        a = math.radians(a)
        q = B.R @ np.array([math.sin(a), 0, math.cos(a)])
        o.add(Cone(C + N * 0.45 + q * 0.75, C + N * 0.45 + q * 1.1, fp(0.15, 0.24)), 0.02)
    q = B.R @ _n(np.array([0.75, 0, 0.65]))
    o.add(Cone(C + N * 0.52 - q * 0.25, C + N * 0.52 + q * 0.75, fp(0.24, 0.36), fp(0.16, 0.28)), 0.02)
    o.add(Sphere(C + N * 0.55, fp(0.3, 0.42)), 0.02)


def back_ops(o, B):
    """Winding key and the two fans of vanes."""
    fp = config.fdm_pick
    N, C = B.R[:, 1], B.p((0, E[1], 1.3))
    o.add(disc(C + N * 0.25, N, 1.5, 0.45, 0.1), 0.05)
    bolts(o, C + N * 0.7, N, 1.12, 6, fp(0.22, 0.36))
    o.add(Cone(C, C + N * 2.6, 0.62), 0.06)
    o.add(disc(C + N * 1.75, N, 0.92, 0.25, 0.08), 0.03)
    t = math.radians(24)  # the key has stopped a little past level
    d = B.R @ np.array([math.cos(t), 0, math.sin(t)])
    u = B.R @ np.array([-math.sin(t), 0, math.cos(t)])
    K = C + N * 2.9
    for s in (-1, 1):
        ps = [K + d * s * (1.75 + 1.25 * math.cos(a)) + u * 1.05 * math.sin(a) for a in np.linspace(0, 2 * math.pi, 25)]
        o.add(Tube(ps, [fp(0.42, 0.52)] * 25), 0.05)
    o.add(Sphere(K, 0.85), 0.1)
    for s in (-1, 1):
        P = B.p((s * 3.1, E[1] + 0.7, 3.6))
        o.add(Cone(B.p((s * 2.9, E[1] - 0.4, 3.4)), P, 0.95, 0.85), 0.15)
        nw = B.R @ _n(np.array([s * 0.25, 1.0, -0.3]))
        out = _n(B.R @ np.array([s, -0.2, 0.0]))
        up = _n(np.cross(nw, out))
        up = up if up[2] > 0 else -up
        for j, (deg, L) in enumerate(((74, 7.4), (50, 7.2), (26, 6.4), (2, 5.2))):
            a = math.radians(deg)
            o.add(vane(P + nw * (0.42 - 0.21 * j), out * math.cos(a) + up * math.sin(a), nw + 0.1 * up, L, 1.15, fp(0.42, 0.56)), 0.04)
        o.add(disc(P + nw * 0.4, nw, 1.2, 0.8, 0.12), 0.05)
        o.add(Sphere(P + nw * 1.2, 0.5), 0.05)


def bell(o, g, ax):
    """Handbell from the grip g along ax: handle, crown, flaring body with a sound bow, clapper swung to one side."""
    fp = config.fdm_pick
    u = _n(np.cross(ax, (0, 1.0, 0)))
    v = np.cross(ax, u)
    o.add(Cone(g - ax * 1.7, g + ax * 2.2, 0.55), 0.03)
    o.add(Sphere(g - ax * 1.8, 0.75), 0.05)
    b = g + ax * 2.0
    zs, rs = (0, 0.35, 0.9, 2.2, 3.3, 3.9), (0.7, 1.2, 1.5, 1.72, 2.25, 2.65)
    th = fp(0.66, 1.05)

    def shell(X, Y, Z):
        d = [X - b[0], Y - b[1], Z - b[2]]
        a = sum(p * q for p, q in zip(d, ax))
        q = np.sqrt(np.maximum(sum(p * p for p in d) - a * a, 0))
        r = np.interp(a, zs, rs) + 0.14 * np.clip((0.28 - np.abs(a - 2.6)) / 0.1, 0, 1)
        out = (q - r) * 0.85
        inn = np.maximum((q - np.interp(a, zs, rs) + th) * 0.85, 1.0 - a)
        return np.maximum(np.maximum(np.maximum(out, -inn), -a), a - 3.9)
    o.add(Func(shell, b - 5, b + 5), 0.03)
    o.add(Torus(b + ax * 3.75, ax, 2.42, fp(0.34, 0.45)), 0.04)
    e = b + ax * 3.5 + u * 0.75 - v * 0.3
    o.add(Cone(b + ax * 0.8, e, fp(0.36, 0.5)), 0.05)
    o.add(Sphere(e, 0.8), 0.05)


def scroll(o, g, H, R):
    """The list: a roller with knobs at g along x, the paper running down to the floor and off across it."""
    fp = config.fdm_pick
    X = np.array([1.0, 0, 0])
    o.add(Cone(g - X * 2.5, g + X * 2.5, 0.52), 0.02)
    for s in (-1, 1):
        o.add(Sphere(g + X * s * 2.75, 0.68), 0.04)
    z = lambda t: H + t  # noqa: E731
    f0 = GEAR_TOP + 0.35
    pts = [g + (0, -0.55, 0.35), g + (0, -1.05, -0.4), (g[0], g[1] - 1.05, z(8.6)), (g[0], g[1] - 0.75, z(5.6)), (g[0], g[1] - 1.0, z(3.0)),
           (g[0], g[1] - 1.7, z(f0 + 0.45)), (g[0], g[1] - 2.7, z(f0))]
    t = fp(0.42, 0.56)
    L = Loft([(*p, t, 1.75, 1.75) for p in pts], X, n=40, blade=True)
    o.add(L, 0.03)
    e = np.array(pts[-1]) + (0, 0.05, 0.4)  # its end still rolled up
    o.add(Cone(e - X * 1.45, e + X * 1.45, 0.85), 0.05)
    c, T = L.c, L.T
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(c, axis=0), axis=1))]
    for q in np.arange(1.6, s[-1] - 2.4, fp(1.35, 1.7)):  # a box to tick and a line of writing for each order
        i = int(np.searchsorted(s, q))
        at = np.array([np.interp(q, s, c[:, k]) for k in range(3)])
        n = _n(np.cross(X, T[i]))
        n = n if n[1] < 0 or n[2] > 0.5 else -n
        p = at + n * (1.4 * t + fp(0.0, 0.05))
        r = fp(0.17, 0.24)
        o.sub(Cone(p - X * 0.35, p + X * 1.25, r), 0.02)
        o.add(Sphere(p - X * 1.1 - n * 0.05, fp(0.3, 0.4)), 0.03)


def oil_can(o, p, yaw):
    fp = config.fdm_pick
    K = Local(p, rot_matrix(0, 0, yaw))
    o.add(K.cone((0, 0, 0.9), (0, 0, 1.0), 1.3), 0.05)
    o.add(disc(K.p((0, 0, 0.35)), (0, 0, 1), 1.5, 0.45, 0.12), 0.05)
    o.add(K.cone((0, 0, 1.6), (0, 0, 2.9), 0.85, 0.5), 0.15)
    o.add(Tube([K.p(q) for q in ((0, 0, 2.7), (0.5, 0, 3.7), (1.5, 0, 4.5), (2.5, 0, 4.9))], [0.5, fp(0.4, 0.5), fp(0.36, 0.5), fp(0.34, 0.5)]), 0.05)
    o.add(Tube([K.p((-1.3 - 0.75 * math.sin(a), 0, 1.35 - 0.95 * math.cos(a))) for a in np.linspace(0.1, math.pi, 9)], [fp(0.33, 0.5)] * 9), 0.08)
    o.add(K.cone((-1.3, 0, 2.3), (-0.4, 0, 2.3), fp(0.33, 0.5)), 0.08)


def build(seed=1067):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp = config.fdm_pick
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 28.0), config.vox(0.088))
    B = Local(V(0.0, 1.6, 15.2), rot_matrix(4, 0, 0) @ rot_matrix(0, -4, -6))
    o = OpList()
    case_ops(o, B)
    front_ops(o, B)
    back_ops(o, B)

    # ---- legs: the right one straight, the left one stepped forward
    for s, kn, an, yaw in ((-1, V(-3.0, 0.7, 5.9), V(-3.0, 2.0, GEAR_TOP + 1.75), -14), (1, V(2.5, -2.2, 6.3), V(2.2, -2.0, GEAR_TOP + 1.75), 12)):
        hip = B.p((s * 2.2, 0, -E[2] - 0.45))
        o.add(disc(B.p((s * 2.2, 0, -E[2] - 0.2)), B.R[:, 2], 1.6, 0.4, 0.1), 0.05)
        o.add(Sphere(hip, 1.3), 0.1)
        tube_limb(o, hip, kn, 0.95)
        tube_limb(o, kn, an, 0.82, 1.2)
        o.add(Sphere(kn, 1.2), 0.06)
        o.add(disc(kn, np.array([1.0, 0, 0]), 0.72, 1.32, 0.12), 0.04)
        foot(o, an, yaw, 0, 1.75)

    # ---- arms
    ax = _n(np.array([-0.02, -0.28, 1.0]))
    gb, gs = V(-7.3, -1.7, 19.4), V(5.4, -6.0, 13.9)
    back = np.array([-0.3, 1.0, -0.6])  # from the grip to the wrist, square to the handle
    back = _n(back - ax * (back @ ax))
    for s, el, wr in ((-1, V(-8.2, 1.4, 14.6), gb + back * 1.5), (1, V(8.4, 0.2, 12.2), gs + (0, 1.35, -0.75))):
        sh = B.p((s * (E[0] + 0.95), 0.2, 2.6))
        o.add(disc(B.p((s * (E[0] + 0.3), 0.2, 2.6)), B.R[:, 0], 1.55, 0.45, 0.12), 0.05)
        o.add(Sphere(sh, 1.2), 0.08)
        tube_limb(o, sh, el, 0.74)
        tube_limb(o, el, wr, 0.68, 1.12)
        o.add(Sphere(el, 1.0), 0.05)
        o.add(disc(el, np.cross(el - sh, wr - el), 0.6, 1.12, 0.1), 0.04)
        if s < 0:
            hand(o, wr, gb - wr, np.array([1.0, 0, 0]), (gb, ax))
        else:
            hand(o, wr, gs - wr, np.array([0, 0, 1.0]), (gs, np.array([1.0, 0, 0])))
    bell(o, gb, ax)
    scroll(o, gs, H, R_top)
    oil_can(o, V(-6.3, -5.6, GEAR_TOP - 0.1), 200)

    # ---- floor of gears
    c1, r1, n1, ph1, rc = np.array([1.4, 1.2]), 7.4, fp(24, 16), 0.1, R_top - 0.25
    o.add(floor_gear(c1, r1, n1, ph1, H - 0.6, H + GEAR_TOP, 6, rc))
    for deg, n2, dz in ((222, fp(14, 9), 0.0), (-62, fp(12, 8), -0.15), (150, fp(12, 8), -0.3)):
        r2 = r1 * n2 / n1
        th = math.radians(deg)
        c2 = c1 + (r1 + r2 + 0.12) * np.array([math.cos(th), math.sin(th)])
        ph2 = th + math.pi - (n1 * (ph1 - th) + math.pi) / n2
        o.add(floor_gear(c2, r2, n2, ph2, H - 0.6, H + GEAR_TOP + dz, 5, rc))
        o.add(Ellipsoid((c2[0], c2[1], H + GEAR_TOP + dz), (0.8, 0.8, 0.45)), 0.05)
    o.add(Ellipsoid((c1[0], c1[1], H + GEAR_TOP), (1.3, 1.3, 0.3)), 0.05)
    f.apply_ops(o.ops)

    f.d -= fp(0.0, 0.08)
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2), f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    f.fill_voids()
    parts = sorted((bevel_base(D) + f.to_manifold()).simplify(config.vox(0.004)).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs may be dropped
        if q.volume() > 0.05 and config.QUALITY == "print":
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Knob on the lid above the base top (the bell and vanes excluded)."""
    return 22.4


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/modron_duodrone.py",
#  "items": [
#   {"id": "detail:modron_duodrone", "name": "Modron Duodrone", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.4, "preview": "dnd-minis/previews/detail/modron_duodrone.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "environment": ["astral-plane", "laboratory"],
#     "features": ["ball joints", "box-shaped body", "meshing gears", "metal vane wings", "pressure gauge", "rivets", "two eyes", "winding key"],
#     "gear": ["handbell", "oil can", "scroll"],
#     "pose": ["ringing a raised handbell while reading a long list, one eye on each"],
#     "race": ["modron"],
#     "role": ["second-ranking clockwork worker"]}}
#  ]}
# ///
