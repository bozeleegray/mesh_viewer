"""Nurikabe, Large, 50 mm base: the wall yokai of Japanese folklore (Kyushu), an invisible wall that rises
across a road at night so that a traveller can go neither forward nor round it; tapping the foot of it
with a stick makes it vanish. Shown here made visible: a length of old plastered earthen wall with a tiled
coping has come alive across a country road. Two heavy-lidded eyes and a wide, flat mouth have opened in
its plaster, its belly bulges, and two stubby arms reach out from its ends to plant their hands on the
road and bar the way; stubby toes show under its stone footing. A traveller's paper lantern and walking
stick lie dropped in the road before it.

Built directly as one signed-distance field in the 50 mm frame: the plastered body (rounded box with a
plaster noise, a bulging belly, hairline cracks and two chipped patches that show the stones and lath
inside), a footing of fieldstones, a gabled coping of round tile rows with a ridge and end tiles, the
face, arms with flat hands and fingers, toes, and the props.

Base (earth): a country road.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Nurikabe", "diam": 50.0, "size": "L", "height": 24.0, "color": (206, 196, 176)}
TAGS = {"category": "monster", "race": "nurikabe", "creature_type": "construct", "role": "blocker",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["living wall", "tiled coping", "heavy-lidded eyes", "stubby arms", "cracked plaster"],
        "pose": "standing across the road, hands planted to bar the way"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=8113):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 27.0), config.vox(0.11))
    nz = Noise3(1.2, seed)
    fine = Noise3(0.35, seed + 1)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    W, T = 13.5, 2.9  # half width, half thickness of the wall body
    yc = 2.0  # wall centre line, set back so the arms reach forward
    ZB, ZT = G + 2.6, G + 19.0  # plaster bottom (on the footing) and top (under the coping)
    plaster = lambda X, Y, Z: 0.16 * nz(X, Y, Z) + 0.05 * fine(X, Y, Z)
    # ---- fieldstone footing: two staggered courses of flat-faced, roughly squared stones, the mortar
    # core set back between them so the joints read
    for course, (zc_, hh) in enumerate(((G + 0.68, 0.62), (G + 1.95, 0.58))):
        x = -W - 0.6 + (0.0 if course == 0 else 0.9)
        while x < W + 0.6:
            w = rng.uniform(0.95, 1.7)
            if x + 2 * w > W + 0.6:  # the last stone of the course stops at the wall end
                w = (W + 0.6 - x) / 2
                if w < 0.45:
                    break
            for sy in (-1, 1):
                c = np.array([x + w, yc + sy * (T - 0.35), zc_ + rng.uniform(-0.08, 0.08)])
                f.add(Displace(Box(c, np.array([w - 0.12, 0.75, hh - 0.08]), 0.32, rot_matrix(rng.uniform(-4, 4), rng.uniform(-4, 4), rng.uniform(-5, 5))),
                               lambda X, Y, Z: 0.06 * fine(X, Y, Z), 0.08), k=0.08)
            x += 2 * w
    f.add(Box(np.array([0, yc, G + 1.45]), np.array([W + 0.3, T - 0.45, 1.45]), 0.3), k=0.2)  # mortar core, set back, up into the plaster
    # ---- plastered body with a bulging belly
    zm = (ZB + ZT) / 2
    lean = math.radians(2.5)  # the wall leans forward over the road
    ly = lambda z: -(z - zm) * math.tan(lean)  # noqa: E731  forward shift of the wall at height z
    f.add(Displace(Box(np.array([0, yc, zm]), np.array([W, T, (ZT - ZB) / 2]), 1.3, rot_matrix(2.5, 0, 0)), plaster, 0.22), k=0.6)
    f.add(Displace(Ellipsoid(np.array([0, yc - T + 0.4, G + 8.8]), (8.5, 1.6, 5.2)), plaster, 0.22), k=1.5)  # belly
    # ---- gabled tile coping
    zr = ZT + 0.2
    yt = yc + ly(ZT)
    tile_rng = np.random.default_rng(seed + 9)
    for sy in (-1, 1):
        sc = np.array([0, yt + sy * 2.3, zr + 1.05])
        Rs = rot_matrix(sy * -24, 0, 0)
        f.add(Box(sc, np.array([W + 1.4, 2.9, 0.4]), 0.2, Rs), k=0.3)  # roof board
        up = Rs @ np.array([0, 0, 1.0])
        dn = Rs @ np.array([0, sy * 1.0, 0])  # down the slope
        for k_, xi in enumerate(np.arange(-W - 0.9, W + 1.0, 0.95)):  # hongawara: flat pan tiles under round cover tiles
            if k_ % 2 == 0:  # pan tile: a shallow flat channel
                f.add(Box(sc + np.array([xi, 0, 0]) + up * 0.42 + dn * 0.1, np.array([0.55, 2.75, config.fdm_pick(0.3, 0.5)]), 0.12, Rs), k=0.05)
                continue
            if (sy, k_) in ((-1, 9), (1, 21)):  # a missing cover tile: the joint shows
                continue
            slip = 0.9 if (sy, k_) in ((-1, 23), (1, 7)) else 0.0  # two slipped tiles
            yaw = np.array([0.25 * slip * tile_rng.uniform(-1, 1), 0, 0])
            a = sc + np.array([xi, 0, 0]) + up * 0.55 - dn * (2.6 - slip) + yaw
            b = sc + np.array([xi, 0, 0]) + up * 0.55 + dn * (2.8 + slip) - yaw
            f.add(Cone(a, b, 0.42, 0.45), k=0.08)
            f.add(Sphere(b, 0.5), k=0.06)  # tile end
    ridge = zr + 2.3
    f.add(Box(np.array([0, yt, (ZT + ridge) / 2 - 0.2]), np.array([W + 0.6, T - 0.4, (ridge - ZT) / 2]), 0.6), k=0.5)  # rounded plaster cap under the coping
    f.add(Cone(np.array([-W - 1.2, yt, ridge]), np.array([W + 1.2, yt, ridge]), 0.85, 0.85), k=0.3)  # ridge
    for sx in (-1, 1):  # end ridge tiles
        f.add(_FlatEllipse(np.array([sx * (W + 1.6), yt, ridge + 0.4]), np.array([0, 1.0, 0]), np.array([0, 0, 1.0]),
                           np.array([1.0, 0, 0]), 1.2, 1.3, 0.35), k=0.15)
    HEAD_TOP = float(ridge + 1.7 - H)
    # ---- the face: two large, sleepy, heavy-lidded eyes with a crease above each lid, and a deep mouth
    # with a tongue and a crumbling inner edge
    fy = yc - T  # front face (at mid-height; ly() adds the lean)
    for sx in (-1, 1):
        ez = G + 14.2
        ec = np.array([sx * 4.7, fy + ly(ez), ez])
        f.sub(Ellipsoid(ec, (2.75, 1.4, 1.8)), k=0.3)  # socket
        f.add(Sphere(ec + np.array([0, 1.2, -0.2]), 1.72), k=0.1)  # eyeball
        f.add(Sphere(ec + np.array([-sx * 0.3, -0.35, -0.7]), 0.72), k=0.05)  # iris, looking down at the road
        f.sub(Sphere(ec + np.array([-sx * 0.35, -0.88, -0.8]), 0.34), k=0.04)  # pupil
        f.add(Displace(Ellipsoid(ec + np.array([0, 0.05, 0.6]), (2.85, 1.15, 1.0), rot_matrix(-14, 0, -sx * 6)), plaster, 0.2), k=0.2)  # heavy lid, half closed
        cr = [ec + np.array([sx * x, -0.15 - 0.1 * (1 - abs(x) / 2.4), 1.55 - 0.22 * (x / 2.4) ** 2]) for x in np.linspace(-2.3, 2.3, 7)]
        if not config.FDM:  # FDM: no crease, it left a sliver between the lid and the brow
            f.sub(Tube(cr, [0.3] * 7), k=0.08)  # crease above the lid
        f.add(Ellipsoid(ec + np.array([sx * 0.2, -0.2, 2.5]), (2.2, 0.6, 0.48), rot_matrix(0, 0, sx * 10)), k=0.4)  # brow ridge
    mz = G + 8.2
    mc = np.array([0.0, fy + ly(mz) - 0.9, mz])
    f.sub(Ellipsoid(mc + np.array([0, 0.5, 0.1]), (5.0, 2.6, 1.15)), k=0.3)  # deep mouth
    f.add(Displace(Ellipsoid(mc + np.array([0.6, 1.3, -0.65]), (2.8, 1.5, 0.55)), plaster, 0.1), k=0.3)  # tongue
    f.add(Displace(Ellipsoid(mc + np.array([0, -0.15, -1.25]), (4.6, 0.85, 0.6)), plaster, 0.2), k=0.35)  # lower lip
    for j, x in enumerate(np.linspace(-3.8, 3.8, 9)):  # crumbled upper edge, with crumbs on the lip
        f.sub(Sphere(mc + np.array([x + 0.2 * math.sin(j * 2.1), -0.5, 1.05 + 0.12 * math.cos(j * 1.7)]), 0.42 + 0.1 * (j % 3)), k=0.08)
        if j % 3 == 1:
            f.add(Sphere(mc + np.array([x, -0.65, -0.72]), rf(0.32)), k=0.05)
    # ---- plaster surface: trowel scallops, straw streaks and a rain-splashed lower band
    for sy in (-1, 1):
        for _ in range(34):
            x, z = rng.uniform(-W + 1.0, W - 1.0), rng.uniform(ZB + 2.6, ZT - 0.8)
            if sy < 0 and abs(x) < 8.2 and z > G + 6.0:
                continue  # keep the face clear
            c = np.array([x, yc + sy * T + ly(z), z])
            f.sub(Ellipsoid(c + np.array([0, sy * 1.05, 0]), (1.7, 1.25, 0.95), rot_matrix(0, rng.uniform(-30, 30), 0)), k=0.35)  # trowel scallop
        for _ in range(10):
            x, z = rng.uniform(-W + 1.0, W - 1.5), rng.uniform(ZB + 2.4, ZT - 1.0)
            if sy < 0 and abs(x) < 8.2 and z > G + 6.0:
                continue
            c = np.array([x, yc + sy * (T - 0.12) + ly(z), z])
            f.add(Cone(c, c + np.array([rng.uniform(0.9, 1.6), 0, rng.uniform(-0.12, 0.12)]), rf(0.17), rf(0.15)), k=0.05)  # straw streak
    # ---- hairline cracks and chipped plaster patches
    for j in range(7):
        p = np.array([rng.uniform(-W + 1.5, W - 1.5), fy - 0.05, rng.uniform(ZB + 1.5, ZT - 1.0)])
        if abs(p[0]) < 7.5 and p[2] > G + 6.5:  # keep clear of the face
            p[0] = math.copysign(rng.uniform(8.5, W - 1.5), p[0])
        pts = [p]
        for _ in range(4):
            pts.append(pts[-1] + np.array([rng.uniform(-1.2, 1.2), 0, -rng.uniform(0.6, 1.4)]))
        f.sub(Tube(pts, [0.22, 0.2, 0.18, 0.18, 0.17]), k=0.06)
    for (px, pz, sy) in ((-10.0, G + 5.2, -1), (9.6, G + 16.6, -1), (-6.0, G + 13.0, 1)):
        c = np.array([px, yc + sy * T, pz])
        f.sub(Ellipsoid(c, (1.9, 0.9, 1.4)), k=0.2)  # chipped patch
        for i in range(4):  # stones and lath showing through
            f.add(Sphere(c + np.array([rng.uniform(-1.1, 1.1), -sy * 0.55, rng.uniform(-0.8, 0.8)]), rng.uniform(0.35, 0.55)), k=0.08)
        f.add(Cone(c + np.array([-1.5, -sy * 0.6, -0.2]), c + np.array([1.5, -sy * 0.6, 0.3]), 0.22), k=0.05)  # lath
    # ---- stubby arms from the ends of the wall, hands planted on the road
    for sx in (-1, 1):
        sh = np.array([sx * (W - 0.6), yc - 0.6, G + 11.5])
        el = np.array([sx * (W + 4.0), yc - 2.6, G + 8.5])
        wr = np.array([sx * (W + 5.0), yc - 7.0, G + 1.8])
        f.add(Displace(Tube(spline([sh, el, wr], 4), [2.3, 2.1, 1.9, 1.75, 1.6, 1.5, 1.45, 1.4, 1.35]), plaster, 0.22), k=1.0)
        f.add(Displace(Ellipsoid(sh + np.array([sx * 0.6, -0.4, -0.2]), (2.4, 2.6, 3.2)), plaster, 0.2), k=1.2)  # mass where the arm leaves the wall
        arm = spline([sh, el, wr], 4)
        for t in (0.25, 0.42, 0.62, 0.8):  # fieldstones showing through the plaster
            q = arm[int(t * (len(arm) - 1))]
            d = _n(np.array([sx * 0.4, -1.0, 0.5 * math.sin(t * 9)]))
            f.add(Displace(Box(q + d * config.fdm_pick(1.35, 1.15), np.array([0.6, 0.45, 0.5]), 0.25, rot_matrix(t * 60, t * 40, 0)), lambda X, Y, Z: 0.05 * fine(X, Y, Z), 0.06), k=0.2)
        for j in range(3 if not config.FDM else 1):  # cracks across the elbow (one on FDM: three left slivers between them)
            a0 = el + np.array([0, -0.9 - 0.3 * j, 0.9 - 0.9 * j])
            pts = [a0 + np.array([sx * (-1.4 + 0.7 * i), -0.25 * math.sin(i + j), 0.25 * math.cos(i * 1.7 + j)]) for i in range(5)]
            f.sub(Tube(pts, [config.fdm_pick(0.28, 0.5)] * 5), k=0.05)
        hd = wr + np.array([0, -1.2, -0.75])
        f.add(Displace(Ellipsoid(hd, (1.9, 1.7, 0.85)), plaster, 0.2), k=0.6)  # flat palm
        for j, a in enumerate((-50, -22, 4, 30)):  # stubby fingers splayed on the road
            r = math.radians(a)
            d = np.array([math.sin(r) * sx, -math.cos(r), 0])
            f.add(Cone(hd + d * 1.0 + np.array([0, 0, -0.2]), hd + d * 2.4 + np.array([0, 0, -0.45]), 0.55, 0.48), k=0.25)
        d = np.array([-sx * 0.95, -0.3, 0])
        f.add(Cone(hd + d * 1.2, hd + d * 2.2 + np.array([0, 0, -0.3]), 0.55, 0.48), k=0.25)  # thumb
    # ---- stubby toes poking out under the footing
    for sx in (-1, 1):
        for j in range(3):
            c = np.array([sx * (4.0 + 1.25 * j), yc - T - 1.3, G + 0.55])
            f.add(Ellipsoid(c, (0.62, 0.9, 0.55)), k=0.25)
            f.add(Ellipsoid(c + np.array([0, -0.62, 0.15]), (0.42, 0.25, 0.3)), k=0.05)  # nail
    # ---- the traveller's dropped lantern and walking stick
    LS = 1.3  # lantern scale
    lc = np.array([-6.0, -14.5, G + 1.3 * LS - 0.35])  # resting on the road, sunk a little
    la = _n(np.array([1.0, 0.35, 0.12]))
    f.add(Ellipsoid(lc, (1.6 * LS, 1.3 * LS, 1.3 * LS), np.column_stack([la, _n(np.cross([0, 0, 1.0], la)), _n(np.cross(la, np.cross([0, 0, 1.0], la)))])), k=0.1)
    for s in (-1.25, -0.6, 0.0, 0.6, 1.25):
        rr = 1.3 * LS * math.sqrt(max(1 - (s / 1.6) ** 2, 0.05))
        f.add(Torus(lc + la * s * LS, la, rr, config.fdm_pick(0.16, 0.3)), k=0.04)  # ribs
    for s in (-1, 1):
        f.add(Cone(lc + la * s * 1.45 * LS, lc + la * s * 1.75 * LS, 0.8 * LS, 0.8 * LS), k=0.05)  # rims
    hb = lc - la * 1.75 * LS  # carrying rod from the top rim, with its hook
    hr = config.fdm_pick(0.32, 0.5)
    he = hb - la * 3.2 + np.array([0, 0, -0.9])
    he[2] = H + hr * 0.4
    f.add(Cone(hb, he, hr, hr), k=0.08)
    f.add(Cone(he, he + np.array([0.2, -0.5, 0.5]), hr, hr * 0.9), k=0.06)
    f.add(Cone(np.array([4.0, -18.5, G + 0.45]), np.array([11.5, -12.5, G + 0.45]), 0.45, 0.42), k=0.1)  # stick
    f.add(Sphere(np.array([4.0, -18.5, G + 0.5]), 0.55), k=0.1)  # knob
    # ---- rain splash: the lower band of the plaster pitted and roughened, fading upward
    X, Y, Zs = (np.broadcast_to(g, f.d.shape) for g in f.grid())
    band = (np.abs(f.d) < 0.8) & (Zs > ZB - 0.2) & (Zs < ZB + 2.6) & (np.abs(X) < W - 0.2) & (np.abs(np.abs(Y - yc) - T) < 1.6)
    pit = Noise3(0.32, seed + 21)
    wgt = np.clip((ZB + 2.6 - Zs[band]) / 2.2, 0.0, 1.0)
    f.d[band] = (f.d[band] + config.fdm_pick(0.16, 0.2) * wgt * np.abs(pit(X[band], Y[band], Zs[band]))).astype(np.float32)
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
    # a scorch where the lantern's candle fell out, and the candle stub itself
    open_end = lc + la * 1.9 * LS
    sc_ = np.array([open_end[0] + 2.2, open_end[1] + 0.6, H + 0.25])
    sops = [("add", Displace(Ellipsoid(sc_, (2.4, 1.7, 0.42), rot_matrix(0, 0, 20)), lambda X, Y, Z: 0.35 * nz(X * 2, Y * 2, Z), 0.4), 0.3)]
    scorch = field_from_ops(sops, config.vox(0.08), pad=0.6).to_manifold()
    base = base - scorch
    cd = _n(np.array([0.9, -0.4, 0]))
    cst = sc_ + np.array([-0.4, 0.2, -0.05])
    cops = [("add", Cone(cst, cst + cd * 1.6, rf(0.48), rf(0.48)), 0.05), ("add", Cone(cst + cd * 1.6, cst + cd * 2.1, rf(0.15), rf(0.12)), 0.03),
            ("add", Ellipsoid(cst + np.array([0, 0, -0.3]), (0.9, 0.7, 0.3)), 0.2)]  # candle, wick, wax dribble
    cf = field_from_ops(cops, config.vox(0.07), pad=0.4)
    cf.d = np.maximum(cf.d, (H - 0.6) - np.broadcast_to(cf.grid()[2], cf.d.shape)).astype(np.float32)
    return base + m + cf.to_manifold()


def measure_height(m):
    """Top of the coping ridge above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nurikabe.py",
#  "items": [
#   {"id": "detail:nurikabe", "name": "Nurikabe", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/nurikabe.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["grassland"],
#     "features": ["cracked plaster", "heavy-lidded eyes", "living wall", "stubby arms", "tiled coping"],
#     "origin": ["japanese"],
#     "pose": ["standing across the road, hands planted to bar the way"],
#     "race": ["nurikabe"],
#     "role": ["blocker"]}}
#  ]}
# ///
