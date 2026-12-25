"""Brown Bear (new monster), Large, 50 mm base: a big brown bear on all fours on a forest floor,
shoulders humped, head low and thrust forward, jaws open in a roar, one forepaw lifted and
swiping.

Body: one seamless form swept along a Catmull-Rom spline with a changing section (as the Giant
Badger and Giant Weasel): a thick neck, the big shoulder hump, a deep barrel body slung low and a
broad rump with a stub tail. Head (realism pass): a domed forehead over a dished face, a long,
squared muzzle, small eyes under a heavy brow, small round ears set wide, a broad nose pad with
nostrils; the jaws open in a roar with a real lower jaw, lips curled back off the canines and a
row of teeth along each jaw, and a tongue. Coat (realism pass): directional lock fur
(`bugbear.LockFur` through `canine.fur_pass`, as the Dire Wolf) that follows the body: long and
shaggy over the hump, the neck ruff and the backs of the legs, short and close on the face and
paws.

Legs (realism pass): short and heavy under a low body. Thick forearms with a rounded elbow; hind
legs with the knee forward, the heel low and a long, flat plantigrade foot. The right forepaw is
raised and swiping, its palm turned to show the pads, with five long, spread claws; the other paws
are flat with long curved claws.

Base (rocky forest floor, realism pass): a rotten log torn open with splinters and grubs spilling
from it, a salmon lying by the edge of a stream of water-smoothed stones, and ferns.

Engraved HP 34 (SRD 5.1 Brown Bear).

Conventions: millimetres, Z up, the bear faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bodyfur import LockFur, limb_regions, spline_regions
from detailed.canine import _n, fur_pass
from detailed.imp import _Cyl
from detailed.parts import bezier_tube_ops

META = {"name": "Brown Bear", "diam": 50.0, "size": "L", "height": 20.0, "color": (128, 100, 80)}
TAGS = {"category": "monster", "race": "brown bear", "creature_type": "beast", "role": "brute",
        "weapons": ["bite", "claws"], "gear": ["log", "fish"], "armor": "none",
        "features": ["shoulder hump", "shaggy fur", "claws", "roar"], "pose": "on all fours, swiping"}
# realism pass: the whole body slung about 2 mm lower over shorter legs
CTRL = [(-0.8, -18.2, 7.0), (-0.6, -15.8, 7.8), (-0.3, -12.8, 9.2), (0.0, -8.6, 11.4), (0.0, -4.0, 12.2),
        (0.0, 1.0, 11.4), (0.0, 6.0, 11.0), (0.0, 10.0, 10.4), (0.0, 12.6, 8.8)]
TOP = None


def catmull(ctrl, n=300):
    P = np.asarray(ctrl, float)
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    pts = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1], C[i], C[i + 1], C[i + 2]
        for t in np.linspace(0, 1, 30, endpoint=False):
            t2, t3 = t * t, t * t * t
            pts.append(0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    pts.append(P[-1])
    pts = np.asarray(pts)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    si = np.linspace(0, s[-1], n)
    return np.stack([np.interp(si, s, pts[:, k]) for k in range(3)], 1), si / s[-1]


def profile(u):
    # realism pass: a squarer, longer muzzle (0..0.08) before the broad skull
    k = np.array([(0.0, 1.9, 1.45), (0.05, 2.1, 1.7), (0.09, 2.5, 2.2), (0.14, 3.4, 3.0), (0.22, 3.6, 3.4),
                  (0.32, 4.8, 4.8), (0.45, 5.6, 5.4), (0.65, 5.8, 5.2), (0.82, 5.6, 5.0), (0.95, 4.0, 3.6), (1.0, 2.0, 1.8)])
    return float(np.interp(u, k[:, 0], k[:, 1])), float(np.interp(u, k[:, 0], k[:, 2]))


def frame_at(t):
    t = _n(t)
    x = _n(np.cross(t, (0, 0, 1.0)))
    z = np.cross(x, t)
    return np.stack([x, t, z], 1)


def build(seed=34):
    global TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.13, 0.14))
    rh, rf = config.r_haft, config.r_feature
    pts, u = catmull([(x, y, H + z) for x, y, z in CTRL])
    tang = np.gradient(pts, axis=0)
    N = len(pts) - 1
    ops = []
    for i in range(0, len(pts), 2):
        w, hh = profile(u[i])
        Rm = frame_at(tang[i])
        ops.append(("add", Ellipsoid(pts[i], (w, np.linalg.norm(tang[i]) * 1.8 + 0.4, hh), Rm), 0.8))
    ops.append(("add", Ellipsoid((0, -5.0, H + 15.6), (4.2, 4.8, 2.6)), 2.0))  # shoulder hump
    ops.append(("add", Ellipsoid(pts[-1] + np.array([0, 1.2, 0.4]), (1.0, 0.9, 0.9)), 0.4))  # stub tail
    # chest brisket and belly line: a deeper keel between the forelegs, a fuller flank
    ops.append(("add", Ellipsoid((0, -7.2, H + 7.0), (3.4, 4.6, 2.6)), 1.4))
    ops.append(("add", Ellipsoid((0, 4.0, H + 7.8), (3.8, 5.0, 2.4)), 1.4))
    # ---- head volumes (realism pass): a domed forehead behind a dished stop, a squared muzzle,
    # and heavy cheeks (the lower jaw is added after the fur pass)
    ih = int(0.12 * N)
    Rh = frame_at(tang[ih])
    hx, hy, hz = Rh[:, 0], Rh[:, 1], Rh[:, 2]
    ops.append(("add", Ellipsoid(pts[ih] + hz * 1.5 + hy * 0.9, (2.7, 2.2, 1.6), Rh), 0.9))  # forehead dome
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(pts[ih] + hx * sx * 2.2 - hz * 0.6 + hy * 0.6, (1.4, 1.8, 1.6), Rh), 0.8))  # cheek
    im = int(0.03 * N)
    ops.append(("add", Ellipsoid(pts[im] + hz * 0.35, (1.55, 2.4, 1.0), Rh), 0.5))  # squared muzzle bridge
    # ---- legs (realism pass): shorter and heavier; plantigrade hind feet
    paws = []
    legsegs = []
    for y, front in ((-6.6, True), (8.4, False)):
        for sx in (-1, 1):
            sh = np.array([sx * 3.6, y, H + (9.0 if front else 9.4)])
            raised = front and sx == -1
            if front:
                if raised:
                    el = np.array([-7.4, y - 3.4, H + 9.6])
                    pw = np.array([-8.6, y - 7.8, H + 8.4])
                else:
                    el = np.array([sx * 4.6, y + 0.6, H + 5.0])  # elbow tucked back
                    pw = np.array([sx * 4.7, y - 1.6, H + 1.4])
                r0 = 3.2
                mass = (3.8, 3.6, 3.8)
                ops.append(("add", Ellipsoid(sh + np.array([sx * 0.3, 0.0, 0.0]), mass), 1.4))
                ops.append(("add", Sphere(el + np.array([sx * 0.2, 0.8, 0.2]), r0 * 0.74), 0.5))  # point of the elbow
                ops.append(("add", Cone(sh, el, r0, r0 * 0.82), 1.2))
                ops.append(("add", Cone(el, pw, r0 * 0.86, r0 * 0.7), 0.6))
                # heavy forearm muscle below the elbow
                fm = el + (pw - el) * 0.3 + np.array([sx * 0.3, -0.3, 0.0])
                ops.append(("add", Ellipsoid(fm, (2.3, 2.3, 2.4)), 0.8))
                ops.append(("add", Ellipsoid(pw + (np.array([0, -1.0, -0.3]) if not raised else np.array([-0.4, -1.0, 0.0])),
                                             (2.2, 2.5, 1.2) if not raised else (2.0, 2.3, 1.3),
                                             rot_matrix(70, 0, -30) if raised else None), 0.5))
                legsegs += [(sh, el, r0), (el, pw, r0 * 0.8)]
            else:
                # haunch, knee forward, heel low behind, a long flat foot from heel to toes
                kn = np.array([sx * 4.4, y - 1.6, H + 5.4])
                heel = np.array([sx * 4.5, y + 2.0, H + 1.9])
                pw = np.array([sx * 4.6, y - 0.6, H + 1.3])  # toe-end reference for the claws
                ops.append(("add", Ellipsoid(sh + np.array([sx * 0.3, 0.6, 0.0]), (3.6, 4.2, 3.8)), 1.4))  # haunch
                ops.append(("add", Cone(sh, kn, 3.6, 2.7), 1.2))
                ops.append(("add", Cone(kn, heel, 2.6, 1.6), 0.6))
                ops.append(("add", Sphere(heel + np.array([0, 0.3, -0.1]), 1.45), 0.4))  # heel
                ops.append(("add", Ellipsoid((sx * 4.55, y + 0.9, H + 0.95), (2.0, 3.2, 1.0)), 0.5))  # plantigrade sole
                ops.append(("add", Ellipsoid(pw + np.array([0, -1.0, -0.3]), (2.1, 1.6, 1.0)), 0.4))  # toes
                legsegs += [(sh, kn, 3.4), (kn, heel, 2.2)]
            paws.append((pw, sx, front, raised))
    f = field_from_ops(ops, h, pad=2.4)
    # ---- coat (realism pass): directional locks along the body, long over the hump and ruff and on
    # the backs of the legs, short on the face and paws
    regions = spline_regions(pts, u, profile, [
        (0.0, 0.1, 0.32, 0.55, 0.05),   # muzzle: velvet
        (0.1, 0.22, 0.45, 0.9, 0.12),   # skull and cheeks
        (0.22, 0.36, 1.2, 2.8, 0.26),   # neck ruff: long
        (0.36, 0.7, 1.45, 2.4, 0.2),    # back and flanks: shaggy
        (0.7, 1.0, 1.05, 2.0, 0.22),    # rump
    ], seed, pieces=3, droop=0.45)
    regions.append(LockFur([((0, -9.0, H + 14.6), (0, -1.0, H + 15.0), 4.6)], _n((0, 0.8, -0.45)), 1.25, 3.0, 0.26, seed + 40))  # hump
    regions += limb_regions(legsegs, seed + 50, 1.15, 2.3, 0.2)  # legs: long, hanging
    regions += limb_regions([(pw + np.array([0, 0, 1.6]), pw + np.array([0, -1.6, -0.2]), 1.6) for pw, *_ in paws],
                            seed + 70, 0.35, 0.55, 0.05)  # paws: short and close
    body_fur = LockFur([], (0, 0.9, -0.4), 1.3, 2.2, 0.2, seed + 90)
    nose = pts[0] - hy * 0.3 + hz * 0.6
    mc = pts[int(0.04 * N)] - hz * 0.9
    quiet = [(pts[0], pts[im], 1.3), (mc + hy * 1.5, mc - hy * 1.6, 1.4)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=1.3)
    # ---- claws, and pads on the raised paw's palm
    for pw, sx, front, raised in paws:
        for k in range(5):
            a = math.radians(-36 + 18 * k)
            if raised:
                d = _n(np.array([-0.5 + math.sin(a) * 0.9, -1.0, -0.2 + 0.3 * math.cos(a)]))
                b = pw + np.array([-0.4, -2.6, 0.0]) + np.array([math.sin(a) * 1.7, 0, math.cos(a) * 0.4 - 0.2])
                L = 3.0
            else:
                d = np.array([math.sin(a), -math.cos(a), 0.0])
                b = pw + np.array([math.sin(a) * 1.4, -2.8, -0.5])
                L = 2.0 if front else 1.5
            c1 = b + d * L * 0.6 + np.array([0, 0, 0.25])
            c2 = b + d * L + np.array([0, 0, -0.55 if not raised else -0.9])
            f.add(Cone(b, c1, rh(0.5), rh(0.4)), k=0.1)
            f.add(Cone(c1, c2, rh(0.4), rf(0.15)), k=0.04)
        if raised:  # palm turned down and out: a broad metacarpal pad and five toe pads
            Rp = rot_matrix(70, 0, -30)
            pc = pw + np.array([-0.4, -1.0, 0.0])
            nrm = _n(Rp @ np.array([0, 0, -1.0]))
            f.add(Ellipsoid(pc + nrm * 1.05, (1.3, 0.8, 0.3), Rp), k=0.15)
            for k in range(5):
                a = math.radians(-36 + 18 * k)
                tp = pw + np.array([-0.4, -2.3, 0.0]) + np.array([math.sin(a) * 1.5, 0, math.cos(a) * 0.4 - 0.2])
                f.add(Sphere(tp + nrm * 0.75, 0.42), k=0.1)
    # ---- head: eyes, ears, nose pad, open jaws, canines, teeth, curled lips, tongue
    w, hh = profile(u[ih])
    for sx in (-1, 1):
        e = pts[ih] + hx * sx * (w - 0.5) + hz * 1.3 - hy * 0.2
        f.sub(Sphere(e, 0.55), k=0.15)
        f.add(Sphere(e + hy * 0.15, 0.42), k=0.05)  # small eye
        f.add(Ellipsoid(e + hz * 0.6 - hy * 0.05, (0.95, 0.6, 0.38), Rh), k=0.3)  # heavy brow
        ea = pts[int(0.2 * N)] + hx * sx * 3.0 + hz * 3.0
        f.add(Ellipsoid(ea, (0.95, 0.6, 1.0), Rh), k=0.3)  # small round ear
        f.sub(Sphere(ea - hy * 0.45 + hx * sx * 0.1, 0.55), k=0.1)
    f.add(Ellipsoid(nose, (1.1, 0.65, 0.75), Rh), k=0.25)  # broad nose pad
    for sx in (-1, 1):
        f.sub(Sphere(nose - hy * 0.6 + hx * sx * 0.45, 0.27), k=0.03)
    f.sub(Cone(nose - hy * 0.55 + hz * 0.1, nose - hy * 0.55 - hz * 0.7, 0.1), k=0.03)  # philtrum
    # the roar (realism pass): a palate cut under the muzzle, a lower jaw hinged below the eye and
    # dropped 32 degrees, lips curled back off the teeth, and a tongue lying in the jaw
    up = pts[int(0.04 * N)] - hz * 1.35  # underside of the upper jaw
    f.sub(Ellipsoid(up + hy * 0.4, (1.05, 2.4, 0.5), Rh), k=0.2)  # palate
    hinge = pts[int(0.12 * N)] - hz * 1.6 - hy * 0.2
    ja = math.radians(32.0)
    dj = _n(-hy * math.cos(ja) - hz * math.sin(ja))  # along the jaw, forward and down
    Rj = np.stack([hx, -dj, np.cross(hx, -dj)], 1)  # columns: side, back along the jaw, jaw top normal
    nj = Rj[:, 2]
    jt = hinge + dj * 4.4  # chin
    f.add(Cone(hinge, jt, 1.6, 1.05), k=0.5)
    f.add(Ellipsoid(hinge + dj * 1.6 - nj * 0.45, (1.35, 1.9, 0.8), Rj), k=0.5)  # jaw belly
    f.sub(Ellipsoid(hinge + dj * 2.6 + nj * 0.85, (0.85, 1.9, 0.42), Rj), k=0.15)  # mouth floor
    f.add(Ellipsoid(hinge + dj * 2.5 + nj * 0.55, (0.7, 1.6, 0.28), Rj), k=0.12)  # tongue
    for sx in (-1, 1):
        # rolled upper lip along the muzzle, drawn back and up at the corner; a lower lip on the jaw
        f.add(Cone(up + hx * sx * 1.35 - hy * 1.6, up + hx * sx * 1.6 + hy * 1.6 + hz * 0.35, rh(0.34), rh(0.3)), k=0.3)
        f.add(Cone(jt + hx * sx * 0.75 + nj * 0.55 + dj * 0.2, hinge + dj * 1.2 + hx * sx * 1.25 + nj * 0.95, rh(0.3), rh(0.3)), k=0.35)
        # upper canine and cheek teeth, pointing down out of the palate rim
        q = up + hx * sx * 0.95 - hy * 1.7 + hz * 0.1
        f.add(Cone(q, q - hz * 1.0, rf(0.34), rf(0.1)), k=0.05)
        for t in (0.1, 1.0):
            qu = up + hx * sx * 1.1 + hy * t + hz * 0.05
            f.add(Cone(qu, qu - hz * 0.42, rf(0.22), rf(0.1)), k=0.03)
        # lower canine near the chin and cheek teeth, pointing up from the jaw
        ql = jt + hx * sx * 0.62 + nj * 0.65 - dj * 0.35
        f.add(Cone(ql, ql + nj * 0.95, rf(0.32), rf(0.1)), k=0.05)
        for t in (1.2, 2.1):
            qj = hinge + dj * t + hx * sx * 0.95 + nj * 0.9
            f.add(Cone(qj, qj + nj * 0.38, rf(0.22), rf(0.1)), k=0.03)
        qi = up + hx * sx * 0.3 - hy * 2.05 + hz * 0.1  # upper incisors
        f.add(Cone(qi, qi - hz * 0.5, rf(0.17), rf(0.1)), k=0.02)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point((0, -5.0, H + 14.0), (0, 0, 1), t_max=8.0)
    TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- forest floor: torn rotten log with splinters and grubs, a salmon by a stream edge, ferns
    T = H + 0.1
    gops = []
    rng = np.random.default_rng(seed)
    lc = np.array([13.0, -6.0, T + 2.0])
    la = _n(np.array([0.3, 1.0, 0.0]))
    bark = Noise3(0.9, seed + 5)
    gops.append(("add", Displace(_Cyl(lc, la, 2.2, 6.0, 0.3), lambda X, Y, Z: 0.12 * bark(X * 1.4, Y * 0.35, Z * 1.4), 0.15), 0.0))
    Rl = rot_matrix(0, 0, -17)
    gops.append(("sub", Ellipsoid(lc + np.array([0, -1.0, 1.4]), (1.6, 3.2, 1.6), Rl), 0.3))  # torn open
    for k in range(7):  # splinters standing up round the tear, and fallen ones
        a = rng.uniform(0, 2 * math.pi)
        p0 = lc + Rl @ np.array([1.6 * math.cos(a), -1.0 + 2.8 * math.sin(a), 1.2])
        p1 = p0 + np.array([rng.uniform(-0.6, 0.6), rng.uniform(-0.6, 0.6), rng.uniform(0.8, 1.6)])
        gops.append(("add", Cone(p0, p1, rh(0.42), rf(0.24)), 0.05))
    for k in range(4):
        p0 = lc + np.array([-2.8 - 1.2 * k * 0.5, -4.0 + 1.6 * k, -1.85])
        gops.append(("add", Cone(p0, p0 + np.array([-1.4, 0.6 * (k - 1.5), 0.0]), rh(0.4), rf(0.24)), 0.05))
    for k, (gx, gy) in enumerate(((-3.2, -3.0), (-3.8, -1.2), (-2.6, 0.6), (-0.6, -2.2))):  # grubs spilling out
        g0 = lc + np.array([gx, gy, -1.7])
        ang = rng.uniform(0, 2 * math.pi)
        dd = np.array([math.cos(ang), math.sin(ang), 0.0])
        for j in range(4):  # a curled, segmented C
            c = g0 + dd * 0.38 * j + np.cross(dd, (0, 0, 1)) * 0.12 * j * j
            gops.append(("add", Sphere(c, rh(0.32 - 0.02 * j)), 0.08))
    # stream along the back left edge: water-smoothed stones in a bank round a smooth, flat pool
    pool_c = np.array([-12.5, 9.0, H + 0.18])
    gops.append(("add", Ellipsoid(pool_c, (7.0, 4.2, 0.35), rot_matrix(0, 0, 35)), 0.0))
    for k in range(13):
        a = math.radians(-60 + 300 * k / 12)
        c = pool_c + rot_matrix(0, 0, 35) @ np.array([7.4 * math.cos(a), 4.7 * math.sin(a), 0.0])
        if np.hypot(c[0], c[1]) > 23.0:
            continue
        r = rng.uniform(0.8, 1.4)
        gops.append(("add", Ellipsoid((c[0], c[1], H + 0.15), (r, r * 0.8, r * 0.55), rot_matrix(0, 0, rng.uniform(0, 180))), 0.2))
    # salmon on the bank: a deep body, a hooked jaw, dorsal and adipose fins, a forked tail
    Rf = rot_matrix(0, 0, 40)
    fc = np.array([-9.0, -2.0, T + 0.8])
    gops.append(("add", Ellipsoid(fc, (0.9, 3.0, 0.95), Rf), 0.0))
    gops.append(("add", Ellipsoid(fc + Rf @ np.array([0, -3.0, -0.05]), (0.6, 0.9, 0.6), Rf), 0.3))  # head
    gops.append(("add", Cone(fc + Rf @ np.array([0, -3.6, 0.1]), fc + Rf @ np.array([0, -4.1, -0.25]), rh(0.25), rf(0.12)), 0.05))  # kype
    ft = config.fdm_pick(0.72, 1.1)  # fin and leaflet thickness (full)
    gops.append(("add", Ellipsoid(fc + Rf @ np.array([0, -0.2, 0.95]), (ft / 2, 0.9, 0.5), Rf), 0.1))  # dorsal fin
    gops.append(("add", Ellipsoid(fc + Rf @ np.array([0, 1.9, 0.6]), (ft / 2, 0.35, 0.25), Rf), 0.1))  # adipose fin
    tb = fc + Rf @ np.array([0, 3.0, 0.0])
    gops.append(("add", Cone(fc + Rf @ np.array([0, 2.2, 0.0]), tb, 0.55, 0.32), 0.2))  # wrist of the tail
    for sz in (-1, 1):
        tp = tb + Rf @ np.array([0, 1.2, sz * 0.75])
        gops.append(("add", Cone(tb, tp, 0.32, rf(0.15)), 0.08))
        gops.append(("add", Ellipsoid((tb + tp) / 2, (ft / 2, 0.6, 0.35), Rf @ rot_matrix(sz * 30, 0, 0)), 0.08))
    eye = fc + Rf @ np.array([0.55, -3.05, 0.2])
    gops.append(("sub", Sphere(eye, 0.2), 0.02))
    # ferns: arching fronds with paired leaflets
    for fx, fy, fa, fl in ((17.0, 4.0, 200, 6.0), (15.0, 8.0, 160, 5.0), (-4.0, 18.5, 110, 5.0)):
        base_p = np.array([fx, fy, H + 0.1])
        dirn = np.array([math.cos(math.radians(fa)), math.sin(math.radians(fa)), 0.0])
        mid = base_p + dirn * fl * 0.5 + np.array([0, 0, 2.0])
        tip = base_p + dirn * fl + np.array([0, 0, 0.6])
        gops += bezier_tube_ops(base_p, mid, tip, rh(0.4), rf(0.26), n=10, k=0.05)
        side = np.cross(dirn, (0, 0, 1))
        for j in range(1, 9):
            t = j / 9.5
            c = (1 - t) ** 2 * base_p + 2 * (1 - t) * t * mid + t * t * tip
            ln = 2.2 * (1 - t) + 0.5
            for s in (-1, 1):
                lc2 = c + side * s * ln * 0.55
                a = math.degrees(math.atan2(side[1] * s + dirn[1] * 0.5, side[0] * s + dirn[0] * 0.5))
                gops.append(("add", Ellipsoid(lc2, (ln * 0.5, 0.42, ft / 2), rot_matrix(0, 0, a)), 0.05))
    for (x, y, r) in [(16.0, 10.0, 0.9), (6.0, -19.0, 0.7), (-17.0, -8.0, 0.8)]:
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = field_from_ops(gops, config.vox(0.11), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the shoulder hump above the base top."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/brown_bear.py",
#  "items": [
#   {"id": "detail:brown_bear", "name": "Brown Bear", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/brown_bear.jpg", "hp": 34, "armor_class": 11, "challenge": 1.0, "stat_block": "Brown Bear (SRD 5.1)", "engraved": "HP 34",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "feywild", "forest", "hills", "mountain"],
#     "features": ["claws", "roar", "shaggy fur", "shoulder hump"],
#     "gear": ["fish", "log"],
#     "pose": ["on all fours, swiping"],
#     "race": ["brown bear"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
