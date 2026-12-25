"""Lemure (new monster), Medium, 25 mm base: the lowest of devils, a shapeless mass of molten flesh
dragging itself across the cinder rock of the Nine Hells, a vaguely human head sunk into its
shoulders and two long, boneless arms reaching forward.

Body: no legs; a sagging, melting mass that slumps from a hunched upper body into a wide pool of
flesh on the ground, hung with heavy folds and lobes that droop and pile on one another, with drops
hanging from the folds. Head: a bald, lumpy, half-melted human head pushed forward, the brow sagging
over sunken eyes, a drooping nose, a slack mouth hanging open, and one cheek slumping lower than
the other. Arms: too long and boneless, drooping in a curve
to clawed hands (`raised_claw_hand`), one dragging on the ground, the other reaching up; drips
hang from the elbows and chin.

Surface: a slow, lumpy flesh noise and a few blisters.

Base (rocky, the hells): cinder lumps, a broken chain with a shackle, a horn shard and a bone.

Realism pass (#654). Melting: the pool spreads flat and its edge rolls over into a standing meniscus
(a tube round the rim) instead of thinning to nothing, with a tongue of flesh running out under the
dragging hand; the round lobes are replaced by fat rolls of flesh that cling to the mass at their ends
and sag between them, overlapping with undercuts, and teardrop lobes that hang from their top end and
draw out downward. Head: the left eye has slid lower than the right, the brow skin sliding down over it
with a bag of skin beneath; the cheek has slid below the jaw line; the slack mouth shows a lower gum
ridge with ruined stumps of teeth and two teeth hanging from the upper gum. Arms: no longer the Gnoll's
muscled kit but one seamless tube each (`undead.Tube`) sagging through the elbow, with soft wrinkle
rolls on the inside of the elbow and a pouch of skin hanging under it; the dragging hand lies palm down,
half sunk in the pool. Things sinking into the flesh: a half-melted helmet tipped on its side (rim band,
comb, metal running off the rim), a femur and two ribs arching out of the back of the pool, the chain
running from its shackle on the rock into the pool, its last links sinking. Base: fire cracks cut into
the base manifold itself (not the ground field), five jagged radial fissures with side branches running
out from under the pool across the rock. The cut also opens the pool's edge where the flesh drains
into each crack, and clears the rock texture standing over the groove; both had left thin skins
bridging it. On the rock each crack runs between low crusted lips whose inner faces are blended back
from the cut, so no thin serrated walls are left. Brimstone crystal clusters and pits.

Engraved HP 13 (SRD 5.1 Lemure).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n
from detailed.gnoll import raised_claw_hand
from detailed.parts import bezier_tube_ops, bone_ops
from detailed.undead import Tube, spline

META = {"name": "Lemure", "diam": 25.0, "size": "M", "height": 18.0, "color": (150, 104, 96)}
TAGS = {"category": "monster", "race": "lemure", "creature_type": "fiend", "role": "horde",
        "weapons": ["claws"], "gear": ["chain", "bone", "helmet"], "armor": "none",
        "features": ["melting flesh", "folds", "drips", "claws", "devil"], "pose": "dragging forward"}
HEAD_TOP = None
CRACKS = []  # (angle, start radius, end radius) of the fire cracks actually cut, for checking


def _ring_ops(c, R, a, b, r, n=13):
    """Closed ring (a chain link or a shackle): an ellipse of semi-axes a, b in the local XY plane of R."""
    pts = [c + R @ np.array([a * math.cos(t), b * math.sin(t), 0.0]) for t in np.linspace(0, 2 * math.pi, n)]
    return [("add", Tube(pts, [r] * len(pts)), 0.0)]


def _crack_path(rng, a0, r0, r1, z, n=6, jitter=0.45):
    """Jagged radial crack from radius r0 to r1 at angle a0 (degrees), at height z."""
    a = math.radians(a0)
    out, side = np.array([math.cos(a), math.sin(a), 0.0]), np.array([-math.sin(a), math.cos(a), 0.0])
    pts = []
    for i in range(n):
        t = i / (n - 1)
        j = 0.0 if i == 0 else rng.uniform(-jitter, jitter)
        pts.append(out * (r0 + (r1 - r0) * t) + side * j + np.array([0, 0, z]))
    return pts


def _limp_arm(ops, J, radii):
    """Boneless arm: one seamless tube sagging through the control points J, three soft wrinkle rolls on
    the inside of the elbow (J[2]) and a pouch of skin hanging under it."""
    pts = spline(J, 5)
    t = np.linspace(0, 1, len(pts))
    rs = list(np.interp(t, np.linspace(0, 1, len(radii)), radii))
    ops.append(("add", Tube(pts, rs), 0.0))
    el = np.asarray(J[2], float)
    ax = _n(np.asarray(J[3], float) - np.asarray(J[1], float))
    u, v, w = frame(ax)
    Rr = np.stack([u, v, w], 1)
    re = float(np.interp(0.5, np.linspace(0, 1, len(radii)), radii))
    for o in (-0.55, 0.0, 0.55):
        ops.append(("add", Ellipsoid(el + ax * o - np.array([0, 0, 0.12]), (re + 0.09, re + 0.07, 0.26), Rr), 0.3))
    ops.append(("add", Ellipsoid(el + np.array([0, 0, -0.55]), (0.6, 0.55, 0.8)), 0.45))  # sagging pouch


def build(seed=13):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.09, 0.1))
    rh, rf = config.r_haft, config.r_feature
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    ops = []
    # ---- melting mass: a flat pool with a rolled meniscus edge, a slumping body, hunched shoulders
    ops += [("add", Ellipsoid((0.3, 1.2, Z(0.2)), (8.6, 8.2, 1.15)), 0.0),  # pool, spread flat
            ("add", Ellipsoid((-4.4, -5.0, Z(0.15)), (3.4, 2.0, 0.85), rot_matrix(0, 0, 52)), 0.8),  # tongue under the dragging hand
            ("add", Ellipsoid((0.0, 1.0, Z(4.4)), (5.6, 5.0, 4.0)), 2.2),  # slumped lower mass
            ("add", Ellipsoid((0.0, 0.0, Z(9.6)), (4.2, 3.6, 3.6), rot_matrix(18, 0, 0)), 1.8),  # body
            ("add", Ellipsoid((0.0, 0.6, Z(12.6)), (4.4, 3.0, 2.2), rot_matrix(25, 0, 0)), 1.4)]  # hunched shoulders
    rim = [np.array([0.3 + 8.0 * math.cos(t), 1.2 + 7.6 * math.sin(t), Z(0.3)]) for t in np.linspace(0, 2 * math.pi, 41)]
    ops.append(("add", Tube(rim, [0.62] * len(rim)), 0.55))  # meniscus: the pool edge rolls over and stands proud
    # ---- head: pushed forward, half sunk into the shoulders
    hc = np.array([0.4, -3.4, Z(14.6)])
    hR = rot_matrix(-12, 8, -8)
    ops.append(("add", Ellipsoid(hc, (2.1, 2.3, 2.3), hR), 0.9))
    ops.append(("add", Ellipsoid(hc + hR @ np.array([0, -1.2, -1.7]), (1.6, 1.4, 1.35), hR), 0.7))  # jowls
    ops.append(("add", Ellipsoid(hc + hR @ np.array([-1.35, -1.1, -2.3]), (0.95, 0.95, 1.3), hR), 0.5))  # cheek slid down below the jaw
    # ---- arms: long, soft and boneless, sagging between shoulder and hand
    arms = {-1: [(-3.6, 0.2, Z(12.2)), (-5.7, -1.4, Z(10.0)), (-6.6, -3.3, Z(7.2)), (-6.2, -5.0, Z(3.6)), (-5.5, -5.9, Z(1.0))],
            1: [(3.7, 0.1, Z(12.3)), (5.9, -0.8, Z(10.4)), (6.9, -2.3, Z(9.0)), (7.0, -3.9, Z(10.6)), (6.8, -5.2, Z(12.2))]}
    det = []
    for sx, J in arms.items():
        J = [np.array(j, float) for j in J]
        _limp_arm(ops, J, [1.35, 1.05, 0.92, 0.8, 0.7])
        arms[sx] = J
        fa = _n(J[4] - J[3])
        if sx == -1:  # dragging hand: palm down, fingers forward along the ground, half sunk in the pool
            fa = _n(np.array([0.15, -1.0, -0.25]))
            palm = (0.0, 0.1, -1.0)
        else:
            palm = (-0.2 * sx, -0.6, 0.4)
        hb, cl = raised_claw_hand(J[4] + fa * 0.7, fa, palm, s=config.fdm_pick(1.15, 1.35), spread=1.2)
        det += hb + cl
    f = field_from_ops(ops, h, pad=2.0)
    # ---- melting folds: overlapping rolls that sag between where they cling, and teardrop lobes
    def out_point(a, z):
        d = np.array([math.cos(a), math.sin(a), 0.0])
        return f.surface_point(np.array([0.0, 0.8, Z(z)]) - d * 0.0, d, t_max=9.0), d

    for tier, z in enumerate((2.8, 5.6)):
        a = rng.uniform(0, 2 * math.pi)
        for _ in range(2):
            span = rng.uniform(1.0, 2.1)
            pts = []
            for i in range(7):
                ai = a + span * i / 6
                sag = 0.75 * math.sin(math.pi * i / 6)  # sags under its weight between the ends
                p, d = out_point(ai, z + 0.4 - sag)
                if p is None:
                    break
                pts.append(p - d * 0.45)
            if len(pts) >= 4:
                rr = rng.uniform(1.3, 1.6)
                rs = [rr * (0.45 + 0.55 * math.sin(math.pi * i / (len(pts) - 1))) for i in range(len(pts))]
                f.add(Tube(pts, rs), k=0.55)
            a += span + rng.uniform(0.4, 0.9)
    for k in range(7):  # teardrop lobes hanging off the mass, drawn out downward, undercut at the bottom
        a = 2 * math.pi * k / 7 + rng.uniform(-0.25, 0.25)
        z = rng.uniform(3.2, 8.6)
        p, d = out_point(a, z)
        if p is None:
            continue
        L = rng.uniform(1.8, 2.8)
        c = p + d * 0.2 - np.array([0, 0, 0.85 * L])  # hangs from p: its top end tucks into the mass
        f.add(Ellipsoid(c, (1.25, 1.0, L), rot_matrix(0, 0, math.degrees(a))), k=0.45)
        f.add(Cone(c, c + d * 0.3 - np.array([0, 0, L + 0.6]), 0.9, rh(0.4)), k=0.3)
    # ---- flesh: slow lumpy noise and blisters
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 1.2
    n1, n2 = Noise3(2.2, seed), Noise3(0.8, seed + 1)
    f.d[band] = (f.d[band] + config.fdm_pick(0.24, 0.3) * np.broadcast_to(n1(X, Y, Zg), f.d.shape)[band]
                 + config.fdm_pick(0.08, 0.12) * np.broadcast_to(n2(X, Y, Zg), f.d.shape)[band]).astype(np.float32)
    for op, p, k in det:
        f.apply(p, op, k)
    # ---- face: the left eye slid low with the brow skin sliding over it, a drooping nose, slack mouth
    for sx in (-1, 1):
        low = sx == -1
        e = hc + hR @ np.array([sx * (0.95 if low else 0.8), -2.0, -0.45 if low else 0.35])
        f.sub(Sphere(e, 0.5), k=0.25)  # sunken eye
        f.add(Sphere(e + hR @ np.array([0, 0.25, -0.1]), config.fdm_pick(0.22, 0.32)), k=0.1)  # dull eye
        if low:  # brow skin slid down over the upper half of the eye, a bag of skin under it
            f.add(Ellipsoid(e + hR @ np.array([0, -0.1, 0.38]), (0.95, 0.55, 0.5), hR @ rot_matrix(0, 12, 0)), k=0.3)
            f.add(Ellipsoid(e + hR @ np.array([0.05, -0.05, -0.65]), (0.75, 0.42, 0.38), hR), k=0.25)
        else:
            f.add(Ellipsoid(e + hR @ np.array([0, -0.05, 0.6]), (0.8, 0.45, 0.4), hR), k=0.3)  # sagging brow
    f.add(Ellipsoid(hc + hR @ np.array([-0.1, -2.35, -0.6]), (0.5, 0.6, 0.85), hR @ rot_matrix(-20, 0, 10)), k=0.25)  # drooping nose
    mc = hc + hR @ np.array([0.1, -2.1, -1.7])
    f.sub(Ellipsoid(mc, (0.8, 0.62, 0.6), hR), k=0.2)  # slack mouth
    # gums and a few ruined teeth in the slack mouth: a lower gum ridge with stumps, two teeth hanging from above
    f.add(Ellipsoid(mc + hR @ np.array([0, 0.3, -0.48]), (0.55, 0.3, 0.16), hR), k=0.1)
    f.add(Ellipsoid(mc + hR @ np.array([0, 0.35, 0.47]), (0.5, 0.28, 0.14), hR), k=0.1)
    rt, tt = rf(0.17), rf(0.09)
    for x, ln in ((-0.42, 0.32), (-0.14, 0.42), (0.2, 0.26), (0.46, 0.36)):
        b = mc + hR @ np.array([x * 0.9, 0.12, -0.38])
        f.add(Cone(b, b + hR @ np.array([0.03 * x, -0.04, ln * 0.8]), rt, tt), k=0.04)
    for x, ln in ((-0.3, 0.34), (0.32, 0.28)):
        b = mc + hR @ np.array([x, 0.15, 0.4])
        f.add(Cone(b, b + hR @ np.array([0.0, -0.05, -ln * 0.8]), rt, tt), k=0.04)
    # ---- drips hanging from the chin, elbows and folds
    drips = [hc + hR @ np.array([0, -1.6, -2.7])] + [arms[sx][2] + np.array([0, 0, -1.7]) for sx in (-1, 1)]
    for k in range(5):
        a = rng.uniform(0, 2 * math.pi)
        drips.append(np.array([4.6 * math.cos(a), 1.0 + 4.2 * math.sin(a), Z(rng.uniform(4.0, 8.0))]))
    for q in drips:
        p = f.surface_point(q + np.array([0, 0, 2.0]), (0, 0, -1), t_max=4.0)
        if p is None:
            continue
        ln = rng.uniform(0.9, 1.6)
        f.add(Cone(p + np.array([0, 0, 0.2]), p - np.array([0, 0, ln]), 0.5, rh(0.35)), k=0.3)
        f.add(Sphere(p - np.array([0, 0, ln + 0.25]), 0.55), k=0.2)
    # ---- things sinking into the pool: a half-melted helmet, a femur, two ribs (blended in with a meniscus)
    hcn = np.array([5.5, -4.4, Z(0.35)])
    hax = _n(np.array([0.45, -0.35, 0.8]))  # helmet crown direction, tipped over
    u, v, w = frame(hax)
    HR = np.stack([u, v, w], 1)
    helm = Ellipsoid(hcn, (1.85, 1.75, 1.6), HR)
    f.add(helm, k=0.3)
    f.sub(Box(hcn - hax * 1.0, (2.5, 2.5, 1.0), 0.0, HR), k=0.1)  # the open rim side, sunk out of sight
    band_pts = [hcn + HR @ np.array([1.9 * math.cos(t), 1.8 * math.sin(t), 0.05]) for t in np.linspace(0, 2 * math.pi, 21)]
    f.add(Tube(band_pts, [rf(0.3)] * len(band_pts)), k=0.08)  # rim band
    f.add(Cone(hcn + HR @ np.array([0, -1.85, 0.0]), hcn + HR @ np.array([0, -1.2, 1.15]), rf(0.32), rf(0.3)), k=0.08)  # comb
    for t in (-0.9, 0.6, 2.2):  # sagging metal running down off the rim
        q = hcn + HR @ np.array([1.95 * math.cos(t), 1.85 * math.sin(t), 0.0])
        f.add(Cone(q, q + np.array([0, 0, -0.9]) + (q - hcn) * 0.12, 0.42, rh(0.3)), k=0.15)
    for op, p_, k in bone_ops((-1.4, -8.6, Z(0.55)), (1.6, -6.2, Z(1.0)), r=0.45, knob=0.75):
        f.apply(p_, op, k)
    for x0 in (2.4, 3.8):  # ribs arching out of the back of the pool, curving round to the ground
        for op, p_, k in bezier_tube_ops((x0, 8.0, Z(0.6)), (x0 + 1.8, 9.0, Z(1.9)), (x0 + 2.6, 10.0, Z(0.15)),
                                         rh(config.fdm_pick(0.34, 0.6)), rh(config.fdm_pick(0.27, 0.55)), n=8, k=0.05):
            f.apply(p_, op, k)
    Xc, Yc, Zc = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zc, f.d.shape)).astype(np.float32)
    low = np.broadcast_to(Zc, f.d.shape) < H + 1.5  # the dragging hand's claws stay on the base top
    f.d[low] = np.maximum(f.d, np.sqrt(Xc ** 2 + Yc ** 2) - (R_top - 0.25))[low].astype(np.float32)
    top = f.surface_point(hc, (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- hellish rock: brimstone crystals, cinder lumps, a chain trailing into the pool, a horn shard
    T = H + 0.1
    gops = []
    for (x, y, r) in [(-10.0, -1.0, 0.9), (9.6, 4.6, 0.8), (1.0, 10.6, 0.7)]:  # cinder lumps
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    for (cx, cy) in ((-9.4, 2.6), (10.2, -2.2), (-3.0, -10.6), (7.6, 8.2), (-10.4, -4.2)):  # brimstone crystal clusters
        for _ in range(5):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.55)
            q = np.array([cx + r * math.cos(a), cy + r * math.sin(a), H + 0.05])
            rr = rng.uniform(0.28, 0.45) * config.fdm_pick(1.0, 1.4)  # FDM: at least one 1 mm line across
            gops.append(("add", Box(q, (rr, rr * 0.8, rr * 1.2), rr * 0.25,
                                    rot_matrix(rng.uniform(-25, 25), rng.uniform(-25, 25), rng.uniform(0, 90))), 0.05))
    # chain: a shackle on the rock and links running into the flesh pool, the last ones sinking
    link_r = config.fdm_pick(0.22, 0.45)
    path = [np.array([-8.0, 5.3, T + 0.25]), np.array([-5.5, 2.7, T + 0.25])]
    nl = 4
    for i in range(nl):
        q = path[0] + (path[1] - path[0]) * i / (nl - 1)
        q[2] -= 0.3 * max(0, i - 1)  # the last links sink
        Rl = rot_matrix(90 if i % 2 else 0, 0, 40)
        gops += _ring_ops(q, Rl, 0.65, 0.4, link_r)
    sh = path[0] + np.array([-0.5, 1.25, -0.15])
    gops += _ring_ops(sh, rot_matrix(0, 0, 0), 0.85, 0.85, config.fdm_pick(0.35, 0.5), n=17)
    gops.append(("add", Cone((6.0, 9.4 - 1.2, T + 0.5), (9.0, 7.6, T + 0.6), 0.75, rh(0.3)), 0.1))  # horn shard
    gops += bone_ops((-8.8, -6.2, T + 0.05), (-6.4, -8.6, T + 0.05), r=0.45, knob=0.75)
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg2 = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(Zg2, gf.d.shape)).astype(np.float32)
    # ---- fire cracks cut into the base itself: low crusted lips raised along each crack (their inner faces
    # set back from the cut with a smooth blend, so no knife-edge walls), then the fissure subtracted from
    # the base manifold; and brimstone pits
    CRACKS.clear()
    cracks = [(15, 11.2), (100, 11.2), (172, 11.0), (250, 11.2), (356, 11.2)]  # clear of the helmet and femur
    lops, cops = [], []
    gr = config.fdm_pick(0.4, 0.6)
    def rim_r(a0):  # outermost radius along angle a0 where the flesh (pool, tongue, sunk props) nears the rock
        d = np.array([math.cos(math.radians(a0)), math.sin(math.radians(a0)), 0.0])
        rs_ = np.arange(3.0, 12.0, 0.05)
        q = rs_[:, None] * d + np.array([0, 0, H + 0.2])
        near = np.nonzero(f.sample(q) < 0.6)[0]
        return float(rs_[near[-1]]) if len(near) else 3.0

    for a0, r1 in cracks:
        # each fissure starts under the pool and runs out across the rock; the groove is cut through the
        # flesh as well (the pool drains into it), so no thin skin of flesh is left bridging the groove,
        # while the crusted lips are raised only on the rock, clear of the meniscus rim
        re_ = rim_r(a0)
        r0 = max(6.5, re_ - 1.2)
        CRACKS.append((a0, round(r0, 2), round(re_, 2), r1))
        pts = _crack_path(rng, a0, r0, r1, 0.0, n=6)
        rock = [p for p in pts if np.hypot(p[0], p[1]) > re_ + 0.3]
        top_ = [p + np.array([0, 0, H - 0.05]) for p in pts]
        n = len(pts)
        if len(rock) >= 2 and not config.FDM:  # FDM: no crusted lips, the plain fissure prints cleaner
            lops.append(("add", Tube([p + np.array([0, 0, H - 1.2]) for p in rock], [1.4] * (len(rock) - 1) + [1.0]), 0.0))
        cops.append(("add", Tube(top_, [gr] * (n - 2) + [gr * 0.8, gr * 0.6]), 0.0))
        # clear the rock texture standing over the groove (it left slivers bridging it); for FDM the cutter
        # flares upward into a V, so its edges meet the bumpy rock at an obtuse angle instead of a knife edge
        ro = [p + np.array([0, 0, H - 0.05]) for p in pts if np.hypot(p[0], p[1]) > re_ - 0.1]  # the rock part only
        for dz, fl in config.fdm_pick(((0.35, 1.0), (0.75, 1.0)), ((0.35, 1.45), (0.75, 1.9), (1.15, 2.35))):
            if len(ro) >= 2:
                cops.append(("add", Tube([p + np.array([0, 0, dz]) for p in ro], [gr * fl] * (len(ro) - 1) + [gr * 0.6 * fl]), 0.0))
        lops.append(("sub", Tube(top_, [gr + 0.06] * (n - 2) + [gr * 0.8 + 0.06, gr * 0.6 + 0.06]), 0.18))
        # a side branch off the middle of the crack
        under = [p for p in pts if np.hypot(p[0], p[1]) < re_ + 0.8]
        if len(under) >= 1:  # slice the pool edge the full height of the flesh, so the groove is open to the sky
            seg = under + [pts[len(under)]] if len(under) < len(pts) else under
            for dz in (0.5, 1.1, 1.7, 2.3):
                cops.append(("add", Tube([p + np.array([0, 0, H + dz]) for p in seg], [gr] * len(seg)), 0.0))
        m = pts[3]
        if config.FDM or np.hypot(m[0], m[1]) < re_ + 0.6:  # FDM: no side branches (they printed as slivers)
            continue
        a = math.radians(a0 + rng.choice([-1, 1]) * rng.uniform(35, 55))
        b = m + np.array([math.cos(a), math.sin(a), 0]) * 1.6
        if np.hypot(b[0], b[1]) < R_top - 0.8:
            for dz, fl in config.fdm_pick(((-0.05, 1.0), (0.3, 1.0), (0.7, 1.0)), ((-0.05, 1.0), (0.35, 1.45), (0.75, 1.9), (1.15, 2.35))):
                cops.append(("add", Cone(m + np.array([0, 0, H + dz]), b + np.array([0, 0, H + dz]), gr * 0.85 * fl, gr * 0.6 * fl), 0.0))
            if not config.FDM:
                lops.append(("add", Cone(m + np.array([0, 0, H - 1.2]), b + np.array([0, 0, H - 1.2]), 1.25, 1.0), 0.0))
            lops.append(("sub", Cone(m + np.array([0, 0, H - 0.05]), b + np.array([0, 0, H - 0.05]), gr * 0.85 + 0.06, gr * 0.6 + 0.06), 0.18))
    for _ in range(14):  # brimstone pits
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(9.0, R_top - 0.9)
        cops.append(("add", Sphere((r * math.cos(a), r * math.sin(a), H + 0.05), rng.uniform(0.25, 0.4)), 0.0))
    base, _ = textured_base(D, "rocky", seed=seed)
    if any(op[0] == "add" for op in lops):
        lf = field_from_ops(lops, config.vox(0.07), pad=0.4)
        Xl, Yl, Zl = lf.grid()
        lf.d = np.maximum(lf.d, (H - 1.5) - np.broadcast_to(Zl, lf.d.shape)).astype(np.float32)
        lf.d = np.maximum(lf.d, np.sqrt(Xl ** 2 + Yl ** 2) - (R_top - 0.3)).astype(np.float32)  # inside the base edge
        base = base + lf.to_manifold()
    cf = field_from_ops(cops, config.vox(0.07), pad=0.4)
    fig = (base + m_body) - cf.to_manifold()
    parts = sorted(fig.decompose(), key=lambda m: -m.volume())
    fig = parts[0]  # drop specks a crack cut can leave on a texture bump
    return fig + gf.to_manifold()


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lemure.py",
#  "items": [
#   {"id": "detail:lemure", "name": "Lemure", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/lemure.jpg", "hp": 13, "armor_class": 7, "challenge": 0.0, "stat_block": "Lemure (SRD 5.1)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["bludgeoning"],
#     "environment": ["nine-hells"],
#     "features": ["claws", "devil", "drips", "folds", "melting flesh"],
#     "gear": ["bone", "chain", "helmet"],
#     "immunity": ["fire", "poison"],
#     "origin": ["roman"],
#     "pose": ["dragging forward"],
#     "race": ["lemure"],
#     "resistance": ["cold"],
#     "role": ["horde"],
#     "weapons": ["claws"]}}
#  ]}
# ///
