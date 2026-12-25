"""Yanari, Medium, 25 mm base: the house-rattlers of Japanese folklore (Toriyama Sekien), swarms of tiny oni that
cause the unexplained creaks, bangs and shaking of old houses at night by pounding and shaking the walls, posts and
floorboards. A corner of an old house, a post and two plastered walls on a raised veranda floor, is swarmed by a gang
of tiny oni: one hammering the post with a mallet, one banging a shutter, two hanging off the beam, one tugging at
the floorboards, one riding a rattling teakettle; a bowl rolls across the floor and a folding screen lies toppled.

Built directly as one signed-distance field in the 25 mm frame: a raised plank floor ending in a veranda edge beam on
short posts with a stepping stone in front, a corner post with crossbeams, two low plaster wall panels with
half-timber framing and plaster cracks, a doorway with a half-open sliding door in the back wall and a window in the
side wall whose top-hung shutter is mid-bang; six oni of different sizes, each with a pot-belly, a striped
loincloth, short horns (one or two), a wild mane, a heavy brow, a flat nose, a fanged grin and upturned tusks;
streams of dust falling from the beams, a mallet, a teakettle with a jumping lid, a rolling rice bowl with spilled
grains and a toppled three-panel screen.

Base (flagstone): an old house corner.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, they face -Y, x > 0 is the left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Yanari", "diam": 25.0, "size": "M", "height": 13.0, "color": (150, 70, 60)}
TAGS = {"category": "monster", "race": "yanari", "creature_type": "fiend", "role": "house rattler swarm",
        "weapons": ["mallet"], "gear": ["teakettle", "rice bowl", "folding screen", "shutter", "sliding door"],
        "armor": "none",
        "features": ["swarm of tiny oni", "house corner", "horns", "tusks", "wild hair", "tiger-stripe loincloths",
                     "plaster cracks", "doorway", "window", "falling dust", "veranda step"],
        "pose": "swarming over a house corner, shaking it"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _imp(f, p, yaw, rf, rng, arms=((0.8, -0.2, 0.5), (-0.8, -0.2, 0.5)), feet=None, s=1.0, horns=2):
    """A small oni with its feet at p (or feet: two absolute foot points for dangling legs), facing yaw (deg).

    arms are hand offsets from the shoulders in local units (x right, -y forward, z up), scaled by s."""
    a = math.radians(yaw)
    rot = np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1.0]])
    L = lambda v: rot @ np.array(v, float) * s
    r = lambda x: max(x * s, rf(0.1))
    bc = p + L((0, 0, 1.6))
    f.add(Ellipsoid(bc, (0.78 * s, 0.68 * s, 0.85 * s), rot), k=0.2)  # pot-belly
    f.add(Ellipsoid(bc + L((0, 0.05, 0.55)), (0.72 * s, 0.55 * s, 0.4 * s), rot), k=0.2)  # hunched shoulders
    # tiger-skin loincloth: a thick wrap with a hanging front flap, striped (resin)
    f.add(Box(bc + L((0, 0, -0.55)), (0.84 * s, 0.74 * s, 0.24 * s), 0.18 * s, rot), k=0.05)
    f.add(Box(bc + L((0, -0.62, -0.95)), (0.42 * s, max(0.14 * s, rf(0.1)), 0.32 * s), 0.08, rot @ rot_matrix(-12, 0, 0)), k=0.04)
    f.add(Sphere(bc + L((0.55, -0.5, -0.45)), r(0.2)), k=0.04)  # knot
    if not config.FDM:
        for x in (-0.62, -0.3, 0.3, 0.62):
            f.sub(Box(bc + L((x, -0.76, -0.5)), (0.08, 0.12, 0.16 * s), 0.02, rot @ rot_matrix(0, 25, 0)), k=0.01)
    if feet is None:
        feet = [p + L((sx * 0.42, 0, 0.25)) for sx in (-1, 1)]
    for sx, ft in zip((-1, 1), feet):
        hip = bc + L((sx * 0.38, 0, -0.6))
        knee = (hip + ft) / 2 + L((sx * 0.15, -0.15, 0))
        f.add(Tube(spline([hip, knee, ft], 3), [r(0.34)] * 4 + [r(0.3)] * 3), k=0.1)  # bandy legs
        f.add(Ellipsoid(ft + L((0, -0.2, -0.12)), (r(0.32), max(0.45 * s, config.fdm_pick(0, 0.6)), max(r(0.24), config.fdm_pick(0, 0.55))), rot), k=config.fdm_pick(0.05, 0.15))
    hc = bc + L((0, -0.15, 1.2))
    f.add(Ellipsoid(hc, (0.8 * s, 0.7 * s, 0.66 * s), rot), k=0.15)  # broad head
    f.add(Ellipsoid(hc + L((0, -0.5, 0.25)), (0.62 * s, 0.22 * s, 0.16 * s), rot), k=0.08)  # heavy brow
    f.add(Sphere(hc + L((0, -0.7, -0.02)), r(0.17)), k=0.05)  # flat nose
    for sx in (-1, 1):
        f.add(Sphere(hc + L((sx * 0.3, -0.56, 0.1)), r(0.16)), k=0.02)  # bulging eyes under the brow
    f.sub(Ellipsoid(hc + L((0, -0.66, -0.3)), (0.46 * s, 0.22 * s, config.fdm_pick(max(0.11 * s, 0.1), 0.17)), rot), k=0.02)  # grin
    for sx in (-1, 1):
        f.add(Cone(hc + L((sx * 0.3, -0.56, -0.48)), hc + L((sx * 0.4, -0.7, -0.05)), r(0.17), rf(0.08)), k=0.02)  # upturned tusks
    # short horns: one central or two splayed, thick at the root
    roots = [((0, -0.25, 0.5), (0, -0.4, 1.15))] if horns == 1 else [((sx * 0.34, -0.25, 0.46), (sx * 0.62, -0.42, 0.95)) for sx in (-1, 1)]
    for a0, a1 in roots:
        f.add(Cone(hc + L(a0), hc + L(a1), max(0.46 * s, rf(0.1) + 0.12), rf(0.08)), k=0.05)
    # wild mane: tufts bristling round the back and top of the head
    f.add(Ellipsoid(hc + L((0, 0.22, 0.12)), (0.82 * s, 0.6 * s, 0.62 * s), rot), k=0.12)  # shaggy mass behind the head
    nt = config.fdm_pick(7, 4)
    for j in range(nt):
        th = math.radians(-120 + 240 * j / (nt - 1)) + rng.uniform(-0.1, 0.1)
        el = math.radians(rng.uniform(10, 50))
        d = np.array([math.sin(th) * math.cos(el), abs(math.cos(th)) * math.cos(el) * 0.8 + 0.35, math.sin(el)])
        d = d / np.linalg.norm(d)
        q0 = hc + L((0, 0.2, 0.1)) + L(d * 0.45)
        f.add(Cone(q0, q0 + L(d * config.fdm_pick(rng.uniform(0.75, 0.95), 0.5) + np.array([0, 0.15, 0.05])), max(0.42 * s, config.fdm_pick(0.42, 0.66)), config.fdm_pick(0.3, 0.55)), k=0.1)  # wild flame-like tufts
    hands = []
    for (dx, dy, dz) in arms:
        sx = 1 if dx > 0 else -1
        sh = bc + L((sx * 0.62, 0, 0.42))
        hd = sh + L((dx, dy, dz))
        f.add(Tube([sh, hd], [r(0.3), r(0.26)]), k=0.08)
        f.add(Sphere(hd, r(0.3)), k=0.05)
        hands.append(hd)
    return hc, hands


def _crack(f, rng, p0, u, v, n, length, w, box, nrm):
    """A branching plaster crack groove on a wall face: starts at p0, wanders along the face vectors u, v;
    stops where it would leave box (lo, hi) so it never runs into the floor, a post or an opening. Each crack
    is one tube (constant width, tapering only at its tip), so the groove has no scalloped lips."""
    lo, hi = np.asarray(box[0], float) + config.fdm_pick(0.0, 0.8), np.asarray(box[1], float) - config.fdm_pick(0.0, 0.8)
    inside = lambda q: bool(np.all(q >= lo) and np.all(q <= hi))
    pts = [np.asarray(p0, float)]
    d = np.array([rng.uniform(-0.6, 0.6), -1.0])
    d = d / np.linalg.norm(d)
    branch = None
    for i in range(n):
        ang = rng.uniform(-0.7, 0.7)
        c, s_ = math.cos(ang), math.sin(ang)
        dd = np.array([c * d[0] - s_ * d[1], s_ * d[0] + c * d[1]])
        q = pts[-1] + (u * dd[0] + v * dd[1]) * length / n
        if not inside(q):
            break
        pts.append(q)
        if i == n // 2:  # one branch
            b = pts[-1] + (u * (dd[0] + 0.8) + v * dd[1]) * length / n * 0.9
            if inside(b):
                branch = [pts[-1], b]
    off = np.asarray(nrm, float) * config.fdm_pick(0.0, 0.6)  # FDM: a wide, shallow V (tube centred off the face)
    if len(pts) > 1:
        f.sub(Tube([q + off for q in pts], [w] * (len(pts) - 1) + [w * 0.75]), k=0.01)
    if branch is not None:
        f.sub(Tube([q + off for q in branch], [w * 0.85, w * 0.7]), k=0.01)


def _dust(f, rf, top, drop, rng, u, n):
    """Dust sifting from a beam's underside: three thin strands fanning out along the beam (u) and drifting
    away from the wall below it (n) as they fall, each ending in a clump."""
    u, n = np.asarray(u, float), np.asarray(n, float)
    rr = config.fdm_pick(0.3, 0.45)
    f.add(Ellipsoid(top + np.array([0, 0, -0.05]), (0.55, 0.45, 0.25)), k=0.08)  # where it shakes loose
    for j, (fa, le) in enumerate(((0.0, 0.35), (-0.45, 0.3), (0.45, 0.25))):
        L = drop * (1.0, 0.72, 0.55)[j]
        off = u * fa + n * le
        pts = [top + off * t * t + u * rng.uniform(-0.05, 0.05) + np.array([0, 0, -L * t]) for t in np.linspace(0, 1, 4)]
        sp = spline(pts, 3)
        f.add(Tube(sp, [rr] * len(sp)), k=0.08)
        for t in ([0.55, 1.0] if j == 0 else [1.0]):  # clumps
            q = top + off * t * t + np.array([0, 0, -L * t])
            f.add(Sphere(q, rr + config.fdm_pick(0.08, 0.05) + 0.04 * rng.uniform()), k=0.08)


def build(seed=8989):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 13.0), config.vox(0.06))
    F = H + 1.8  # veranda floor top
    Rf = R_top - 0.45  # floor rim
    YF = -6.3  # front edge of the plank floor
    # ---- raised plank floor (inset from the base rim) with the boards running front to back
    f.add(Func(lambda X, Y, Z: np.maximum(np.maximum(np.sqrt(X ** 2 + Y ** 2) - (Rf - 0.05), -(Y - (YF + 0.3))),
                                          np.abs(Z - (H + F) / 2 + 0.3) - ((F - H) / 2 + 0.3)),
               (-R_top, YF, H - 0.7), (R_top, R_top, F + 0.1)), k=0.0)
    for x in np.arange(-10.5, 11, 1.75):
        f.sub(Box(np.array([x, 2.5, F]), (config.fdm_pick(0.08, 0.32), 9.0, 0.14), 0.02), k=0.01)
    for (x, y) in ((-6.2, 1.0), (-1.0, -2.5), (3.0, 7.5), (-7.8, -3.5), (7.5, -1.5)):  # staggered board butt joints
        f.sub(Box(np.array([x + 0.875, y, F]), (0.8, config.fdm_pick(0.06, 0.3), 0.12), 0.02), k=0.01)
    # rim sill round the curved edge, then the veranda edge beam on short posts across the front
    f.add(Func(lambda X, Y, Z: np.maximum(np.maximum(np.abs(np.sqrt(X ** 2 + Y ** 2) - (Rf - 0.4)) - 0.4, np.abs(Z - (F - 0.55)) - 0.6),
                                          -(Y - (YF + 0.4))),
               (-R_top, YF, F - 1.2), (R_top, R_top, F + 0.1)), k=0.05)
    xe = math.sqrt(Rf ** 2 - YF ** 2) - 0.3
    f.add(Box(np.array([0, YF + 0.05, F - 0.42]), (xe, 0.45, 0.42), 0.15), k=0.03)  # edge beam (engawa nosing)
    for x in np.linspace(-xe + 0.6, xe - 0.6, 5):
        f.add(Box(np.array([x, YF + 0.15, (H - 0.6 + F - 0.8) / 2]), (0.4, 0.4, (F - 0.8 - H + 0.6) / 2), 0.06), k=0.02)  # posts
    f.add(Box(np.array([0.5, YF - 1.35, H + 0.25]), (2.1, 0.95, 0.85), 0.35), k=0.05)  # stepping stone
    if not config.FDM:
        f.sub(Box(np.array([-0.6, YF - 1.35, H + 1.15]), (0.06, 1.2, 0.2), 0.02, rot_matrix(0, 0, 18)), k=0.01)
    # ---- corner post, crossbeams and two low plaster walls (corner at the back left, +x +y)
    cp = np.array([5.0, 5.0])
    WT = F + 8.5  # wall top
    BZ = WT + 0.5  # beam centre
    xw0, yw0 = -8.0, -5.2  # free ends of the back and side walls
    f.add(Box(np.array([cp[0], cp[1], (F - 0.4 + BZ + 0.55) / 2]), (0.72, 0.72, (BZ + 0.95 - F) / 2), 0.08), k=0.03)
    f.add(Box(np.array([(xw0 + cp[0]) / 2 - 0.2, cp[1], BZ]), ((cp[0] - xw0) / 2 + 0.6, 0.6, 0.55), 0.05), k=0.03)  # beam along X
    f.add(Box(np.array([cp[0], (yw0 + cp[1]) / 2 - 0.2, BZ]), (0.6, (cp[1] - yw0) / 2 + 0.6, 0.55), 0.05), k=0.03)  # beam along Y
    wy, wx = cp[1] + 0.3, cp[0] + 0.3  # wall planes
    f.add(Box(np.array([(xw0 + cp[0]) / 2, wy, (F - 0.4 + WT) / 2]), ((cp[0] - xw0) / 2, 0.42, (WT - F + 0.4) / 2), 0.05), k=0.03)  # back wall
    f.add(Box(np.array([wx, (yw0 + cp[1]) / 2, (F - 0.4 + WT) / 2]), (0.42, (cp[1] - yw0) / 2, (WT - F + 0.4) / 2), 0.05), k=0.03)  # side wall
    # openings: a doorway in the back wall, a window in the side wall
    dx0, dx1, dz1 = -7.0, -4.0, F + 6.4
    f.sub(Box(np.array([(dx0 + dx1) / 2, wy, (F + 0.2 + dz1) / 2]), ((dx1 - dx0) / 2, 1.3, (dz1 - F - 0.2) / 2), 0.02), k=0.02)
    f.add(Box(np.array([(dx0 + dx1) / 2, wy, F + 0.1]), ((dx1 - dx0) / 2 + 0.1, 0.6, 0.27), 0.05), k=0.02)  # threshold sill
    wy0, wy1, wz0, wz1 = -3.6, -0.6, F + 3.6, F + 6.6
    f.sub(Box(np.array([wx, (wy0 + wy1) / 2, (wz0 + wz1) / 2]), (1.3, (wy1 - wy0) / 2, (wz1 - wz0) / 2), 0.02), k=0.02)
    # plaster cracks (inside and outside faces, staggered so they never meet through the wall)
    cw = config.fdm_pick(0.13, 1.0)
    zb = (F + 0.4, WT - 0.25)
    bx = lambda x0, x1, z0=zb[0], z1=zb[1]: ((x0, -99, z0), (x1, 99, z1))
    by = lambda y0, y1, z0=zb[0], z1=zb[1]: ((-99, y0, z0), (99, y1, z1))
    for (x, z) in ((-1.5, WT - 0.4), (3.0, F + 5.0), (-2.6, F + 2.8)):
        _crack(f, rng, (x, wy - 0.42, z), np.array([1.0, 0, 0]), np.array([0, 0, 1.0]), 5, 3.5, cw, bx(-3.2, 4.1), (0, -1, 0))
    for (y, z) in ((2.6, WT - 0.3), (0.9, F + 3.0)):
        _crack(f, rng, (wx - 0.42, y, z), np.array([0, 1.0, 0]), np.array([0, 0, 1.0]), 5, 3.2, cw, by(0.0, 4.1), (-1, 0, 0))
    for (x, z) in ((-2.5, WT - 0.5), (0.5, F + 4.0), (3.8, WT - 0.4)):
        _crack(f, rng, (x, wy + 0.42, z), np.array([1.0, 0, 0]), np.array([0, 0, 1.0]), 5, 3.8, cw, bx(-3.2, 4.1), (0, 1, 0))
    for (y, z, b) in ((-2.0, WT - 0.3, by(-4.5, 4.1, F + 7.2)), (1.5, F + 4.5, by(0.0, 4.1)), (-3.0, F + 2.6, by(-4.5, 4.1, zb[0], F + 3.0))):
        _crack(f, rng, (wx + 0.42, y, z), np.array([0, 1.0, 0]), np.array([0, 0, 1.0]), 5, 3.4, cw, b, (1, 0, 0))
    for (x, y, z) in ((-0.5, wy + 0.42, F + 1.5), (wx + 0.42, 3.2, F + 6.5)):  # plaster fallen away
        back = abs(y - (wy + 0.42)) < 1e-6
        for (du, dz, a_, b_) in ((0.0, 0.0, 0.7, 0.45), (0.55, -0.35, 0.45, 0.4), (-0.45, 0.3, 0.4, 0.3), (0.2, 0.45, 0.3, 0.25)):
            c = np.array([x + du, y, z + dz]) if back else np.array([x, y + du, z + dz])
            f.sub(Ellipsoid(c, (a_, 0.18, b_) if back else (0.18, a_, b_)), k=0.05)  # ragged patch
    # half-timber framing on both faces: studs, a mid rail, end posts and opening frames
    for side in (-1, 1):
        oy, ox = wy + side * 0.4, wx + side * 0.4
        for x in (-1.0, 2.2):
            f.add(Box(np.array([x, oy, (F - 0.3 + WT) / 2]), (0.33, 0.12, (WT - F + 0.3) / 2), 0.05), k=0.02)
        f.add(Box(np.array([(-3.95 + cp[0]) / 2, oy, F + 4.2]), ((cp[0] + 3.95) / 2, 0.12, 0.28), 0.05), k=0.02)
        f.add(Box(np.array([ox, 2.0, (F - 0.3 + WT) / 2]), (0.12, 0.33, (WT - F + 0.3) / 2), 0.05), k=0.02)
        f.add(Box(np.array([ox, 2.0 + (cp[1] - 2.0) / 2, F + 4.2]), (0.12, (cp[1] - 2.0) / 2, 0.28), 0.05), k=0.02)
        f.add(Box(np.array([ox, (yw0 + wy0 - 0.25) / 2, F + 4.2]), (0.12, (wy0 - 0.25 - yw0) / 2, 0.28), 0.05), k=0.02)
    # door jambs and lintel, window frame: through the full wall thickness, standing proud of both faces
    for x in (dx0 - 0.3, dx1 + 0.3):
        f.add(Box(np.array([x, wy, (F - 0.3 + WT) / 2]), (0.3, 0.55, (WT - F + 0.3) / 2), 0.05), k=0.02)
    f.add(Box(np.array([(dx0 + dx1) / 2, wy, dz1 + 0.3]), ((dx1 - dx0) / 2 + 0.6, 0.55, 0.3), 0.05), k=0.02)
    f.add(Box(np.array([wx, (wy0 + wy1) / 2, wz0 - 0.25]), (0.55, (wy1 - wy0) / 2 + 0.5, 0.25), 0.05), k=0.02)
    f.add(Box(np.array([wx, (wy0 + wy1) / 2, wz1 + 0.25]), (0.55, (wy1 - wy0) / 2 + 0.5, 0.25), 0.05), k=0.02)
    for y in (wy0 - 0.25, wy1 + 0.25):
        f.add(Box(np.array([wx, y, (wz0 + wz1) / 2]), (0.55, 0.25, (wz1 - wz0) / 2 + 0.5), 0.05), k=0.02)
    f.add(Box(np.array([xw0, wy, (F - 0.4 + BZ + 0.55) / 2]), (0.55, 0.55, (BZ + 0.95 - F) / 2), 0.06), k=0.03)  # end posts
    f.add(Box(np.array([wx, yw0, (F - 0.4 + BZ + 0.55) / 2]), (0.55, 0.55, (BZ + 0.95 - F) / 2), 0.06), k=0.03)
    # half-open sliding door inside the doorway (lattice of grooves), standing on the floor against the wall
    sd = np.array([dx0 + 2.6, wy - 0.8, (F - 0.3 + dz1 - 0.2) / 2])
    f.add(Box(sd, (1.55, 0.38, (dz1 + 0.1 - F) / 2), 0.05), k=0.02)
    if not config.FDM:
        for z in np.linspace(F + 1.2, dz1 - 1.2, 4):
            f.sub(Box(sd + np.array([0, -0.4, z - sd[2]]), (1.3, 0.08, 0.07), 0.02), k=0.01)
        for x in (-0.65, 0.0, 0.65):
            f.sub(Box(sd + np.array([x, -0.4, 0]), (0.07, 0.08, (dz1 - 0.2 - F) / 2 - 0.4), 0.02), k=0.01)
    # top-hung shutter swung inward mid-bang, with bang marks: burst cracks and dust puffing from the sill
    ang = 32.0
    ca, sa = math.cos(math.radians(ang)), math.sin(math.radians(ang))
    hinge = np.array([wx - 0.55, (wy0 + wy1) / 2, wz1 + 0.1])
    dr = np.array([-sa, 0, -ca])
    Rs = rot_matrix(0, ang, 0)
    sc = hinge + dr * 1.65
    f.add(Box(sc, (config.fdm_pick(0.33, 0.38), 1.6, 1.65), 0.06, Rs), k=0.03)
    for t in (-1.0, 0.0, 1.0):  # battens on its inner face
        f.add(Box(sc + dr * t + np.array([-ca, 0, sa]) * 0.35, (0.18, 1.5, 0.22), 0.04, Rs), k=0.01)
    f.add(Cone(hinge + np.array([0, -1.3, 0]), hinge + np.array([0, 1.3, 0]), 0.3), k=0.03)  # hinge rail
    for a_ in ((-100, -70, -40) if not config.FDM else ()):  # burst cracks radiating from under the frame corner it slams on
        q0 = np.array([wx - 0.42, wy0 + 0.3, wz0 - 0.6])
        q1 = q0 + np.array([0, math.cos(math.radians(a_)) * 1.1, math.sin(math.radians(a_)) * 1.1])
        f.sub(Tube([q0, q1], [cw, cw * 0.7]), k=0.01)
    for (dy, dz) in ((-0.4, 0.0), (0.6, 0.2), (1.6, 0.0)):
        f.add(Sphere(np.array([wx - 0.7, wy0 + dy, wz0 - 0.1 + dz]), config.fdm_pick(0.4, 0.5)), k=0.15)  # dust puffs
    # ---- the yanari swarm
    post_face = np.array([cp[0] - 0.72, cp[1] - 0.72])
    hp_ = np.array([2.1, 2.0, F])
    yaw_h = math.degrees(math.atan2(post_face[0] - hp_[0], -(post_face[1] - hp_[1])))
    _, hs = _imp(f, hp_, yaw_h, rf, rng, arms=((0.05, -0.8, 1.15), (-0.05, -0.8, 1.15)), s=1.35, horns=1)  # hammering the post
    mh = (hs[0] + hs[1]) / 2
    strike = np.array([cp[0] - 0.95, cp[1] - 0.95, F + 5.6])
    u = _n(np.array([strike[0] - mh[0], strike[1] - mh[1], 0]))
    mc = strike - u * 0.85
    for a_ in ((0, 90, 180, 270) if not config.FDM else ()):  # splinter cracks round the dent, behind the mallet head
        v = np.cross(u, [0, 0, 1.0]) * math.cos(math.radians(a_)) + np.array([0, 0, math.sin(math.radians(a_))])
        f.sub(Tube([strike + u * 0.25 + v * 0.75, strike + u * 0.25 + v * 1.5], [cw, cw * 0.6]), k=0.01)
    f.add(Tube([mh - (mc - mh) * 0.15, mc], [config.fdm_pick(0.3, 0.4)] * 2), k=0.03)  # mallet handle, raised mid-swing
    f.add(Cone(mc - u * 0.8, mc + u * 0.75, 0.7), k=0.03)  # mallet head striking the post
    f.add(Torus(mc + u * 0.55, u, 0.62, rf(0.12)), k=0.02)  # iron band
    _imp(f, np.array([2.4, -2.1, F]), 90, rf, rng, arms=((0.35, -0.95, 1.5), (-0.35, -0.95, 1.5)), s=1.05, horns=2)  # banging the shutter
    _imp(f, np.array([-3.2, -2.6, F]), -15, rf, rng, arms=((0.45, -0.75, -1.0), (-0.45, -0.75, -1.0)), s=0.9, horns=1)  # floorboard tugger
    f.add(Box(np.array([-2.95, -4.1, F + 0.35]), (0.85, 1.3, 0.25), 0.05, rot_matrix(22, 0, -15)), k=0.02)  # prised-up board
    for (x, s, h, kick) in ((-1.3, 1.1, 2, 0.5), (-5.4, 0.9, 1, -0.6)):  # two hanging off the beam by their arms
        bar = np.array([x, cp[1] - 0.6, BZ - 0.3])
        bc = bar + np.array([0, -0.75, -2.55 * s])
        p = bc - np.array([0, 0, 1.6 * s])
        arms = [((bar + np.array([sx * 0.45 * s, 0.15, 0.1]) - (bc + np.array([sx * 0.62 * s, 0, 0.42 * s]))) / s) for sx in (1, -1)]
        feet = [p + np.array([-0.6 * s + kick * s, -0.7 * s, 0.1]), p + np.array([0.6 * s + kick * s, -0.25 * s, -0.4 * s])]  # clear of the wall and door behind
        _imp(f, p, 0, rf, rng, arms=arms, feet=feet, s=s, horns=h)
    # one riding a rattling teakettle, its lid jumping
    tk = np.array([-6.4, -2.4, F + 0.95])
    f.add(Ellipsoid(tk, (1.35, 1.35, 1.05)), k=0.05)  # kettle
    f.add(Torus(tk + np.array([0, 0, -0.1]), (0, 0, 1.0), 1.33, rf(0.14)), k=0.05)  # flange
    f.add(Cone(tk + np.array([1.0, -0.5, 0.15]), tk + np.array([1.95, -0.95, 0.85]), 0.38, rf(0.25)), k=0.03)  # spout
    f.add(Torus(tk + np.array([0, 0, 1.0]), (0, 1, 0), 0.95, rf(0.18)), k=0.02)  # bail handle
    f.add(Ellipsoid(tk + np.array([-0.55, -0.55, 1.05]), (0.6, 0.6, 0.18), rot_matrix(25, -20, 0)), k=0.04)  # lid jumping, tipped
    f.add(Sphere(tk + np.array([-0.7, -0.72, 1.3]), rf(0.2)), k=0.03)  # lid knob
    _imp(f, tk + np.array([0.15, 0.3, 0.85]), 20, rf, rng, arms=((0.75, -0.1, 0.7), (-0.6, -0.4, 1.1)), s=0.82, horns=2)
    # a rice bowl rolling on its side, spilling grains behind it
    bwc = np.array([1.2, -4.6, F + 1.0])
    ax = _n(np.array([0.8, 0.45, 0.25]))
    wb = config.fdm_pick(0.36, 0.5)
    f.add(Func(lambda X, Y, Z: np.maximum(np.abs(np.sqrt((X - bwc[0]) ** 2 + (Y - bwc[1]) ** 2 + (Z - bwc[2]) ** 2) - (1.05 - wb)) - wb,
                                          (X - bwc[0]) * ax[0] + (Y - bwc[1]) * ax[1] + (Z - bwc[2]) * ax[2]),
               bwc - 1.2, bwc + 1.2), k=0.03)
    f.add(Torus(bwc - ax * 0.95, ax, 0.42, rf(0.14)), k=0.04)  # foot ring
    for j, t in enumerate(np.linspace(0, 1, config.fdm_pick(7, 4))):
        q = np.array([bwc[0] - 1.4 - 2.6 * t, bwc[1] - 0.2 - 0.7 * math.sin(t * 3), F])
        f.add(Ellipsoid(q, (config.fdm_pick(0.32, 0.5), config.fdm_pick(0.3, 0.45), config.fdm_pick(0.22, 0.3)), rot_matrix(0, 0, 40 * j)), k=0.05)
    # a toppled three-panel folding screen, two leaves flat and the middle one tented
    pw, pl, pt = 1.3, 1.9, config.fdm_pick(0.42, 0.45)
    yc = 1.9
    tent = 35.0
    A = np.array([-10.0, yc, F + pt - 0.2])
    e1 = A + np.array([pw, 0, 0])
    dB = np.array([math.cos(math.radians(tent)), 0, math.sin(math.radians(tent))])
    e2 = e1 + dB * 2 * pw
    dC = np.array([math.cos(math.radians(tent)), 0, -math.sin(math.radians(tent))])
    leaves = ((A, np.eye(3)), (e1 + dB * pw + np.array([0, 0, pt * 0.2]), rot_matrix(0, -tent, 0)),
              (e2 + dC * pw + np.array([0, 0, pt * 0.2]), rot_matrix(0, tent, 0)))
    for (c, Rm) in leaves:
        f.add(Box(c, (pw, pl, pt), 0.06, Rm), k=0.03)
    for (c, Rm) in leaves:
        n_ = Rm @ np.array([0, 0, 1.0])
        f.sub(Box(c + n_ * (pt + 0.02), (pw - 0.35, pl - 0.35, 0.12), 0.03, Rm), k=0.01)  # sunk panel inside a raised frame
        if not config.FDM:
            f.add(Tube([c + Rm @ np.array([-0.6, -1.0, 0]) + n_ * (pt - 0.12), c + Rm @ np.array([0.1, 0.2, 0]) + n_ * (pt - 0.12),
                        c + Rm @ np.array([0.5, 1.1, 0]) + n_ * (pt - 0.12)], [0.12, 0.1, 0.08]), k=0.03)  # painted pine branch
    # ---- dust sifting down from the shaken beams, with heaps where it lands
    for top, u_, n_ in ((np.array([-3.4, cp[1] - 0.9, BZ - 0.45]), (1, 0, 0), (0, -1, 0)),
                        (np.array([1.4, cp[1] - 0.95, BZ - 0.45]), (1, 0, 0), (0, -1, 0)),
                        (np.array([cp[0] - 0.95, -4.1, BZ - 0.45]), (0, 1, 0), (-1, 0, 0)),
                        (np.array([cp[0] - 0.95, 1.2, BZ - 0.45]), (0, 1, 0), (-1, 0, 0))):
        _dust(f, rf, top, 3.2 + rng.uniform(-0.3, 0.4), rng, u_, n_)
        f.add(Ellipsoid(top * np.array([1, 1, 0]) + np.array(n_) * 0.5 + np.array([0, 0, F]), (0.8, 0.65, 0.3)), k=0.1)  # heap below
    HEAD_TOP = float(BZ + 0.55 - H)
    # ---- clip to the base
    if config.FDM:
        f.d = (f.d - 0.2).astype(np.float32)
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
    """Top of the beams above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yanari.py",
#  "items": [
#   {"id": "detail:yanari", "name": "Yanari", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/yanari.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["urban"],
#     "features": ["doorway", "falling dust", "horns", "house corner", "plaster cracks", "swarm of tiny oni", "tiger-stripe loincloths", "tusks", "veranda step", "wild hair", "window"],
#     "gear": ["folding screen", "rice bowl", "shutter", "sliding door", "teakettle"],
#     "origin": ["japanese"],
#     "pose": ["swarming over a house corner, shaking it"],
#     "race": ["yanari"],
#     "role": ["house rattler swarm"],
#     "weapons": ["mallet"]}}
#  ]}
# ///
