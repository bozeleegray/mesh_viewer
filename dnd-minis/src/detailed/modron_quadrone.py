"""Modron Quadrone (#1067), Medium, 25 mm base: the archer and field officer of the clockwork servants of Mechanus, a cube
with a face on every side, four arms and four legs. It works two bows at once: one shoots level, the other in a high arc.

- Body: a cube in a riveted frame with chamfered posts and a sunk panel on every side. The rank plate has four strokes.
- Faces: an eye in a square riveted bezel over a grilled slot mouth. The right and left eyes sight along their own bow,
  the front one looks down, the back one is half closed.
- Lid: a toothed turret ring with a quiver of four arrows.
- Limbs: an arm and a leg at each corner, built like those of the Monodrone.
- Bows: recurved limbs with a cam wheel at each tip, drawn, each with an arrow on the string.
- Ground: four meshing gears, one under each foot, round a riveted hatch; a tadpole of chaos is wedged between the teeth
  of the front pair.

There is no SRD stat block. The sculpt is an original design: no published artwork or miniature was used as a
reference; the cube with four faces, arms and legs is the creature's general description.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, OpList, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.folk import Torus
from detailed.modron_monodrone import GEAR_TOP, bolts, disc, floor_gear, foot, hand, tube_limb
from detailed.undead import Tube

META = {"name": "Modron Quadrone", "diam": 25.0, "size": "M", "height": 17.0, "color": (168, 138, 88)}
TAGS = {"category": "monster", "race": "modron", "creature_type": "construct", "role": "clockwork archer and officer",
        "weapons": ["shortbow"], "gear": ["quiver turret", "arrows"], "armor": "plate",
        "features": ["cube body", "four faces", "four arms", "four legs", "two bows", "rivets", "ball joints",
                     "meshing gears", "tadpole"],
        "pose": "braced on four feet with two bows drawn at once, one aimed level and one high"}

HC = 4.2                       # half the edge of the cube
CORNERS = (45, 135, 225, 315)  # azimuth of the corners, degrees from -Y towards +X
UP = np.array([0, 0, 1.0])


def az(deg):
    t = math.radians(deg)
    return np.array([math.sin(t), -math.cos(t), 0.0])


def body_ops(o, B):
    fp = config.fdm_pick
    dep = fp(0.34, 0.3)

    def shell(X, Y, Z):
        d = (X - B.c[0], Y - B.c[1], Z - B.c[2])
        x, y, z = (np.abs(B.R[0, i] * d[0] + B.R[1, i] * d[1] + B.R[2, i] * d[2]) for i in range(3))
        w = HC - 0.95  # panels are sunk between the posts
        fx = x - HC + dep * np.clip(np.minimum(w - y, w - z) / 0.14, 0, 1)
        fy = y - HC + dep * np.clip(np.minimum(w - x, w - z) / 0.14, 0, 1)
        q = smax(smax(fx, fy, 0.2), z - HC, 0.25)
        return np.maximum(q, (x + y - 2 * HC + 0.7) * 0.7071) * 0.95

    e = HC * 1.75 + 0.3
    o.add(Func(shell, B.c - e, B.c + e), 0.0)
    rv, m = fp(0.31, 0.62), HC - 0.5
    for a in (0, 90, 180, 270):
        n, s = az(a), np.cross(UP, az(a))
        for t in np.linspace(-m + 0.5, m - 0.5, fp(7, 4)):
            for z in (-m, m):
                if not (a == 0 and z > 0 and abs(t) < 2.2):  # room for the rank plate
                    o.add(B.sphere(n * HC + s * t + UP * z, rv), 0.03)
        for z in np.linspace(-m + 1, m - 1, fp(5, 3)):
            for sg in (-1, 1):
                o.add(B.sphere(n * HC + s * sg * (m - 0.12) + UP * z, rv), 0.03)
    # rank plate with four strokes
    P, w = B.p((0, -HC - 0.12, m)), fp(1.75, 2.35)
    o.add(Box(P, (w, 0.42, 0.72), 0.1, B.R), 0.04)
    for x in np.linspace(-1, 1, 4) * fp(1.17, 1.65):
        o.sub(Box(P + B.R @ np.array([x, -0.45, 0]), (fp(0.17, 0.24), 0.26, 0.45), 0.02, B.R), 0.02)


def face_ops(o, B, a, lid_drop, look):
    """Eye, lid and mouth of the side at azimuth a. lid_drop: height of the lid's edge above the eye's middle."""
    fp = config.fdm_pick
    F = B.R @ rot_matrix(0, 0, a)  # x across, -y out, z up
    N, S, U = -F[:, 1], F[:, 0], F[:, 2]
    on = lambda x, z, y=0.0: B.c + N * (HC + y) + S * x + U * z  # noqa: E731
    E = on(0, 0.8)
    o.add(Box(E, (fp(2.4, 2.55), 0.62, 2.4), 0.25, F), 0.06)
    for x in (-1, 1):
        for z in (-1, 1):
            o.add(Sphere(E + (S * x + U * z) * fp(1.95, 2.05) + N * 0.6, fp(0.36, 0.55)), 0.03)
    o.sub(Sphere(E + N * 0.75, fp(1.78, 1.72)), 0.03)
    er, ec = 1.68, E - N * 0.05
    o.add(Sphere(ec, er), 0.0)
    G = _n(N + S * look[0] + U * look[1])  # line of sight
    if not config.FDM:
        o.sub(Torus(ec + G * math.sqrt(er * er - 1.05 ** 2), G, 1.05, 0.12), 0.03)
    o.sub(Cone(ec + G * (er + 0.3), ec + G * (er - 0.32), 0.58, 0.46), 0.05)
    o.add(Sphere(ec + G * (er - 0.38) - S * 0.2 + U * 0.24, fp(0.3, 0.42)), 0.05)
    ln = _n(0.42 * N - U)
    p0 = ec + N * 0.8 + U * fp(lid_drop, min(lid_drop, 0.7))

    def lid(X, Y, Z):
        q = np.sqrt((X - ec[0]) ** 2 + (Y - ec[1]) ** 2 + (Z - ec[2]) ** 2)
        s = (X - p0[0]) * ln[0] + (Y - p0[1]) * ln[1] + (Z - p0[2]) * ln[2]
        return np.maximum(q - er - fp(0.7, 1.12), s)

    o.add(Func(lid, ec - er - 1.2, ec + er + 1.2), 0.05)
    # square-cornered mouth with grille bars
    zc, w = -2.5, fp(1.8, 1.9)
    o.add(Box(on(0, zc, -0.2), (w, 0.55, 0.8), 0.2, F), 0.05)
    o.sub(Box(on(0, zc, fp(0.5, 0.72)), (w - fp(0.55, 0.8), 0.55, fp(0.34, 0.28)), 0.06, F), 0.02)
    for x in fp((-0.44, 0.44), (0.0,)):
        o.add(Box(on(x, zc, -0.05), (fp(0.27, 0.62), 0.3, 0.6), 0.04, F), 0.02)


def arrow(o, tail, d, L, fletch, head=True):
    """Arrow from its nock along d; fletch: distances of the vanes' ends from the nock."""
    fp = config.fdm_pick
    d = _n(d)
    o.add(Cone(tail, tail + d * L, fp(0.42, 0.55)), 0.03)
    R = np.stack([_n(np.cross(d, (1.0, 0.13, 0))), np.zeros(3), d], 1)
    R[:, 1] = np.cross(R[:, 2], R[:, 0])
    f0, f1 = fletch
    for i in (0, 1):  # two crossed vanes
        e = [0.0, 0.0, (f1 - f0) / 2]
        e[i], e[1 - i] = fp(0.92, 1.0), fp(0.32, 0.6)
        o.add(Box(tail + d * (f0 + f1) / 2, e, 0.06, R), 0.05)
    if head:
        T = tail + d * (L - 2.0)
        o.add(disc(T, d, fp(0.72, 0.85), fp(0.3, 0.5), 0.1), 0.04)

        def point(X, Y, Z):  # four-edged head
            q = (X - T[0], Y - T[1], Z - T[2])
            b, c, h = (q[0] * R[0, i] + q[1] * R[1, i] + q[2] * R[2, i] for i in range(3))
            w = np.interp(h, [0, 0.7, 2.6], [0.6, fp(1.25, 1.35), fp(0.45, 0.72)])
            return np.maximum(np.maximum((np.abs(b) + np.abs(c) - w) * 0.65, -h), h - 2.45)

        o.add(Func(point, T - 2.8, T + 2.8), 0.05)


