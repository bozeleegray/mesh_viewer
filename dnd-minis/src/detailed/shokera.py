"""Shokera, Medium, 25 mm base: the skylight peeper of Japanese folklore, a lanky, clawed creature that
creeps over the roofs of houses at night during Koshin-machi, the vigil kept against the three worms that
report a person's sins to heaven, and peers down through the skylight at anyone who has fallen asleep. A
fragment of a house roof stands on the base: a tiled slope rising to a ridge, with a latticed skylight
(tenmado) set into it. Shokera crouches on the ridge, gripping the skylight frame with long claws, its
grinning, wide-eyed face hanging down over the opening to peer inside.

Built directly as one signed-distance field in the 25 mm frame: a plaster wall block with a timber sill
carrying a sloping roof (a board under rows of round tiles), a ridge with a ridge cap and end tiles, a
skylight frame with a lattice let into the slope; a gaunt crouching creature (spine ridge, long arms with
three long claws, bony legs with clawed toes) and a big head (domed skull with a tuft, bulging eyes, a wide
grin with jagged teeth, a lolling tongue, pointed ears).

Base (cobblestone): a street below the eaves.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Shokera", "diam": 25.0, "size": "M", "height": 19.0, "color": (120, 120, 130)}
TAGS = {"category": "monster", "race": "shokera", "creature_type": "fey", "role": "peeper",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["peers through skylights", "long claws", "wide grin", "rooftop"],
        "pose": "crouched on a roof ridge, peering down through a skylight"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=6060):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 21.0), config.vox(0.08))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    W = 8.5  # half width of the roof fragment
    # ---- wall block under the roof, timber sill
    f.add(Displace(Box(np.array([0, 4.6, G + 3.5]), np.array([W - 0.6, 3.8, 3.6]), 0.3), lambda X, Y, Z: 0.03 * nz(X, Y, Z), 0.04), k=0.2)  # smooth plaster
    for px in (-W + config.fdm_pick(0.75, 1.15), -2.3, W - config.fdm_pick(0.75, 1.15)):  # timber posts framing the front wall
        f.add(Displace(Box(np.array([px, 0.75, G + 3.6]), np.array([0.5, config.fdm_pick(0.3, 0.45), 3.6]), 0.08), lambda X, Y, Z: 0.04 * nz(X * 3, Y * 3, Z * 0.4), 0.05), k=0.05)
    f.add(Box(np.array([0, 0.75, G + 2.15]), np.array([W - 0.6, 0.28, 0.3]), 0.06), k=0.05)  # rail over the skirt
    for row in range(3):  # tiled skirt along the foot of the wall: three overlapping courses
        z = G + 0.45 + row * 0.6
        for tx in np.arange(-W + 1.4, W - 1.0, 1.25):
            if abs(tx + 2.3) < 0.75:
                continue
            f.add(Box(np.array([tx + 0.3 * (row % 2), 0.78 - 0.06 * row, z]), np.array([0.58, 0.32, 0.34]), 0.08, rot_matrix(-12, 0, 0)), k=0.06)
    wc = np.array([-5.3, 0.8, G + 4.6])  # a latticed window in the left bay
    f.sub(Box(wc, np.array([1.5, 0.55, 1.15]), 0.05), k=0.04)
    f.add(Box(wc + np.array([0, 0.05, 0]), np.array([1.95, 0.3, 1.4]), 0.05) if False else Box(wc + np.array([0, -0.05, -1.3]), np.array([1.75, 0.35, config.fdm_pick(0.3, 0.45)]), 0.05), k=0.04)  # sill
    for bxw in np.linspace(-1.0, 1.0, 3):
        f.add(Box(wc + np.array([bxw, 0.15, 0]), np.array([config.fdm_pick(0.26, 0.45), config.fdm_pick(0.26, 0.45), 1.15]), 0.05), k=0.03)  # window bars
    f.add(Box(np.array([0, 4.6, G + 7.2]), np.array([W - 0.2, 4.1, config.fdm_pick(0.4, 0.55)]), 0.1), k=0.1)  # sill beam
    # ---- sloping roof rising toward the ridge at the back
    sl = math.radians(28)
    Rs = rot_matrix(28, 0, 0)  # +local y climbs toward the back
    rc = np.array([0, 2.6, G + 9.2])
    L = 7.8
    up = Rs @ np.array([0, 0, 1.0])
    dy = Rs @ np.array([0, 1.0, 0])
    f.add(Box(rc, np.array([W, L / 2, 0.45]), 0.12, Rs), k=0.15)  # roof board
    for ti, x in enumerate(np.arange(-W + 0.6, W - 0.4, 1.15)):  # round tile rows down the slope
        if ti == 11:
            continue  # a tile missing
        slip = 0.9 if ti == 2 else 0.0  # one slipped down the slope
        a = rc + np.array([x, 0, 0]) + up * 0.45 + dy * (L / 2 - 0.3 - slip)
        b = rc + np.array([x, 0, 0]) + up * 0.45 - dy * (L / 2 + 0.2 + slip)
        f.add(Cone(a, b, 0.42, 0.45), k=0.06)
        f.add(Sphere(b, 0.5), k=0.05)
    ridge = rc + dy * (L / 2) + up * 0.6
    f.add(Cone(ridge - np.array([W + 0.3, 0, 0]), ridge + np.array([W + 0.3, 0, 0]), 0.85, 0.85), k=0.2)  # ridge cap
    for sx in (-1, 1):  # onigawara: demon-face end tiles on the ridge, a boss and swept horns
        oc = ridge + np.array([sx * (W + 0.4), 0, 0.6])
        f.add(Box(oc, np.array([config.fdm_pick(0.4, 0.55), 1.15, 1.35]), 0.3), k=0.1)
        f.add(Sphere(oc + np.array([sx * 0.4, 0, 0.0]), 0.55), k=0.1)
        for sy in ((-1, 1) if not config.FDM else ()):
            f.add(Cone(oc + np.array([0, sy * 0.8, 1.0]), oc + np.array([sx * 0.2, sy * 1.3, 1.9]), config.fdm_pick(0.38, 0.55), rf(0.3)), k=0.08)
    # the far slope falling away behind the ridge, and the gable fill under both slopes
    Rb = rot_matrix(-28, 0, 0)
    upb, dyb = Rb @ np.array([0, 0, 1.0]), Rb @ np.array([0, 1.0, 0])
    Lb = 3.4
    rcb = ridge - up * 0.6 + dyb * (Lb / 2)
    f.add(Box(rcb, np.array([W, Lb / 2, 0.45]), 0.12, Rb), k=0.15)
    for x in np.arange(-W + 0.6, W - 0.4, 1.15):
        a = rcb + np.array([x, 0, 0]) + upb * 0.45 - dyb * (Lb / 2 - 0.3)
        b = rcb + np.array([x, 0, 0]) + upb * 0.45 + dyb * (Lb / 2 + 0.2)
        while math.hypot(b[0], b[1]) > R_top - 0.9:  # shorten the tiles at the corners to stay inside the rim
            b = b - dyb * 0.2
        f.add(Cone(a, b, 0.42, 0.45), k=0.06)
        f.add(Sphere(b, 0.5), k=0.05)
    rz, ry = ridge[2] - 0.9, ridge[1]
    tn = math.tan(sl)
    gable = Func(lambda X, Y, Z: np.maximum(np.maximum(np.maximum(np.abs(X) - (W - 0.4), np.maximum(1.0 - Y, Y - 8.4)), (G + 7.0) - Z), (Z - (rz - np.abs(Y - ry) * tn)) * 0.85),
                 np.array([-W, 0.5, G + 6.5]), np.array([W, 8.9, ridge[2] + 0.5]))
    f.add(gable, k=0.2)
    # ---- skylight let into the slope, with a lattice
    sc = rc + dy * 0.2 + up * 0.5
    f.sub(Box(sc + dy * config.fdm_pick(0, 0.25), np.array([3.2, config.fdm_pick(2.2, 1.95), 2.5]), 0.05, Rs), k=0.05)  # opening, widened, a shaft cut through into the room
    room = np.array([0.0, 3.7, G + 6.4])  # the dark room under it, a sleeper's futon and a paper lamp below
    f.sub(Box(room, np.array([3.0, 1.9, 2.2]), 0.15), k=0.1)
    fl = room[2] - 2.2
    f.add(Box(np.array([-0.5, 3.8, fl + 0.3]), np.array([2.0, 1.3, 0.3]), 0.25), k=0.05)  # futon
    f.add(Box(np.array([-0.3, 3.8, fl + 0.75]), np.array([1.8, 1.1, 0.3]), 0.25), k=0.1)  # its quilt, thrown back
    f.add(Ellipsoid(np.array([-2.1, 3.8, fl + 0.8]), (0.45, 0.8, 0.35)), k=0.1)  # pillow
    lp = np.array([2.2, 4.4, fl])
    f.add(Box(lp + np.array([0, 0, 0.85]), np.array([0.45, 0.45, 0.9]), 0.08), k=0.05)  # andon lamp, standing on the floor
    f.add(Box(lp + np.array([0, 0, 1.8]), np.array([0.55, 0.55, config.fdm_pick(0.15, 0.25)]), 0.04), k=0.04)
    for sx in (-1, 1):
        f.add(Box(sc + np.array([sx * 3.3, 0, 0]) + up * 0.25, np.array([0.34, 2.5, 0.55]), 0.08, Rs), k=0.05)  # frame sides
    for sy in (-1, 1):
        f.add(Box(sc + dy * sy * 2.35 + up * 0.25, np.array([3.6, 0.34, 0.55]), 0.08, Rs), k=0.05)  # frame ends
    for x in (-1.6, 1.6):
        f.add(Box(sc + np.array([x, 0, 0]) - up * 0.1, np.array([config.fdm_pick(0.3, 0.5), 2.2, config.fdm_pick(0.3, 0.5)]), 0.04, Rs), k=0.03)  # lattice bars, open between
    # ---- Shokera crouched on the ridge, peering down through the skylight
    CS = 1.3  # the creature larger and lankier: lengths scaled 1.3x about the ridge, limbs only 1.1x thicker
    Q_ = lambda v: ridge + CS * (np.asarray(v, float) - ridge)  # noqa: E731
    pel = Q_(ridge + np.array([0.6, 0.6, 1.6]))
    f.add(Ellipsoid(pel, (1.4, 1.2, 1.1)), k=0.4)  # haunches
    sp = spline([pel, pel + np.array([0, -1.6, 1.0]) * CS, pel + np.array([0, -3.2, 0.2]) * CS, pel + np.array([0, -4.1, -1.6]) * CS], 3)
    f.add(Tube(sp, [r * 1.1 for r in (1.2, 1.15, 1.1, 1.05, 1.0, 0.95, 0.92, 0.9, 0.9, 0.9)]), k=0.4)  # hunched gaunt back, bowed head-down
    for p in sp[1:-1:2]:
        f.add(Sphere(p + np.array([0, 0, 1.0]), 0.36), k=0.1)  # spine knobs
    for sx in (-1, 1):  # bony legs folded on the ridge, clawed toes over the tiles
        kn = pel + np.array([sx * 1.9, -1.2, 1.4]) * CS
        ft = ridge + np.array([sx * 2.4, -1.4, 0.8])
        f.add(Tube([pel + np.array([sx * 0.9, 0, 0]), kn, ft], [0.7, 0.52 + config.fdm_pick(0, 0.06), 0.46 + config.fdm_pick(0, 0.08)]), k=0.25)
        f.add(Sphere(kn, 0.5), k=0.1)
        for j in (-1, 0, 1):
            c0 = ft + np.array([j * 0.35, -0.3, 0])
            f.add(Tube(spline([c0, c0 + np.array([0, -0.7, -0.1]), c0 + np.array([0, -1.0, -0.6])], 2), [rf(0.24) if config.FDM else 0.24, rf(0.22) if config.FDM else 0.22, rf(0.2), rf(0.18), rf(0.17)]), k=0.05)
    sh = sp[-1]
    for sx in (-1, 1):  # long arms reaching down to grip the skylight frame
        so = sh + np.array([sx * 1.1, 0.3, 0.3])
        el = so + np.array([sx * 2.6, 0.2, 0.9])  # lanky arms, elbows cocked high
        hd = sc + np.array([sx * 3.3, 0.9, 0.95])
        f.add(Tube(spline([so, el, hd], 3), [r + config.fdm_pick(0, 0.14) for r in (0.55, 0.5, 0.45, 0.42, 0.4, 0.38, 0.36)]), k=0.25)
        f.add(Sphere(el, 0.45), k=0.1)
        f.add(Ellipsoid(hd, (0.5, 0.6, 0.35)), k=0.12)
        for j in (-1, 0, 1):
            c0 = hd + np.array([j * 0.3, -0.4, 0])
            f.add(Tube(spline([c0, c0 + np.array([0, -0.9, -0.2]), c0 + np.array([0, -1.3, -0.9])], 2), [config.fdm_pick(0.24, 0.5), config.fdm_pick(0.22, 0.5), rf(0.2), rf(0.18), rf(0.17)]), k=0.05)  # long claws
    # big head hanging down over the opening, face toward the viewer
    hc = sh + np.array([0, -1.2, -1.2])  # hung low over the skylight, peering down into the room
    f.add(Cone(sh, hc + np.array([0, 0.8, 0.4]), 0.6, 0.6), k=0.3)
    f.add(Ellipsoid(hc, (1.9, 1.7, 1.8), rot_matrix(-35, 0, 0)), k=0.3)
    HEAD_TOP = float(max(pel[2] + 1.5, hc[2] + 2.8) - H)
    f.add(Cone(hc + np.array([0, 0.6, 1.5]), hc + np.array([0.2, 1.2, 2.8]), 0.45, rf(0.3)), k=0.15)  # tuft
    fy = hc[1] - 1.55
    for sx in (-1, 1):
        e = np.array([hc[0] + sx * 0.72, fy + 0.25, hc[2] + 0.35])
        f.add(Sphere(e, 0.55), k=0.06)  # bulging eye
        f.add(Sphere(e + np.array([0, -0.38, -0.1]), 0.28), k=0.02)  # iris
        f.sub(Sphere(e + np.array([0, -0.6, -0.12]), 0.15 if rf(0.15) == 0.15 else 0.18), k=0.02)  # pupil
        f.add(Ellipsoid(e + np.array([0, 0.05, 0.5]), (0.6, 0.3, 0.22)), k=0.06)  # lid
        f.add(Cone(hc + np.array([sx * 1.5, 0.2, 0.4]), hc + np.array([sx * 2.8, 0.6, 1.2]), 0.45, rf(0.28)), k=0.15)  # pointed ear
    mc = np.array([hc[0], fy + 0.25, hc[2] - 0.65])
    grin = [mc + np.array([x, 0.08 * abs(x), 0.3 * (x / 1.2) ** 2]) for x in (-1.2, -0.6, 0.0, 0.6, 1.2)]
    f.sub(Tube(grin, [r + config.fdm_pick(0, 0.15) for r in (0.2, 0.32, 0.38, 0.32, 0.2)]), k=0.05)  # wide grin
    for row in ((1, -1) if not config.FDM else ()):
        for x in np.linspace(-0.9, 0.9, 6):
            z = 0.3 * (x / 1.2) ** 2 + row * 0.22
            f.add(Cone(mc + np.array([x, 0.12, z]), mc + np.array([x, 0.05, z - row * 0.3]), 0.17, rf(0.15)), k=0.02)  # jagged teeth
    f.add(Tube(spline([mc + np.array([0.2, 0.0, -0.2]), mc + np.array([0.3, -0.3, -0.9]), mc + np.array([0.25, -0.1, -1.5])], 3), [r + config.fdm_pick(0, 0.2) for r in (0.34, 0.33, 0.3, 0.28, 0.27, 0.27, 0.28)]), k=0.1)  # lolling tongue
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
    base, _ = textured_base(META["diam"], "cobblestone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the creature's head tuft or haunches above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shokera.py",
#  "items": [
#   {"id": "detail:shokera", "name": "Shokera", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/shokera.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["long claws", "peers through skylights", "rooftop", "wide grin"],
#     "origin": ["japanese"],
#     "pose": ["crouched on a roof ridge, peering down through a skylight"],
#     "race": ["shokera"],
#     "role": ["peeper"]}}
#  ]}
# ///
