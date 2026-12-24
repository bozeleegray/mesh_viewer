"""Taotie, Large, 50 mm base: the ancient creature of Chinese myth emblazoned on bronze ritual vessels as a
frontal, bilaterally symmetrical mask with a pair of raised eyes and no lower jaw. The Lüshi Chunqiu says the
taotie on the Zhou bronze ding has a head but no body: it devoured a man, but before it could swallow him
its own body was damaged. Later writers say it likes to eat and drink. Here the mask has come alive as a huge
bronze head with no body, resting on a temple floor with its jawless maw at the ground, gulping down the
spilled offerings of an overturned ding cauldron and a wine beaker.

Built directly as signed-distance fields in the 50 mm frame:
- Head: a broad crown, a raised brow band, heavy jowls that rest on the floor and a short snout, cast all
  over in square thunder-pattern spirals (`_leiwen`: square spirals in square panels, set out on whichever
  of the front, side or top planes the surface faces most). Over the pattern: a central flange running down
  the forehead and nose, two raised eyes with lids and round pupils, curled brows, scrolled nostrils, two
  great ox horns curving out and up with growth rings (resin), flat leaf ears, and the upper jaw alone, its
  lip arched over the open maw with two tusks to the floor and a row of teeth.
- Ground (flagstone): a ding (round bowl, three legs, two loop handles on the rim) tipped on its side toward
  the maw, bones and joints of meat spilled from it, and a trumpet-mouthed wine beaker (gu) lying on its side.

FDM: larger, shallower thunder-pattern panels; no horn rings; thicker walls on the ding and the beaker.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import FlatCone, _tip
from detailed.chuul import Cyl
from detailed.folk import Torus
from detailed.undead import Tube

META = {"name": "Taotie", "diam": 50.0, "size": "L", "height": 26.0, "color": (122, 132, 104)}
TAGS = {"category": "monster", "race": "taotie", "creature_type": "aberration", "role": "devourer",
        "weapons": ["bite", "tusks", "horns"], "gear": ["ding", "wine beaker"], "armor": "none",
        "features": ["bodiless head", "no lower jaw", "raised eyes", "ox horns", "thunder pattern", "bronze",
                     "central flange", "tusks"],
        "pose": "resting on the floor, maw open over spilled offerings"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _leiwen(f, center, cell, turns, amp, zmin):
    """Square thunder-pattern spirals cut into the surface band: square panels on the front (x, z), side
    (y, z) or top (x, y) plane, whichever the surface faces most (its normal taken from the head centre)."""
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.45
    P = np.stack([np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Z)], 1)
    nrm = P - np.asarray(center, float)
    nrm /= np.maximum(np.linalg.norm(nrm, axis=1, keepdims=True), 1e-9)
    k = np.argmax(np.abs(nrm) * np.array([1.0, 1.15, 0.9]), axis=1)  # 0 side, 1 front/back, 2 top
    a = np.where(k == 0, P[:, 1], P[:, 0])
    b = np.where(k == 2, P[:, 1], P[:, 2])
    a = np.where((k == 0) & (nrm[:, 0] < 0), -a, a)  # mirror the right side, so the pattern is symmetric
    a = np.where(k != 0, np.abs(a), a)  # and mirror the face about its centre line
    ia, ib = np.floor(a / cell), np.floor(b / cell)
    ua, ub = a / cell - ia - 0.5, b / cell - ib - 0.5
    flip = np.where((ia + ib) % 2 == 0, 1.0, -1.0)
    r = np.maximum(np.abs(ua), np.abs(ub))
    th = np.arctan2(ub, ua * flip) / (2 * math.pi)
    s = r * 2.0 * turns - th
    g = np.abs((s - np.floor(s)) - 0.5)
    groove = np.clip(1.0 - g / 0.2, 0, 1) * np.clip((0.46 - r) / 0.06, 0, 1) * np.clip((r - 0.05) / 0.05, 0, 1)
    edge = np.clip((r - 0.47) / 0.03, 0, 1)  # a fine cut line round each panel
    cut = np.maximum(groove, edge * 0.8) * np.clip((P[:, 2] - zmin) / 1.0, 0, 1)
    f.d[band] = (f.d[band] + amp * cut).astype(np.float32)


def build(seed=6161):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    rf, rh = config.r_feature, config.r_haft
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 28.0), config.vox(config.fdm_pick(0.108, 0.115)))
    # ---- head masses: crown, forehead, brow band, jowls resting on the floor, short snout
    mass = [("add", Ellipsoid((0, 2.5, H + 11.0), (9.0, 8.5, 8.0)), 0.0),  # crown
            ("add", Ellipsoid((0, 4.5, H + 4.4), (8.0, 6.0, 4.6)), 1.5),  # back of the head, on the floor
            ("add", Ellipsoid((0, -3.0, H + 12.8), (7.6, 4.2, 5.2)), 1.2),  # forehead
            ("add", Ellipsoid((0, -6.2, H + 15.0), (7.8, 1.8, 1.9)), 0.8),  # raised brow band
            ("add", Ellipsoid((0, -6.4, H + 7.6), (6.0, 4.0, 3.5)), 1.2),  # snout and upper jaw
            ("add", Ellipsoid((0, -9.4, H + 9.6), (3.0, 1.6, 2.1)), 0.8),  # nose
            ("add", Ellipsoid((0, -8.6, H + 5.4), (6.2, 2.2, 1.5)), 0.8)]  # upper lip, arched over the maw
    for sx in (-1, 1):
        mass.append(("add", Ellipsoid((sx * 6.9, -2.6, H + 5.0), (3.8, 4.5, 4.9)), 1.2))  # jowl, down to the floor
    mass.append(("sub", Ellipsoid((0, -7.4, H + 2.0), (5.1, 6.4, 3.3)), 0.8))  # the maw: no lower jaw, open to the floor
    f.apply_ops(mass)
    cell, turns, amp = config.fdm_pick((3.4, 1.5, 0.16), (4.4, 1.25, 0.15))
    _leiwen(f, (0, 0.5, H + 9.0), cell, turns, amp, H + 1.6)
    ops = []
    # ---- central flange down the forehead and nose
    ops.append(("add", Box((0, -7.55, H + 13.4), (0.55, 0.9, 4.2), 0.25, rot_matrix(-14, 0, 0)), 0.3))
    ops.append(("add", Box((0, -10.4, H + 9.8), (0.5, 0.7, 1.6), 0.25, rot_matrix(10, 0, 0)), 0.3))
    for sx in (-1, 1):
        # raised eyes: an almond eyeball with lids and a round raised pupil
        ec = np.array([sx * 3.9, -7.0, H + 11.9])
        ER = rot_matrix(0, 0, -sx * 14)
        ops.append(("add", Ellipsoid(ec, (2.1, 1.3, 1.4), ER), 0.4))
        ops.append(("add", Ellipsoid(ec + np.array([0, -0.3, 0.95]), (2.4, 1.1, 0.55), ER @ rot_matrix(-10, 0, 0)), 0.3))  # upper lid
        ops.append(("add", Ellipsoid(ec + np.array([0, -0.25, -0.95]), (2.1, 1.0, 0.45), ER), 0.3))  # lower lid
        ops.append(("add", Sphere(ec + np.array([sx * 0.15, -1.15, 0.0]), 0.75), 0.15))  # pupil
        # curled brow: out from the flange, ending in a scroll
        br = [np.array([sx * 1.1, -8.1, H + 15.4]), np.array([sx * 3.6, -7.9, H + 15.9]), np.array([sx * 6.2, -6.6, H + 15.6]),
              np.array([sx * 7.4, -5.2, H + 14.6]), np.array([sx * 7.0, -5.2, H + 13.5]), np.array([sx * 6.2, -5.9, H + 13.8])]
        ops.append(("add", Tube(br, [0.75, 0.8, 0.75, 0.65, 0.55, 0.5]), 0.3))
        # scrolled nostril
        nc = np.array([sx * 1.9, -10.3, H + 8.8])
        ops.append(("add", Torus(nc, (0, -1.0, 0.25), 0.9, 0.42), 0.2))
        ops.append(("sub", Sphere(nc + np.array([0, -0.4, 0]), 0.5), 0.15))
        # great ox horns, curving out and up, the tips turning in
        hp = [np.array([sx * 6.0, -0.6, H + 16.6]), np.array([sx * 10.0, -1.6, H + 18.2]), np.array([sx * 12.8, -2.6, H + 20.8]),
              np.array([sx * 13.2, -3.4, H + 23.6]), np.array([sx * 11.6, -3.8, H + 25.6]), np.array([sx * 9.6, -3.6, H + 26.2])]
        hr = [2.3, 1.9, 1.5, 1.1, 0.7, rf(0.32)]
        ops.append(("add", Tube(hp, hr), 0.6))
        if not config.FDM:
            for i in range(len(hp) - 2):
                for tt in (0.25, 0.6):
                    q = hp[i] + (hp[i + 1] - hp[i]) * tt
                    ops.append(("sub", Torus(q, hp[i + 1] - hp[i], hr[i] + (hr[i + 1] - hr[i]) * tt + 0.04, 0.12), 0.05))
        # flat leaf ears, out to the side
        b0, tip = np.array([sx * 8.8, 1.0, H + 11.8]), np.array([sx * 12.8, 2.2, H + 9.6])
        ops.append(("add", FlatCone(b0, tip, 1.7, 0.5, config.fdm_pick(1.0, 1.2), side=(0, 0, 1.0), rr=0.35), 0.5))
        # tusks from the corners of the lip down to the floor
        t0 = np.array([sx * 4.7, -8.9, H + 5.4])
        ops.append(("add", Tube([t0, t0 + np.array([sx * 0.3, -0.7, -2.6]), np.array([sx * 4.6, -10.4, H + 0.3])],
                                [1.0, 0.75, rf(0.35)]), 0.25))
    for k in range(6):  # teeth along the lip arch
        x = -3.2 + 1.28 * k
        q = np.array([x, -9.5 + 0.06 * x * x, H + 4.7])
        ops.append(("add", Cone(q, q + np.array([0, -0.1, -1.6]), rf(0.5), _tip(0.12)), 0.1))
    f.apply_ops(ops)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.4)).astype(np.float32)
    top = f.surface_point(np.array([0, 2.5, H + 12.0]), (0, 0, 1), t_max=10.0)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_head = f.to_manifold()
    # ---- the spilled offerings
    gops = []
    dc = np.array([-11.0, -13.4, H + 3.4])  # the ding, tipped on its side, its mouth toward the maw
    ax = _n((0.95, 0.12, -0.12))
    u, v, w = frame(ax)
    DR = np.stack([u, v, w], 1)
    gops.append(("add", Ellipsoid(dc, (3.5, 3.5, 3.2), DR), 0.0))  # round bowl
    gops.append(("sub", Box(dc + ax * 3.7, (4.5, 4.5, 2.2), 0.0, DR), 0.1))  # the mouth, cut flat
    gops.append(("sub", Ellipsoid(dc + ax * 0.5, config.fdm_pick((2.8, 2.8, 2.6), (2.3, 2.3, 2.1)), DR), 0.15))  # hollow
    gops.append(("add", Torus(dc + ax * 1.45, ax, 3.15, config.fdm_pick(0.38, 0.5)), 0.1))  # rolled rim
    for sgn in (-1, 1):  # loop handles standing up from the rim
        hc = dc + ax * 2.2 + u * sgn * 2.7
        gops.append(("add", Torus(hc, u, 0.9, config.fdm_pick(rh(0.34), 0.62)), 0.08))
    for j in range(3):  # three legs, out from the bowl's bottom
        a = 2 * math.pi * j / 3 + 0.4
        o = u * math.cos(a) + v * math.sin(a)
        p0 = dc - ax * 2.2 + o * 1.5
        gops.append(("add", Cyl(p0, p0 - ax * 1.9 + o * 0.15, 0.7, 0.62), 0.3))
    if not config.FDM:
        for j in range(16):  # a band of small spirals round the belly of the ding
            a = 2 * math.pi * j / 16
            o = u * math.cos(a) + v * math.sin(a)
            gops.append(("sub", Sphere(dc + o * 3.45 + ax * 0.3, 0.28), 0.06))
    # bones and joints of meat spilled toward the maw
    for (x, y, a, ln) in ((-5.4, -12.6, 30, 3.0), (-3.0, -13.8, -20, 2.4), (-7.0, -10.4, 75, 2.2), (2.4, -13.2, 10, 2.6)):
        c = np.array([x, y, H + 0.5])
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0.0])
        gops.append(("add", Cone(c - d * ln / 2, c + d * ln / 2, rh(0.42), rh(0.38)), 0.1))
        side = np.array([-d[1], d[0], 0.0])
        for e in (-1, 1):
            for o in (-1, 1):
                gops.append(("add", Sphere(c + d * e * ln / 2 + side * o * 0.32, rh(0.48)), 0.15))
    for (x, y) in ((-1.0, -11.6), (-4.4, -9.6)):  # joints of meat
        gops.append(("add", Ellipsoid((x, y, H + 0.8), (1.4, 1.0, 0.9), rot_matrix(0, 10, x * 20)), 0.2))
    # a wine beaker (gu) on its side: flared mouth, slim waist, footed base
    gc = np.array([10.8, -13.6, H])
    gd = _n((-0.94, -0.34, 0.0))
    mouth = gc + gd * 3.4 + np.array([0, 0, 1.75])
    waist = gc + np.array([0, 0, 0.75])
    foot = gc - gd * 2.6 + np.array([0, 0, 1.15])
    gops.append(("add", Cyl(waist, mouth, 0.7, 1.75), 0.3))
    gops.append(("add", Cyl(foot, waist, 1.15, 0.7), 0.3))
    gops.append(("sub", Cyl(waist + gd * 1.2 + np.array([0, 0, 0.4]), mouth + gd * 0.2, 0.2, config.fdm_pick(1.15, 0.7)), 0.1))  # the open mouth
    gops.append(("add", Sphere(waist, 0.95), 0.25))  # boss at the waist
    gf = field_from_ops(gops, config.vox(0.09), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    Xg, Yg, _ = gf.grid()
    gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    out = base + gf.to_manifold() + m_head
    parts = out.decompose()
    if len(parts) > 1:
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Top of the crown above the base top (the horns excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)