def quiver(o, B):
    """Turret ring on the lid with a banded tube and four arrows, fletching up."""
    fp = config.fdm_pick
    n = B.R @ UP
    o.add(disc(B.p((0, 0, HC)), n, 3.35, 0.4, 0.12), 0.05)
    bolts(o, B.p((0, 0, HC + 0.4)), n, 2.95, fp(12, 7), fp(0.31, 0.56))
    o.add(disc(B.p((0, 0, HC + 0.8)), n, 2.05, 0.5, 0.08), 0.03)
    nt = fp(12, 8)
    for i in range(nt):
        t = i * 360 / nt
        o.add(B.box(az(t) * 2.15 + UP * (HC + 0.85), (fp(0.34, 0.55), 0.42, 0.45), 0.05, rot_matrix(0, 0, t)), 0.02)
    o.add(B.cone((0, 0, HC + 0.6), (0, 0, HC + 4.3), 1.45, 1.75), 0.1)
    for z, w in ((1.9, 0.3), (4.2, 0.42)):
        o.add(disc(B.p((0, 0, HC + z)), n, 1.72 + 0.06 * z, fp(w, 0.5), 0.1), 0.04)
    o.sub(disc(B.p((0, 0, HC + 6.65)), n, 3.0, 2.0, 0.05), 0.0)  # level rim
    o.sub(disc(B.p((0, 0, HC + 5.4)), n, fp(1.2, 1.05), 1.2, 0.05), 0.04)  # open mouth
    for i, t in enumerate((40, 130, 220, 310)):
        p = B.p(az(t) * 0.95 + UP * (HC + 3.6))
        d = B.R @ _n(az(t) * 0.26 + UP)
        L = (4.6, 5.3, 4.3, 5.0)[i]
        arrow(o, p + d * L, -d, L, (0.25, 2.5), head=False)


