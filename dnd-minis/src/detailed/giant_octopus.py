"""Giant Octopus (new monster), Large, 50 mm base: an octopus hauled up on a rocky seabed, its
mantle raised, six arms sprawled across the rocks with their tips curling, and two front arms
reared up and coiling, ready to grapple.

Body: a baggy mantle swelling up and back from the head, sagging to one side under its own weight,
with a fold of skin round the mantle opening; mottled relief and raised papillae (pointed skin
points) over the brow and mantle, with a taller horn papilla over each eye. A broad head with two
bulging eyes on raised turrets, each ringed by skin folds, with a horizontal slit pupil inside a
raised rim under a fleshy brow; a siphon funnel on the left flank. A web of skin joins the arm
roots, its free margin a ridge between each pair of arms.

Arms: eight, each one seamless tapering tube along a Catmull-Rom spline from the arm ring to a fine
tip, with a keel along the outer (aboral) edge. Six lie out across the floor in sweeping curves of
different lengths, their tips lifting and curling into spirals of different tightness; two of them
roll their tips over so the sucker side faces up. The two front arms rise, parted wide so the eyes
show between them, arch and coil in the air. Sucker cups (a raised rim round a hollow) run in two
staggered rows along the inside of every curl, along the turned-over tips, and peek out along the
flanks of the floor arms, shrinking toward the tip (resin; on FDM they are fewer, larger and
shallower).

Base (rocky seabed): sand ripples, a broken shipwreck plank with grain and nail heads, a rock
crusted with barnacles, kelp fronds, a scallop shell, a sunken amphora on its side, coins and pebbles.

Engraved HP 52 (SRD 5.1 Giant Octopus).

Conventions: millimetres, Z up, the octopus faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.imp import _Cyl

META = {"name": "Giant Octopus", "diam": 50.0, "size": "L", "height": 30.0, "color": (168, 120, 116)}
TAGS = {"category": "monster", "race": "giant octopus", "creature_type": "beast", "role": "grappler",
        "weapons": [], "gear": ["shell", "amphora", "coins", "plank", "kelp", "barnacles"], "armor": "none",
        "features": ["tentacles", "suckers", "mantle", "slit pupils", "siphon", "papillae", "web"], "pose": "reared arms"}
HEAD_TOP = None


def catmull(ctrl, per=12):
    c = np.asarray(ctrl, float)
    C = np.vstack([2 * c[0] - c[1], c, 2 * c[-1] - c[-2]])
    out = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1], C[i], C[i + 1], C[i + 2]
        for t in np.linspace(0, 1, per, endpoint=False):
            t2, t3 = t * t, t * t * t
            out.append(0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    out.append(c[-1])
    return np.asarray(out)


def arm_ctrl(a, H, raised, curl_dir, length=1.0, curl=2.0, flip=False):
    """Control points for an arm leaving the ring at azimuth a (radians). curl: radius of the tip
    spiral (mm). flip: the tip rolls over and lies in a flat spiral on the floor, sucker side up."""
    d = np.array([math.cos(a), math.sin(a), 0.0])
    e = np.array([-math.sin(a), math.cos(a), 0.0]) * curl_dir  # sideways sweep
    z = np.array([0, 0, 1.0])
    c0 = np.array([0.0, -0.5, H])
    if raised:
        pts = [c0 + d * 3.2 + z * 6.5, c0 + d * 6.0 + z * 8.0, c0 + d * 8.6 + z * 12.6 + e * 0.6,
               c0 + d * 9.4 + z * 17.8 + e * 1.6, c0 + d * 8.2 + z * 22.0 + e * 2.4]
        # coil: a shrinking spiral turning forward and down over the top
        cc = c0 + d * 6.6 + z * 21.0 + e * 2.6
        for k in range(1, 8):
            th = 0.9 * k
            r = 2.6 * (1 - k / 9.0)
            pts.append(cc + d * r * math.cos(th) + z * r * math.sin(th) + e * 0.25 * k)
        return pts
    L = 13.5 * length
    pts = [c0 + d * 3.4 + z * 4.6, c0 + d * 6.4 + z * 1.6, c0 + d * 9.6 + z * 0.95 + e * 1.0,
           c0 + d * (6.0 + L * 0.55) + z * 0.95 + e * 3.0, c0 + d * (6.0 + L * 0.8) + z * 1.0 + e * 3.6]
    tip0 = pts[-1]
    t_dir = _n(d * 0.6 + e * 0.8)
    if flip:
        # rolled over: a flat spiral on the floor, curling back toward the body
        side = _n(np.cross(z, t_dir)) * curl_dir
        cc = tip0 + t_dir * 0.4 + side * curl
        for k in range(1, 9):
            th = 0.85 * k
            r = curl * (1 - k / 11.0)
            pts.append(cc - side * r * math.cos(th) + t_dir * r * math.sin(th) + z * (0.05 + 0.04 * k))
        return pts
    # tip: lifts and curls into a spiral, sideways and up
    cc = tip0 + t_dir * 0.6 + z * curl
    for k in range(1, 8):
        th = -math.pi / 2 + 0.95 * k
        r = curl * (1 - k / 9.0)
        pts.append(cc + t_dir * r * math.cos(th) + z * r * math.sin(th) + e * 0.12 * k)
    return pts


def build(seed=52):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.12, 0.13))
    rh, rf = config.r_haft, config.r_feature
    ops = []
    # ---- mantle, head, eyes, siphon, arm-root web
    mc = np.array([0.4, 4.4, H + 13.2])
    Rm = rot_matrix(-30, 6, 7)  # swept up and back, leaning and turned a little to its left
    ops += [("add", Ellipsoid(mc, (6.0, 7.4, 8.0), Rm), 0.0),  # baggy mantle
            ("add", Ellipsoid(mc + np.array([0.9, 3.0, -3.8]), (5.4, 4.6, 4.2), rot_matrix(-15, 0, 10)), 2.4),  # sag: the weight slumps back and down
            ("add", Ellipsoid((0, -0.6, H + 7.2), (6.4, 5.6, 4.8)), 2.6),  # broad head
            ("add", Ellipsoid((0, -0.5, H + 4.0), (7.6, 7.2, 2.6)), 2.4)]  # arm-root web
    eyes = []
    for sx in (-1, 1):
        ec = np.array([sx * 3.5, -3.7, H + 11.4])  # raised turrets, high on the head, inside the reared arms
        ops.append(("add", Ellipsoid(ec, (2.1, 2.0, 2.3)), 1.0))  # eye turret
        ops.append(("add", Ellipsoid(ec + (sx * 0.1, -0.2, 1.6), (2.0, 1.4, 0.7), rot_matrix(-10, 0, 0)), 0.6))  # brow
        eyes.append(ec)
    ops.append(("add", Cone((5.4, 1.2, H + 7.0), (7.4, 0.2, H + 6.2), 1.2, 0.9), 0.6))  # siphon
    # ---- arms: the two reared arms parted wide; floor arms of different lengths and curls
    arms = []
    spec = [(-160, True, -1, 1.0, 2.0, False), (-20, True, 1, 1.0, 2.0, False),
            (-172, False, -1, 0.95, 2.3, False), (-8, False, 1, 1.12, 1.6, True), (150, False, 1, 0.82, 1.8, False),
            (30, False, -1, 1.05, 2.4, False), (115, False, -1, 0.9, 1.9, True), (65, False, 1, 0.78, 2.1, False)]
    for a_deg, raised, cd, ln, curl, flip in spec:
        pts = catmull(arm_ctrl(math.radians(a_deg), H, raised, cd, ln, curl, flip), per=10)
        seg = np.linalg.norm(np.diff(pts, axis=0), axis=1)
        s = np.concatenate([[0], np.cumsum(seg)])
        u = s / s[-1]
        r = rh(0.42) + (2.3 - rh(0.42)) * (1 - u) ** 1.15
        for i in range(len(pts) - 1):
            ops.append(("add", Cone(pts[i], pts[i + 1], r[i], r[i + 1]), 0.35 if i > 2 else 1.2))
        arms.append((pts, r, u, flip, raised, math.radians(a_deg)))
    # web margin: a sagging ridge of skin between each pair of neighbouring arms
    order = sorted(range(len(arms)), key=lambda j: arms[j][5])
    for j0, j1 in zip(order, order[1:] + order[:1]):
        p0, p1 = arms[j0][0][5], arms[j1][0][5]
        mid = 0.5 * (p0 + p1)
        mid = mid + (np.array([0, -0.5, mid[2]]) - mid) * 0.3
        for a_, b_ in ((p0, mid), (mid, p1)):
            ops.append(("add", Cone(a_, b_, 0.9, 0.75), 0.9))
    f = field_from_ops(ops, h, pad=2.0)
    # ---- skin: soft wrinkle noise all over, broader mottling relief on the mantle
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 1.0
    n1 = Noise3(1.3, seed)
    n2 = Noise3(2.6, seed + 5)
    mant = np.broadcast_to(np.clip((Z - (H + 7.5)) / 3.0, 0, 1), f.d.shape)[band]
    f.d[band] = (f.d[band] + config.fdm_pick(0.12, 0.16) * np.broadcast_to(n1(X, Y, Z), f.d.shape)[band]
                 + config.fdm_pick(0.16, 0.2) * mant * np.broadcast_to(n2(X, Y, Z), f.d.shape)[band]).astype(np.float32)
    # mantle-edge fold: a ridge of skin round the mantle opening, behind the eyes
    fold = []
    for th in np.linspace(0, 2 * math.pi, 34):
        dv = _n(np.array([math.cos(th), 0.35 + 0.15 * math.sin(th), 0.25 * math.sin(th) - 0.05]))
        p = f.surface_point(np.array([0.0, 1.6, H + 8.6]), dv, t_max=12.0)
        if p is not None:
            fold.append(p - dv * 0.25)
    for a_, b_ in zip(fold[:-1], fold[1:]):
        if np.linalg.norm(b_ - a_) < 2.5:
            f.add(Cone(a_, b_, config.fdm_pick(0.42, 0.55)), k=0.3)
    # papillae: pointed skin points over the brow and mantle
    rng = np.random.default_rng(seed)
    n_pap = config.fdm_pick(70, 40)
    for _ in range(n_pap):
        th, ph = rng.uniform(0, 2 * math.pi), rng.uniform(-0.15, 1.35)
        dv = np.array([math.cos(th) * math.cos(ph), math.sin(th) * math.cos(ph), math.sin(ph)])
        p = f.surface_point(mc, dv, t_max=12.0)
        if p is None or p[2] < H + 7.0:
            continue
        nrm = _n(p - mc)
        rb = rng.uniform(config.fdm_pick(0.4, 0.55), config.fdm_pick(0.6, 0.7))
        f.add(Cone(p - nrm * 0.35, p + nrm * rng.uniform(0.25, 0.5), rb, rb * 0.45), k=0.3)  # low, broad-based points
    for sx, ec in zip((-1, 1), eyes):  # brow papillae, and a taller horn over each eye
        for k in range(5):
            q = ec + np.array([sx * (0.9 - 0.45 * k), 0.4 + 0.25 * k, 2.4])
            p = f.surface_point(q - np.array([0, 0, 2.0]), (0, 0, 1.0), t_max=4.0)
            if p is not None:
                ln = 1.5 if k == 1 else 0.45
                rb = config.fdm_pick(0.6, 0.7) if k == 1 else config.fdm_pick(0.45, 0.55)
                f.add(Cone(p - np.array([0, 0, 0.35]), p + _n(np.array([sx * 0.25, 0.2, 1.0])) * ln,
                           rb, rf(0.14)), k=0.25)
    # eyes: a smooth bulb ringed by skin folds, a raised pupil rim round a horizontal slit pupil
    for sx, ec in zip((-1, 1), eyes):
        o = _n(np.array([sx * 0.75, -0.65, 0.1]))
        uo = _n(np.cross(o, (0, 0, 1.0)))
        vo = np.cross(uo, o)
        for ang in config.fdm_pick((1.05, 1.3), (1.2,)):  # skin folds round the turret
            ring = []
            for th in np.linspace(0, 2 * math.pi, 26):
                dv = _n(o * math.cos(ang) + (uo * math.cos(th) + vo * math.sin(th)) * math.sin(ang))
                p = f.surface_point(ec, dv, t_max=5.0)
                if p is not None:
                    ring.append(p - dv * 0.03)
            for a_, b_ in zip(ring[:-1], ring[1:]):
                f.sub(Cone(a_, b_, config.fdm_pick(0.12, 0.2)), k=0.05)
        p = f.surface_point(ec, o, t_max=4.0)
        if p is not None:
            f.add(Sphere(p - o * 0.6, 1.25), k=0.15)
            q = p + o * 0.55
            Rp = np.stack([np.cross((0, 0, 1.0), o), (0, 0, 1.0), o], 1)
            for th in (np.linspace(0, 2 * math.pi, 14, endpoint=False) if not config.FDM else []):  # pupil rim (resin)
                c_ = q - o * 0.05 + Rp @ np.array([1.0 * math.cos(th), 0.55 * math.sin(th), 0.0])
                f.add(Sphere(c_, config.fdm_pick(0.18, 0.28)), k=0.12)
            f.sub(Box(q, (0.85, config.fdm_pick(0.22, 0.32), 0.3), 0.1, Rp), k=0.05)
    f.sub(Sphere((7.6, 0.1, H + 6.15), config.fdm_pick(0.45, 0.35)), k=0.1)  # siphon opening
    # ---- arm keels along the outer (aboral) edge
    zv = np.array([0, 0, 1.0])
    for pts, r, u, flip, raised, a in arms:
        n = len(pts)
        d0 = np.array([math.cos(a), math.sin(a), 0.0])
        keel = []
        for i in range(3, int(n * 0.75)):
            tg = _n(pts[min(i + 1, n - 1)] - pts[i - 1])
            ab = (-d0 if raised else zv)  # reared arms: the back faces the body; floor arms: up
            ab = ab - tg * (ab @ tg)
            if np.linalg.norm(ab) < 0.3:
                continue
            ab = _n(ab)
            keel.append((pts[i] + ab * r[i] * 0.82, max(rf(0.2), 0.2 * r[i])))
        for (a_, ra), (b_, rb) in zip(keel[:-1], keel[1:]):
            if np.linalg.norm(b_ - a_) < 1.5:
                f.add(Cone(a_, b_, ra, rb), k=0.2)
    # ---- sucker cups
    def cup(c, nrm, cr, depth=0.75):
        f.add(Sphere(c, cr), k=0.12)
        f.sub(Sphere(c + nrm * cr * depth, cr * config.fdm_pick(0.6, 0.45)), k=0.05)

    for pts, r, u, flip, raised, a in arms:
        n = len(pts)
        step = config.fdm_pick(3, 5)
        tip_start = n - 8 if flip else n
        for i in range(4, n - 3, step):
            tg = _n(pts[i + 1] - pts[i - 1])
            if i >= tip_start - 2:  # rolled-over tip: the suckers face up
                inward = zv - tg * (zv @ tg)
            else:
                acc = pts[i + 1] - 2 * pts[i] + pts[i - 1]
                inward = acc - tg * (acc @ tg)
            if np.linalg.norm(inward) < 1e-4:
                continue
            inward = _n(inward)
            if inward[2] < -0.7 and pts[i][2] < H + 2.0:
                continue  # facing the floor: hidden
            side = np.cross(tg, inward)
            for row, off in ((0, -0.42), (1, 0.42)):
                if (i // step + row) % 2 and not config.FDM:
                    continue
                cr = max(config.fdm_pick(0.3, 0.5), 0.36 * r[i])
                cup(pts[i] + (inward * 0.86 + side * off * 0.9) * r[i], inward, cr)
        if raised or config.FDM:
            continue
        # floor arms (resin): the outer sucker of each row peeks out along both flanks
        for i in range(6, tip_start - 6, config.fdm_pick(3, 5)):
            if pts[i][2] > H + 2.0:
                continue
            tg = _n(pts[i + 1] - pts[i - 1])
            sd = _n(np.cross(tg, zv))
            for sgn in (-1, 1):
                if (i // 3 + (sgn > 0)) % 2 and not config.FDM:
                    continue
                dv = _n(-zv * 0.45 + sd * sgn)
                cr = max(config.fdm_pick(0.3, 0.5), 0.3 * r[i])
                cup(pts[i] + dv * r[i] * 0.85, dv, cr, depth=0.95)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(mc, (0, 0, 1), t_max=14.0)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- seabed: sand ripples, plank, barnacled rock, kelp, scallop shell, amphora, coins, pebbles
    T = H + 0.1
    gops = []
    # sand ripples: low parallel crests across the open floor in front
    for k in range(5):
        y0 = -9.5 - 1.6 * k
        prev = None
        for x in np.linspace(-6.0, 12.0 - 1.5 * k, 10):
            q = np.array([x, y0 + 0.5 * math.sin(x * 0.45 + k), H - 0.12])
            if prev is not None:
                gops.append(("add", Cone(prev, q, config.fdm_pick(0.38, 0.5)), 0.2))
            prev = q
    # a broken shipwreck plank: grain grooves, nail heads, a splintered end
    pc = np.array([-4.0, -19.2, T + 0.35])
    Rp = rot_matrix(0, 4, 8)
    gops.append(("add", Box(pc, (5.0, 1.25, config.fdm_pick(0.45, 0.55)), 0.15, Rp), 0.1))
    for k in ((-0.6, 0.0, 0.6) if not config.FDM else ()):  # grain (resin)
        a_ = pc + Rp @ np.array([-4.8, k, 0.45])
        b_ = pc + Rp @ np.array([4.6, k + 0.15, 0.45])
        gops.append(("sub", Cone(a_, b_, config.fdm_pick(0.07, 0.15)), 0.02))
    for x in (-3.8, 3.2):
        gops.append(("add", Sphere(pc + Rp @ np.array([x, 0.0, 0.5]), config.fdm_pick(0.3, 0.4)), 0.05))
    for j, y in enumerate((-0.9, -0.3, 0.3, 0.9)):  # splinters at the broken end
        a_ = pc + Rp @ np.array([4.8, y, 0.0])
        gops.append(("add", Cone(a_, a_ + Rp @ np.array([0.8 + 0.5 * (j % 2), 0.1 * y, 0.0]),
                                 config.fdm_pick(0.3, 0.5), rf(0.15)), 0.05))
    # a rock crusted with barnacles (cones with a hollow at the top)
    rc = np.array([-15.0, -12.5, H + 0.6])
    gops.append(("add", Displace(Ellipsoid(rc, (3.0, 2.4, 1.9), rot_matrix(0, 0, 25)), lambda X, Y, Z, nz=Noise3(1.4, seed + 9): 0.3 * nz(X, Y, Z), 0.3), 0.3))
    for k in range(9):
        th = 2 * math.pi * k / 9 + 0.3
        ph = 0.3 + 0.5 * (k % 3) / 2
        dv = np.array([math.cos(th) * math.cos(ph) * 3.0, math.sin(th) * math.cos(ph) * 2.4, math.sin(ph) * 1.9])
        q = rc + dv * 0.95
        nn = _n(dv)
        br = config.fdm_pick(0.55, 0.7)
        gops.append(("add", Cone(q - nn * 0.3, q + nn * 0.75, br, br * 0.6), 0.1))
        gops.append(("sub", Sphere(q + nn * 0.95, br * 0.35), 0.05))  # shallow opening
    # kelp: fronds rising from behind the rock and at the front right, as thick wavy blades
    for (kx, ky, yaw, ht) in [(-17.0, -10.0, 30, 7.5), (-13.0, -15.0, -20, 6.0), (15.0, -15.0, 40, 6.5)]:
        for j, (tilt, roll, hf) in enumerate(((10, 0, 1.0), (-22, 35, 0.75), (18, -40, 0.6))):
            Rk = rot_matrix(tilt, roll * 0.3, yaw + 60 * j)
            L = ht * hf
            c_ = np.array([kx, ky, H]) + Rk @ np.array([0, 0, L / 2])
            gops.append(("add", Ellipsoid(c_, (0.95, config.fdm_pick(0.46, 0.58), L / 2), Rk), 0.25))  # blade
            gops.append(("add", Cone(np.array([kx, ky, H - 0.2]), c_, config.fdm_pick(0.45, 0.55)), 0.2))  # stipe
            if config.FDM:
                gops.append(("add", Sphere(c_ + Rk @ np.array([0, 0, L / 2 - 0.6]), 0.62), 0.3))  # blunt rounded tip
    sc = np.array([-15.0, 12.0, T + 0.5])
    Rs = rot_matrix(-10, 0, 30)
    gops.append(("add", Ellipsoid(sc, (3.0, 2.6, 1.05), Rs), 0.0))
    n_rib = config.fdm_pick(7, 5)
    for k in range(n_rib):  # radial ribs as grooves
        a = math.radians(-66 + k * 132.0 / (n_rib - 1))
        q0 = sc + Rs @ np.array([0, 2.2, 0.75])
        q1 = sc + Rs @ np.array([2.9 * math.sin(a), 2.2 - 3.2 * math.cos(a), 0.65])
        gops.append(("sub", Cone(q0, q1, config.fdm_pick(0.14, 0.24)), 0.03))
    gops.append(("add", Box(sc + Rs @ np.array([0, 2.5, 0.1]), (1.3, 0.5, 0.45), 0.2, Rs), 0.2))  # hinge ears
    ac = np.array([15.6, 11.0, T + 1.6])  # amphora on its side
    aa = _n((0.3, -1.0, 0.05))
    gops.append(("add", Ellipsoid(ac, (1.7, 3.4, 1.7), np.stack([np.cross(aa, (0, 0, 1.0)), aa, (0, 0, 1.0)], 1)), 0.0))
    gops.append(("add", Cone(ac + aa * 3.0, ac + aa * 4.8, 0.85, 0.75), 0.4))  # neck
    gops.append(("add", Cone(ac + aa * 4.6, ac + aa * 5.1, config.fdm_pick(1.05, 1.2)), 0.1))  # lip
    gops.append(("sub", Cone(ac + aa * 4.0, ac + aa * 5.3, config.fdm_pick(0.45, 0.3)), 0.05))  # mouth
    gops.append(("add", Cone(ac - aa * 3.0, ac - aa * 4.0, 0.7, 0.3), 0.3))  # toe
    ct = config.fdm_pick(0.3, 0.5)
    for (x, y) in ((17.0, 4.0), (15.6, 3.0), (-17.5, -6.0), (-2.0, 19.5), (5.0, -16.5)):
        gops.append(("add", _Cyl(np.array([x, y, T + ct]), np.array([0, 0, 1.0]), 0.95, ct, 0.06), 0.03))
    for (x, y, r) in [(-6.0, 19.0, 1.0), (8.0, 19.5, 0.8), (19.0, -10.0, 0.9), (-19.0, 4.0, 0.7)]:
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = field_from_ops(gops, config.vox(0.1), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the mantle above the base top (the reared arms excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_octopus.py",
#  "items": [
#   {"id": "detail:giant_octopus", "name": "Giant Octopus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/giant_octopus.jpg", "hp": 52, "armor_class": 11, "challenge": 1.0, "stat_block": "Giant Octopus (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["water"],
#     "features": ["mantle", "papillae", "siphon", "slit pupils", "suckers", "tentacles", "web"],
#     "gear": ["amphora", "barnacles", "coins", "kelp", "plank", "shell"],
#     "pose": ["reared arms"],
#     "race": ["giant octopus"],
#     "role": ["grappler"]}}
#  ]}
# ///
