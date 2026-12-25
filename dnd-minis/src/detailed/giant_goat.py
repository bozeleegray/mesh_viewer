"""Giant Goat (new monster), Large, 50 mm base: a great mountain goat charging off a rock step, the
head raised to brow level with the chin tucked so the brow and horn bosses lead, the neck thrust out,
the body tilted forward, the forelegs gathered back under the chest and the hind legs extended in a
drive, its massive ridged horns sweeping back and round over the neck.

Detail pass: the charge pose (above); a flowing beard tuft of nine packed locks swept back under the
throat, with strand grooves (resin); horns heavier at the base with a triangular section (a keel
along the outer edge of the curl), a shorter spiral that ends back by the ears, clear of the cheeks,
and deeper growth grooves that ride up over the keel; hooves set on their own ground level; the base
gains the rock step with fallen chips, and cushions of alpine flowers.

Body: one seamless form swept along a Catmull-Rom spline with a changing section (as the Brown Bear
and Giant Badger): a long narrow head with a Roman nose, a thick muscular neck lowered for the
charge, a deep chest and barrel, a level back, a short upturned tail. Coat: a long shaggy beard
and throat mane, a coarse coat (noise and directional
streaks on resin).

Horns: two heavy horns spiralling back and outward from the crown, each a tapering tube along a
logarithmic spiral with raised growth ridges ringing it.

Head: eyes with horizontal pupils, ears swept sideways, nostrils, a long beard.

Legs: long and strong; the forelegs braced forward, the hind legs gathered to push, each with a
knee or hock, a pastern and a cloven hoof (two toes with a cleft).

Base (rocky mountain ledge): stepped slabs and scree, a tuft of grass.

Realism pass: the coat is long shaggy locks hanging down and back from the dorsal line
(grooves phased by the distance along the spine, slanted back as they descend; `spinefur`), with
the grain running down the legs and short close hair below the knees and hocks; the old
world-aligned streaks drew contour rings round the body. Body masses under the swept form (shoulder
blades, points of the shoulder, brisket, haunches, a tucked-up belly). Jointed legs in place of
straight cones on ball knees: upper arm to the elbow, forearm with its muscle belly, a flat knee, a
slim cannon, fetlock and pastern in front; thigh, stifle, gaskin, Achilles tendon to a sharp hock
and a long cannon behind. Cloven hooves as two wedge-shaped claws with a cleft, a coronet and two
dewclaws. A beard of seven separate locks instead of one drip. Horn annulations cut as shallow
grooves (closer toward the tip) instead of added hoops.

Engraved HP 19 (SRD 5.1 Giant Goat).

Conventions: millimetres, Z up, the goat faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.parts import bezier_tube_ops
from detailed.spinefur import chain_samples, spine_coords, spine_noise

META = {"name": "Giant Goat", "diam": 50.0, "size": "L", "height": 26.0, "color": (156, 146, 128)}
TAGS = {"category": "monster", "race": "giant goat", "creature_type": "beast", "role": "charger",
        "weapons": ["ram"], "gear": [], "armor": "none",
        "features": ["spiral horns", "beard", "shaggy coat", "cloven hooves"], "pose": "head lowered to charge"}
# charging: the head raised to brow level with the chin tucked (the face near vertical, the brow and
# horn bosses forward), the neck level and thrust out, the body tilted forward
CTRL = [(0.0, -17.4, 11.6), (0.0, -17.9, 13.6), (0.0, -17.2, 15.7), (0.0, -14.6, 17.0), (0.0, -10.6, 16.9),
        (0.0, -6.6, 16.8), (0.0, -2.0, 17.4), (0.0, 3.0, 17.9), (0.0, 7.4, 18.4), (0.0, 9.4, 19.4)]
STEP = 1.6  # the rock step the hind hooves drive off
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
    k = np.array([(0.0, 0.9, 1.0), (0.07, 1.5, 1.6), (0.14, 2.1, 2.3), (0.2, 2.0, 2.4), (0.3, 2.6, 3.4),
                  (0.42, 3.6, 4.4), (0.6, 3.8, 4.2), (0.8, 3.6, 4.0), (0.92, 2.6, 2.6), (1.0, 0.8, 0.7)])
    return float(np.interp(u, k[:, 0], k[:, 1])), float(np.interp(u, k[:, 0], k[:, 2]))


def frame_at(t):
    t = _n(t)
    x = _n(np.cross(t, (0, 0, 1.0)))
    z = np.cross(x, t)
    return np.stack([x, t, z], 1)


def make_horns(ops, crown):
    """Two spiral horns from the crown: adds their ops, returns [(points, radii)] for the growth rings.
    Module-level so a figure built on this goat can swap the horns."""
    horn_pts = []
    for sx in (-1, 1):
        root = crown + np.array([sx * 0.9, 0, 0])
        hp = []
        n_hat = _n(np.array([sx * 0.8, 0.0, 0.6]))  # spiral plane tilted outward from the head
        r0 = 3.8
        C = root + np.array([0, r0, 0])
        for t in np.linspace(0, 1, 36):
            a = 1.4 * math.pi * t
            r = r0 * math.exp(-0.2 * a)
            hp.append(C + r * (-math.cos(a) * np.array([0, 1.0, 0]) + math.sin(a) * n_hat) + np.array([sx * 0.45 * a, 0, 0]))
        radii = [1.7 * (1 - 0.8 * t) ** 1.1 + 0.14 for t in np.linspace(0, 1, 36)]  # heavier at the base
        for i in range(len(hp) - 1):
            ops.append(("add", Cone(hp[i], hp[i + 1], radii[i], radii[i + 1]), 0.2))
            # triangular section: a keel along the front (outer) edge of the curl and a flat inner face
            ax_ = _n(hp[i + 1] - hp[i])
            out = _n(np.cross(ax_, np.array([sx * 1.0, 0, 0])) * -1.0)
            out = _n(out - ax_ * (out @ ax_))
            ops.append(("add", Cone(hp[i] + out * radii[i] * 0.55, hp[i + 1] + out * radii[i + 1] * 0.55,
                                    radii[i] * 0.55, radii[i + 1] * 0.55), 0.15))
        horn_pts.append((hp, radii))
    return horn_pts


def build(seed=19):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.12, 0.13))
    rh, rf = config.r_haft, config.r_feature
    pts, u = catmull([(x, y, H + z) for x, y, z in CTRL])
    tang = np.gradient(pts, axis=0)
    ops = []
    for i in range(0, len(pts), 2):
        w, hh = profile(u[i])
        Rm = frame_at(tang[i])
        ops.append(("add", Ellipsoid(pts[i], (w, np.linalg.norm(tang[i]) * 1.8 + 0.35, hh), Rm), 0.7))
    # realism pass: body masses under the swept form, so the trunk is not a uniform tube: the
    # shoulder blades and the point of the shoulder, a deep brisket between the forelegs, the belly
    # tucked up behind the ribs, and round haunches over the hind legs
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 2.55, -6.4, H + 15.0), (1.0, 2.2, 2.9), rot_matrix(-22, 0, 0)), 0.9))  # shoulder blade
        ops.append(("add", Ellipsoid((sx * 2.4, -7.6, H + 12.6), (1.1, 1.4, 1.5)), 0.8))  # point of the shoulder
        ops.append(("add", Ellipsoid((sx * 2.25, 6.4, H + 14.6), (1.5, 2.9, 2.9), rot_matrix(18, 0, 0)), 0.9))  # haunch
    ops.append(("add", Ellipsoid((0, -7.0, H + 12.4), (2.3, 2.0, 2.0)), 1.0))  # brisket
    ops.append(("sub", Ellipsoid((0, 3.4, H + 10.6), (4.6, 3.4, 1.6)), 1.2))  # tuck-up of the belly
    # throat: the dewlap and the long throat mane under the lowered neck
    ops.append(("add", Ellipsoid(pts[int(0.24 * len(pts))] - np.array([0, 0, 2.6]), (1.7, 2.4, 2.2)), 1.2))
    # legs (realism pass): jointed limbs in place of straight cones on ball knees. Fore: upper arm
    # back to the elbow against the chest, forearm with its muscle belly forward to a flat knee
    # (carpus), a slim cannon, the fetlock and a sloping pastern; braced forward for the charge.
    # Hind: thigh, the stifle forward under the flank, the gaskin back to a sharp hock with the
    # Achilles tendon behind, a long cannon down to the fetlock.
    hooves, legs = [], []
    for sx in (-1, 1):
        # forelegs gathered back under the chest; hind legs driving off the rock step, extended back
        lead = 0.8 if sx < 0 else -0.6  # one foreleg a little ahead of the other
        fj = [(sx * 2.55, -7.4, H + 12.4), (sx * 2.7, -5.4, H + 9.4), (sx * 2.85, -6.9 + lead, H + 5.4),
              (sx * 2.9, -7.0 + lead, H + 2.1), (sx * 2.95, -7.2 + lead, H + 0.9)]
        hj = [(sx * 2.6, 6.8, H + 14.0), (sx * 2.95, 5.0, H + 10.0), (sx * 2.95, 10.4, H + 7.4),
              (sx * 2.95, 11.4, H + STEP + 2.1), (sx * 2.95, 11.6, H + STEP + 0.9)]
        for J, front in ((fj, True), (hj, False)):
            J = [np.asarray(q, float) for q in J]
            rr = (1.7, 1.15, 0.74, 0.7, 0.64) if front else (2.0, 1.25, 0.78, 0.7, 0.64)
            for a, b, ra, rb in zip(J[:-1], J[1:], rr[:-1], rr[1:]):
                ops.append(("add", Cone(a, b, rh(ra), rh(rb)), 0.35))
            if front:
                ops.append(("add", Ellipsoid(J[0] + (J[1] - J[0]) * 0.45 + np.array([0, -0.3, 0]), (1.25, 1.3, 1.9),
                                             rot_matrix(-25, 0, 0)), 0.6))  # triceps
                ops.append(("add", Sphere(J[1] + np.array([0, 0.55, 0.1]), 0.6), 0.35))  # point of the elbow
                fa = (J[2] - J[1])
                ops.append(("add", Ellipsoid(J[1] + fa * 0.35 + np.array([0, -0.35, 0]), (0.95, 0.95, 1.7),
                                             rot_matrix(math.degrees(math.atan2(fa[1], -fa[2])), 0, 0)), 0.45))  # forearm belly
                ops.append(("add", Ellipsoid(J[2], (0.78, 0.62, 0.75)), 0.25))  # flat knee
            else:
                ops.append(("add", Ellipsoid(J[0] + (J[1] - J[0]) * 0.4 + np.array([0, 0.4, 0]), (1.4, 1.9, 2.4),
                                             rot_matrix(15, 0, 0)), 0.7))  # thigh
                ops.append(("add", Ellipsoid(J[1] + (J[2] - J[1]) * 0.35 + np.array([0, 0.3, 0.2]), (0.95, 1.05, 1.6),
                                             rot_matrix(-55, 0, 0)), 0.45))  # gaskin
                ops.append(("add", Cone(J[1] + (J[2] - J[1]) * 0.35 + np.array([0, 0.85, 0]), J[2] + np.array([0, 0.45, 0.1]),
                                        0.5, 0.36), 0.3))  # Achilles tendon
                ops.append(("add", Sphere(J[2] + np.array([0, 0.42, 0.05]), 0.42), 0.2))  # point of the hock
            ops.append(("add", Ellipsoid(J[3], (0.68, 0.72, 0.62)), 0.2))  # fetlock
            hooves.append((J[4], sx))
            legs.append((J, front))
    # beard (realism pass): a tapering fall of separate locks from the chin, hanging and curling
    # a little forward at the ends, instead of a single drip
    ib = int(0.05 * (len(pts) - 1))
    Rb = frame_at(tang[ib])
    chin = pts[ib] - Rb[:, 2] * 0.75
    rng_b = np.random.default_rng(seed + 7)
    # a flowing tuft: locks packed together under the chin, swept back by the charge and spreading a
    # little toward ragged tips of uneven length; the strand grooves between them are cut later
    beard = []
    for k in range(9):
        x0 = (k - 4) * 0.22
        row = k % 2
        q0 = chin + np.array([x0, 0.3 + 0.35 * row, 0.3])
        ln = 3.4 - 0.25 * abs(k - 4) + rng_b.uniform(-0.4, 0.4)
        q2 = q0 + np.array([x0 * 0.9, 1.8 + 0.3 * row, -ln])  # swept back under the throat
        q1 = q0 + np.array([x0 * 0.3, 0.3, -ln * 0.55])
        ops += bezier_tube_ops(q0, q1, q2, rh(0.62), rh(0.34), n=7, k=0.45)
        beard.append((q0, q1, q2))
    # horns: tapering tubes along a logarithmic spiral, back and outward from the crown
    ih = int(0.12 * (len(pts) - 1))
    crown = pts[ih] + np.array([0, 0.4, 1.8])
    horn_pts = make_horns(ops, crown)
    f = field_from_ops(ops, h, pad=2.2)
    # ---- coat (realism pass): long shaggy hair as grooves that run along the body and down the
    # legs (detailed/spinefur.py; the old world-aligned streaks drew contour rings round the body),
    # longer and deeper on the lower flanks and the throat, short and close below the knees and
    # hocks and on the face; a softer noise breaks it into locks
    lp, lt, lu = chain_samples([(J[:4], (0, -1.0, 0)) for J, _ in legs])
    nb = len(pts)
    allp = np.vstack([pts, lp])
    allt = np.vstack([tang, lt])
    allu = np.vstack([np.tile((0, 0, 1.0), (nb, 1)), lu])
    lz = np.concatenate([np.full(nb, 99.0), lp[:, 2] - H])
    ub = np.concatenate([u, np.full(len(lp), 0.5)])

    def wt(j, ang):
        head = np.where(ub[j] < 0.13, 0.35, 1.0)
        low = np.clip((lz[j] - 4.0) / 5.0, 0.25, 1.0)  # close coat below the knee and hock
        skirt = np.where(j < nb, 0.8 + 0.35 * np.clip(np.abs(ang) / math.pi, 0, 1), 1.0)
        seam = np.where(j < nb, 1.0, np.clip((math.pi - np.abs(ang)) / 0.7, 0, 1))  # fade where the leg angle wraps
        return head * low * skirt * seam
    # body locks hang down and back from the dorsal line (the groove phase runs with the distance
    # along the spine, slanted back as it descends the flank); on the legs the grain runs down the leg
    pitch, amp = config.fdm_pick((1.3, 0.1), (1.1, 0.045))
    band, j, Pb, arc, along, ang, r = spine_coords(f, allp, allt, 0.8, allu)
    n1, n2 = Noise3(0.9, seed), Noise3(0.35, seed + 1)
    lock = along + 0.45 * np.abs(arc)
    phase = 2 * math.pi * np.where(j < nb, lock, arc) / pitch + 1.4 * n1(Pb[:, 0], Pb[:, 1], Pb[:, 2])
    a_ = amp * (0.55 + 0.45 * np.clip(n2(Pb[:, 0], Pb[:, 1], Pb[:, 2]) * 1.6 + 0.3, 0, 1)) * wt(j, ang)
    f.d[band] = (f.d[band] + a_ * np.sin(phase)).astype(np.float32)
    # soften the lock crests a little (a sub-voxel blur over the coat band): where the spine bends at
    # the shoulders the locks crowd together and their crests would otherwise sharpen into fins
    sm = gaussian_filter(f.d, 0.9)
    f.d[band] = sm[band]
    spine_noise(f, config.fdm_pick(0.06, 0.05), 1.4, seed + 3, band_w=0.8)
    # ---- horn annulations (realism pass): close growth rings cut as shallow grooves into the horn,
    # closer together toward the tip, with the bulging ridge left between them (the old added rings
    # stood proud like hoops)
    for hp, radii in horn_pts:
        for i in range(1, len(hp) - 9):  # stop short of the tip, which lies against the neck
            if i > 18 and i % 2:
                continue
            ax = _n(hp[i + 1] - hp[i - 1])
            u_ = _n(np.cross(ax, (1.0, 0, 0)))
            v_ = np.cross(ax, u_)
            sxh = 1 if hp[0][0] > 0 else -1
            out = _n(np.cross(ax, np.array([sxh * 1.0, 0, 0])) * -1.0)
            ang0 = math.atan2(out @ v_, out @ u_)  # the rings ride up over the keel
            ring = [hp[i] + (u_ * math.cos(a) + v_ * math.sin(a)) * (radii[i] * (1.0 + 0.35 * max(0.0, math.cos(a - ang0))) + 0.06)
                    for a in np.linspace(0, 2 * math.pi, 19)]
            for p0, p1 in zip(ring[:-1], ring[1:]):
                f.sub(Cone(p0, p1, config.fdm_pick(0.17, 0.2)), k=0.06)
    # ---- strand grooves down the beard tuft (resin), between and along the locks
    if not config.FDM:
        for q0, q1, q2 in beard[::2]:
            for t0 in (0.15,):
                pa = q0 + (q1 - q0) * 0.4
                pb = q1 + (q2 - q1) * 0.75
                for e in (-1, 1):
                    f.sub(Cone(pa + np.array([e * 0.3, -0.4, 0]), pb + np.array([e * 0.3, -0.25, 0]), 0.09), k=0.03)
    # ---- head: eyes, ears, nostrils
    ie = int(0.09 * (len(pts) - 1))
    Rh = frame_at(tang[ie])
    hx, hy, hz = Rh[:, 0], Rh[:, 1], Rh[:, 2]
    w, hh = profile(u[ie])
    for sx in (-1, 1):
        e = pts[ie] + hx * sx * (w - 0.25) + hz * 0.6
        f.add(Sphere(e, 0.5), k=0.1)
        f.sub(Box(e + hx * sx * 0.45, (0.12, 0.35, 0.08), 0.03, Rh), k=0.01)  # horizontal pupil
        ea = pts[int(0.14 * (len(pts) - 1))] + hx * sx * 2.4 + hz * 0.6
        f.add(Ellipsoid(ea, (1.4, 0.5, 0.45), Rh @ rot_matrix(0, sx * 15, 0)), k=0.2)  # ear swept sideways
        f.sub(Sphere(pts[1] + hx * sx * 0.45 + hz * 0.3 - hy * 0.2, 0.22), k=0.02)  # nostril
    # ---- cloven hooves (realism pass): two wedge-shaped claws with flat soles and a cleft between
    # them, the walls angled forward to blunt tips, and two dewclaws behind the fetlock
    for fe, sx in hooves:
        for side in (-1, 1):
            c = np.array([fe[0] + side * 0.42, fe[1] - 0.35, fe[2] - 0.4])
            f.add(Ellipsoid(c, (0.48, 0.95, 0.62), rot_matrix(-12, 0, side * 6)), k=0.12)
        f.add(Cone(fe + np.array([0, 0.1, 0.3]), fe + np.array([0, -0.1, -0.1]), 0.66, 0.85), k=0.2)  # coronet
        f.sub(Box(np.array([fe[0], fe[1] - 0.9, fe[2] - 0.35]), (0.07, 0.75, 0.6), 0.03), k=0.04)  # cleft
        for side in (-1, 1):
            f.add(Ellipsoid(fe + np.array([side * 0.32, 0.62, 0.75]), (0.2, 0.22, 0.28)), k=0.08)  # dewclaws
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    global TOP
    TOP = float(f.surface_point(pts[int(0.5 * len(pts))], (0, 0, 1), t_max=8.0)[2] - H)
    m_body = f.to_manifold()
    # ---- ledge: stepped slabs, scree, grass tuft
    T = H + 0.1
    gops = []
    rng = np.random.default_rng(seed)
    for (x, y, w_, d_, t_, a) in ((-14.0, 8.0, 6.0, 4.0, 1.2, 20), (13.0, 12.0, 5.0, 3.6, 1.6, -30), (-12.0, -12.0, 4.0, 3.0, 0.8, 50)):
        gops.append(("add", Box((x, y, T + t_ / 2), (w_, d_, t_ / 2 + 0.3), 0.3, rot_matrix(0, 0, a)), 0.1))
    for k in range(8):
        c = np.array([rng.uniform(-18, 18), rng.uniform(-18, 18), T + 0.3])
        if np.hypot(c[0], c[1]) > 21 or np.hypot(c[0], c[1]) < 9:
            continue
        gops.append(("add", Box(c, (0.6, 0.5, 0.4), 0.1, rot_matrix(rng.uniform(0, 30), 0, rng.uniform(0, 90))), 0.05))
    # the rock step the hind legs drive off: a slab of fractured rock with a broken front edge
    ns = Noise3(1.6, seed + 5)
    for (x, y, w_, d_, a) in ((0.0, 12.0, 6.4, 4.2, 4), (-4.6, 15.4, 3.4, 2.4, -18), (4.8, 15.0, 3.0, 2.6, 22)):
        gops.append(("add", Box((x, y, H + STEP / 2), (w_, d_, STEP / 2 + 0.3), 0.45, rot_matrix(0, 0, a)), 0.4))
    for k in range(6):  # fallen chips at the foot of the step
        c = np.array([rng.uniform(-5, 5), rng.uniform(6.6, 7.6), T + 0.25])
        gops.append(("add", Box(c, (0.55, 0.45, 0.35), 0.1, rot_matrix(rng.uniform(0, 30), 0, rng.uniform(0, 90))), 0.05))
    # mountain flowers: cushions of small round blooms on short stems, here and there among the rocks
    for (x, y) in ((-16.0, -4.0), (8.0, -16.0), (17.0, 2.0), (-7.0, 19.0), (-19.0, 6.0)):
        b = np.array([x, y, T])
        gops.append(("add", Ellipsoid(b, (1.3, 1.1, 0.5)), 0.3))  # leafy cushion
        for j in range(5):
            a = 2 * math.pi * j / 5 + rng.uniform(-0.3, 0.3)
            st = b + np.array([0.7 * math.cos(a), 0.7 * math.sin(a), 0.2])
            top = st + np.array([0.25 * math.cos(a), 0.25 * math.sin(a), 1.0 + rng.uniform(0, 0.5)])
            gops.append(("add", Cone(st, top, rh(0.3), rh(0.28)), 0.08))
            gops.append(("add", Sphere(top, config.fdm_pick(0.5, 0.6)), 0.1))  # bloom
            for q in range(5):
                aq = 2 * math.pi * q / 5
                gops.append(("add", Sphere(top + np.array([0.4 * math.cos(aq), 0.4 * math.sin(aq), -0.1]), config.fdm_pick(0.3, 0.42)), 0.08))  # petals
    gc = np.array([12.0, -9.0, T])
    for k in range(7):
        a = 2 * math.pi * k / 7
        gops.append(("add", Cone(gc, gc + np.array([1.2 * math.cos(a), 1.2 * math.sin(a), 2.6]), rh(0.4), rh(0.25)), 0.1))
    gf = field_from_ops(gops, config.vox(0.11), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the back above the base top."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_goat.py",
#  "items": [
#   {"id": "detail:giant_goat", "name": "Giant Goat", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/giant_goat.jpg", "hp": 19, "armor_class": 11, "challenge": 0.5, "stat_block": "Giant Goat (SRD 5.1)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland", "hills", "mountain"],
#     "features": ["beard", "cloven hooves", "shaggy coat", "spiral horns"],
#     "pose": ["head lowered to charge"],
#     "race": ["giant goat"],
#     "role": ["charger"],
#     "weapons": ["ram"]}}
#  ]}
# ///