def bow(o, g, a, up, draw=7.2, span=6.1):
    """Drawn recurve bow with cam wheels, held at g, shooting along a. Returns the nocking point of the string."""
    fp = config.fdm_pick
    a = _n(a)
    up = _n(up - (up @ a) * a)
    s = np.cross(a, up)
    nock = g + up * 1.1 - a * draw
    u = np.linspace(-1, 1, 41)
    off = 0.35 * np.abs(u) - 3.1 * np.abs(u) ** 2.2 + 1.1 * np.clip((np.abs(u) - 0.72) / 0.28, 0, 1) ** 2
    P = [g + up * span * t + a * q for t, q in zip(u, off)]
    o.add(Tube(P, list(np.interp(np.abs(u), [0, 0.25, 0.4, 1], [0.6, 0.62, 0.72, fp(0.46, 0.58)]))), 0.05)
    for sg in (-1, 1):
        o.add(disc(g + up * sg * 1.75, up, 0.95, fp(0.3, 0.5), 0.1), 0.05)  # riser collars
        c = P[0] if sg < 0 else P[-1]
        o.add(disc(c, s, 0.98, fp(0.4, 0.58), 0.1), 0.04)
        o.add(disc(c, s, 0.45, 0.72, 0.1), 0.04)
        o.add(Cone(c - a * 0.6, nock, fp(0.32, 0.54)), 0.03)
    arrow(o, nock, a, draw + 3.1, (1.45, 3.3))
    return nock, up


def tadpole(o, p, yaw):
    """Fat-headed tadpole of chaos, tail thrashing, wedged between the gear teeth."""
    fp = config.fdm_pick
    T = Local(p, rot_matrix(0, 0, yaw))
    o.add(T.ell((0, 0, 0.75), (1.25, 1.45, 0.95)), 0.1)
    for s in (-1, 1):
        o.add(T.sphere((s * 0.72, -0.62, 1.5), fp(0.45, 0.58)), 0.1)
        o.add(T.cone((s * 1.0, 0.3, 0.6), (s * 1.75, -0.3, 0.35), fp(0.36, 0.55)), 0.12)
    o.sub(Tube([T.p((1.05 * math.sin(t), -1.42 * math.cos(t), 0.62)) for t in np.linspace(-0.9, 0.9, 9)], [fp(0.17, 0.22)] * 9), 0.04)
    q = [T.p((0.75 * math.sin(4.2 * t) * t, 1.0 + 3.1 * t, 0.7 + 1.1 * t ** 2)) for t in np.linspace(0, 1, 15)]
    o.add(Tube(q, list(np.linspace(0.75, fp(0.36, 0.55), 15))), 0.15)


def build(seed=1067):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp = config.fdm_pick
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    W = R_top + 0.7
    f = Field((-W, -W, H - 0.7), (W, W, H + 29.0), config.vox(0.102))
    o = OpList()
    B = Local(V(0, 0.9, 13.2), rot_matrix(5, 0, 0) @ rot_matrix(0, 0, 4))
    body_ops(o, B)
    for a, drop, look in ((0, 0.75, (0.05, -0.32)), (90, 0.55, (-0.3, 0.0)), (180, 0.05, (0.1, -0.1)), (270, 1.05, (0.25, 0.3))):
        face_ops(o, B, a, drop, look)
    quiver(o, B)

    # ---- legs, one on each gear
    rf = 8.0
    for a, kr, kz in ((45, 8.0, 8.3), (135, 7.9, 7.9), (225, 8.1, 8.3), (315, 7.9, 8.0)):
        c = az(a) * rf
        hip = B.p(az(a) * 4.5 - UP * (HC - 0.1))
        kn, an = az(a) * kr + V(0, 0.2, kz), V(c[0], c[1], GEAR_TOP + 1.75)
        o.add(Sphere(hip, 1.3), 0.12)
        o.add(disc(hip - B.R @ az(a) * 0.45, B.R @ az(a), 1.5, 0.3, 0.1), 0.05)
        tube_limb(o, hip, kn, 0.88)
        tube_limb(o, kn, an, 0.78, 1.2)
        o.add(Sphere(kn, 1.12), 0.06)
        o.add(disc(kn, np.cross(kn - hip, UP), 0.68, 1.25, 0.12), 0.04)
        foot(o, an, a, 0, 1.75)

    # ---- bows: level on the left, high on the right
    g1, a1 = V(8.8, -4.6, 15.6), _n(np.array([-0.12, -1.0, 0.05]))
    g2, a2 = V(-8.5, -3.8, 21.0), _n(np.array([0.08, -0.74, 0.68]))
    n1, u1 = bow(o, g1, a1, UP)
    n2, u2 = bow(o, g2, a2, UP)
    arms = ((45, V(6.9, -6.4, 11.9), g1 + (-1.25, 0.2, -0.5), g1, u1),
            (135, V(8.1, 7.9, 17.6), n1 - a1 * 1.35 + (-0.35, 0, 0.1), n1, u1),
            (315, V(-6.5, -6.0, 17.6), g2 + (1.25, 0.1, -0.5), g2, u2),
            (225, V(-8.1, 7.2, 12.2), n2 - a2 * 1.35 + (0.35, 0, 0), n2, u2))
    for a, el, wr, g, ax in arms:
        sh = B.p(az(a) * 6.0 + UP * 1.7)
        o.add(disc(B.p(az(a) * 5.3 + UP * 1.7), B.R @ az(a), 1.3, 0.5, 0.12), 0.06)
        o.add(Sphere(sh, 1.12), 0.08)
        tube_limb(o, sh, el, 0.72)
        tube_limb(o, el, wr, 0.66, 1.1)
        o.add(Sphere(el, 0.98), 0.05)
        o.add(disc(el, np.cross(el - sh, wr - el), 0.58, 1.1, 0.1), 0.04)
        hand(o, wr, g - wr, np.array([0, 0, 1.0]), (g, ax))

    # ---- ground: four gears in mesh (an even ring turns freely) round a hatch
    r1, nt, rc = rf * math.sqrt(0.5) - 0.06, fp(16, 12), R_top - 0.25
    for i, a in enumerate(CORNERS):
        c = az(a) * rf
        o.add(floor_gear(c[:2], r1, nt, (i % 2) * math.pi / nt, H - 0.6, H + GEAR_TOP, 4, rc))

    def land(X, Y, Z):  # no window of a gear leaves a sliver along the edge of the base
        q = np.hypot(X, Y)
        off = np.abs((np.arctan2(X, -Y) + math.pi) % (math.pi / 2) - math.pi / 4) * q
        return np.maximum(np.maximum(np.maximum(q - rc, rc - fp(1.1, 1.5) - q), off - 6.6), np.maximum(Z - H - GEAR_TOP, H - 0.6 - Z))

    o.add(Func(land, (-rc, -rc, H - 0.6), (rc, rc, H + GEAR_TOP)), 0.0)
    o.add(Box(V(0, 0, 0.35), (2.5, 2.5, 0.95), 0.12, rot_matrix(0, 0, 45)), 0.0)
    for a in CORNERS:
        o.add(Sphere(az(a + 45) * 2.6 + V(0, 0, 1.3), fp(0.36, 0.55)), 0.03)
    o.add(Torus(V(0, 0, 1.35), UP, 1.0, fp(0.32, 0.5)), 0.04)
    tadpole(o, V(0.1, -8.6, GEAR_TOP - 0.25), 12)
    f.apply_ops(o.ops)

    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    rq = np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2) - 0.8 * np.clip((Zg - H - 1.0) / 3.0, 0, 1)
    f.d = np.maximum(f.d, np.broadcast_to(rq, f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    print("voids filled", f.fill_voids())
    parts = sorted((bevel_base(D) + f.to_manifold()).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs may be dropped
        if q.volume() > 0.05:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/modron_quadrone.py",
#  "items": [
#   {"id": "detail:modron_quadrone", "name": "Modron Quadrone", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/modron_quadrone.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "environment": ["astral-plane", "laboratory"],
#     "features": ["ball joints", "cube body", "four arms", "four faces", "four legs", "meshing gears", "rivets", "tadpole", "two bows"],
#     "gear": ["arrows", "quiver turret"],
#     "pose": ["braced on four feet with two bows drawn at once, one aimed level and one high"],
#     "race": ["modron"],
#     "role": ["clockwork archer and officer"],
#     "weapons": ["shortbow"]}}
#  ]}
# ///
