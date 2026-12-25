"""Cockatrice, Small, 25 mm base: a rooster-serpent hissing over a victim it has turned to stone.

A plump bird body stands on two scaly legs, breast out and tilted nose-up. Its plumage is laid as
overlapping, shingled contour feathers: broad rounded teardrops lying flat on the breast and flanks,
smaller ones on the thighs, and long narrow lanceolate hackles streaming down the neck. The neck rises
in an S to a small head with a short, deep, hooked rooster beak (gaping lower mandible, tongue,
nostrils), a serrated blade comb, two pendulous wattles, earlobes, and round eyes under a brow ridge.
Two leathery wings are raised and half-spread: a feathered arm (humerus, forearm, wrist, rows of covert
feathers along the leading edge), a hooked thumb claw and four finger bones tapering to points, with
billowed membranes and a scalloped trailing edge. From the rump laterally flattened sickle feathers
and shorter coverts arch back over a long serpent tail that tapers smoothly to the ground and curls
round the figure's left side, covered in overlapping scales with a low dorsal ridge, ending in a
leaf-shaped barb. Each leg has scutate scales down the front of the tarsus, a backward-curving spur,
and jointed toes (three forward, one hind) with knuckle pads and curved claws. On an earth base: a rat
petrified mid-flight (cracked, a chip missing from its ear), a hatched eggshell with a jagged rim and
shell fragments, and pebbles.

Conventions: millimetres, Z up, the cockatrice faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, frame, rot_matrix
from detailed.canine import FlatCone, _tip
from detailed.kobold import catmull
from detailed.membrane import bezier, membrane_ops, polyline
from detailed.undead import Tube

META = {"name": "Cockatrice", "diam": 25.0, "size": "S", "height": 22.0, "color": (176, 150, 104)}
TAGS = {"category": "monster", "race": "cockatrice", "creature_type": "monstrosity", "role": "monster", "weapons": [],
        "gear": ["petrified rat", "eggshell", "pebbles"], "armor": "none", "features": ["beak", "tail", "wings",
        "claws", "feathers", "scales"], "pose": "hissing"}


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _rf(r):
    return config.r_feature(r)


def _grad(f, p):
    """Unit outward normal of the field at p (central differences)."""
    p = np.asarray(p, float)
    o = np.eye(3) * f.h
    g = np.array([f.sample([p + o[k]])[0] - f.sample([p - o[k]])[0] for k in range(3)])
    return _n(g) if np.linalg.norm(g) > 1e-9 else np.array([0, -1.0, 0])


def _bump(u, c, w):
    return math.exp(-((u - c) / w) ** 2)


def _seam(ops, pts, rfun, k=0.06):
    """Seamless tube (one Tube primitive) along pts with radius rfun(u), u the normalised arc length."""
    pts = np.asarray(pts, float)
    L = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))]
    u = L / L[-1]
    ops.add(Tube(pts, [float(rfun(x)) for x in u]), k)


def _tube(ops, pts, r0, r1, k=0.06):
    n = len(pts)
    for i in range(n - 1):
        ra = r0 + (r1 - r0) * i / (n - 1)
        rb = r0 + (r1 - r0) * (i + 1) / (n - 1)
        ops.add(Cone(pts[i], pts[i + 1], ra, rb), k)


T_PLATE = None  # thickness of a feather / scale plate, set in build()


def _plate(ops, p, nrm, flow, length, w_root, w_tip, lift=0.18, k=0.03, rr=0.45, sink=0.12):
    """A flat feather or scale lying on the surface at p: root tucked in, the free end lifted along
    flow so it overlaps the row below (shingled)."""
    flow = flow - nrm * np.dot(flow, nrm)
    if np.linalg.norm(flow) < 1e-3:
        return
    flow = _n(flow)
    side = np.cross(nrm, flow)
    a = p - flow * length * 0.3 - nrm * sink
    b = p + flow * length * 0.7 + nrm * lift
    ops.add(FlatCone(a, b, _rf(w_root), _rf(w_tip), T_PLATE, side=side, rr=rr * T_PLATE), k)


def _blade(ops, path, widths, t, normal, k=0.04):
    """A flat blade (sickle feather, comb, barb) along path in the plane perpendicular to `normal`."""
    for i in range(len(path) - 1):
        seg = path[i + 1] - path[i]
        side = np.cross(normal, seg)
        if np.linalg.norm(side) < 1e-6:
            continue
        ops.add(FlatCone(path[i], path[i + 1], widths[i], widths[i + 1], t, side=side, rr=0.4 * t), k)


def _wing(sx, H):
    """One raised, half-spread wing (sx = +1 left, -1 right): arm bones, thumb claw, four tapering
    fingers, billowed scalloped membranes. Returns (ops, arm polyline, membrane normal)."""
    rh = config.r_haft
    z = lambda x, y, zz: np.array([sx * x, y, H + zz])  # noqa: E731
    sh, el, wr = z(2.3, 0.2, 11.6), z(4.6, 1.9, 14.4), z(6.8, 0.4, 17.4)
    tips = [z(9.2, -2.2, 20.6), z(11.2, -0.2, 18.8), z(11.4, 2.6, 15.9), z(9.6, 4.9, 13.0)]
    bulge = np.array([0.0, 0.5, -0.15])
    digits = [bezier(wr, (wr + tp) / 2 + bulge * (0.5 + 0.2 * i), tp) for i, tp in enumerate(tips)]
    t_mem = config.fdm_pick(0.8, 1.1)
    hint = (0, 1.0, -0.3)
    # realism pass: humerus and forearm are one seamless bone (a muscled upper arm wasting into a slim
    # forearm, swelling into the elbow and wrist) instead of cones joined by ball spheres; thumb claw and
    # fingers are seamless tapering bones with only a faint swelling at the first joint
    bo = OpList()
    arm_pts = catmull([sh, 0.5 * (sh + el) + np.array([0, 0, 0.2]), el, 0.5 * (el + wr) + np.array([0, 0.1, 0.12]), wr], 6)
    r_el, r_wr = rh(0.5), rh(0.46)

    def arm_r(u):
        base = 0.95 + (r_el - 0.95) * (u / 0.5) if u < 0.5 else r_el + (r_wr - r_el) * ((u - 0.5) / 0.5)
        return base + 0.12 * _bump(u, 0.5, 0.07) + 0.12 * _bump(u, 1.0, 0.06) + 0.08 * _bump(u, 0.62, 0.08)
    _seam(bo, arm_pts, arm_r, 0.3)
    tq = catmull([wr, wr + np.array([sx * 0.2, -0.95, 0.7]), wr + np.array([sx * 0.3, -1.45, 0.9]),
                  wr + np.array([sx * 0.35, -1.75, 0.5])], 5)
    _seam(bo, tq, lambda u: 0.42 + (_tip(0.1) - 0.42) * u ** 1.2, 0.08)
    for i, dg in enumerate(digits):
        us = np.linspace(0, 1.06, 25)
        pts = [dg(u) for u in us]
        r0 = 0.44 - 0.03 * i
        _seam(bo, pts, lambda u, r0=r0: max(_tip(0.1), _rf(r0 * (1 - 0.55 * u ** 1.1)) * (1 - 0.6 * max(u - 0.85, 0) / 0.15)
                                          + 0.05 * _bump(u, 0.42, 0.05)), 0.05)
    ops = list(bo.ops)
    ops += membrane_ops(polyline([sh, wr]), polyline([sh, el, wr]), t_mem, nu=6, nv=3, sag=0.25, hint=hint, closed=True)
    for a in range(3):
        ops += membrane_ops(digits[a], digits[a + 1], t_mem, nu=9, nv=5, scallop=0.26, sag=0.75, hint=hint)
    flank = z(2.2, 2.6, 10.2)
    ops += membrane_ops(polyline([sh, el, wr, tips[3]]), polyline([sh, flank, z(2.0, 4.6, 9.0)]), t_mem,
                        nu=10, nv=5, scallop=0.2, sag=0.8, hint=hint)
    nrm = _n(np.cross(el - sh, tips[3] - sh))
    if nrm @ np.array(hint) < 0:
        nrm = -nrm
    return ops, (sh, el, wr), nrm, tips


def _wing_coverts(sx, arm, nrm, tips):
    """Rows of covert feathers on both faces of the arm, lying back over the membrane root."""
    sh, el, wr = arm
    ops = OpList()
    trail = _n(tips[3] - wr)
    for row, (off, L) in enumerate(((0.3, 1.6),)):
        for t in np.linspace(0.08, 0.95, 13):
            p = (sh + (el - sh) * t * 2) if t < 0.5 else (el + (wr - el) * (t - 0.5) * 2)
            flow = _n(trail * 0.8 + np.array([0, 0, -0.6]) * 0.3)
            for face in (1, -1):
                q = p + flow * off + nrm * face * 0.35
                _plate(ops, q, nrm * face, flow, L * (1.0 - 0.25 * t), 0.42, 0.7, lift=0.03, rr=0.25, sink=0.2)
    return ops.ops


def _leg(ops, sx, H):
    """Feathered thigh, scaly tarsus, a curved backward spur, three jointed forward toes and a hind toe."""
    rh = config.r_haft
    hip = np.array([sx * 1.7, 1.2, H + 7.4])
    hock = np.array([sx * 2.0, 1.9, H + 3.7])
    ankle = np.array([sx * 2.15, 0.9, H + 0.75])
    ops.add(Ellipsoid(0.5 * (hip + hock) + np.array([sx * 0.2, -0.3, 0.4]), (1.45, 1.6, 2.1),
                      rot_matrix(-25, sx * 8, 0)), 0.5)                                             # drumstick
    # realism pass: hock to ankle is one seamless tarsus, slightly flattened toward the toes, with the joints
    # as soft swellings instead of ball spheres
    tp = catmull([hip + (hock - hip) * 0.55, hock, hock + (ankle - hock) * 0.5, ankle], 5)
    _seam(ops, tp, lambda u: rh(0.78 - 0.18 * u) + 0.1 * _bump(u, 0.33, 0.1) + 0.06 * _bump(u, 1.0, 0.08), 0.18)
    # spur: from the back of the tarsus, curving back, up and in
    s0 = hock + (ankle - hock) * 0.6 + np.array([0, 0.35, 0])
    s1 = s0 + np.array([-sx * 0.1, 0.7, -0.05])
    s2 = s1 + np.array([-sx * 0.15, 0.45, 0.45])
    ops.add(Cone(s0, s1, _rf(0.38), _rf(0.3)), 0.06)
    ops.add(Cone(s1, s2, _rf(0.3), _tip(0.08)), 0.02)
    dz = np.array([0, 0, 1.0])
    toes = []
    for a, nseg in ((-32, 2), (0, 3), (32, 2)):
        ang = math.radians(a * sx - 90 + sx * 6)
        d = np.array([math.cos(ang), math.sin(ang), 0.0])
        lens = [0.95, 0.85, 0.75][:nseg] if nseg == 3 else [1.15, 1.05]
        pts = [ankle]
        for i, L in enumerate(lens):
            pts.append(pts[-1] + d * L - dz * (0.35 if i == 0 else 0.06))
        toes.append((d, pts))
    d = _n(np.array([sx * 0.25, 1.0, 0.0]))
    toes.append((d, [ankle, ankle + d * 0.9 - dz * 0.45]))
    for d, pts in toes:
        # each toe one seamless tube, tapering, swelling slightly at each joint, curving into its claw
        tip = pts[-1]
        c1 = tip + d * 0.45 + dz * 0.04
        c2 = c1 + d * 0.32 - dz * 0.34
        line = catmull(list(pts) + [c1, c2], 5)
        L = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))]
        u_j = [float(np.linalg.norm(p - pts[0])) / L[-1] for p in pts[1:-1]]
        u_c = (L[-1] - np.linalg.norm(c2 - c1) - np.linalg.norm(c1 - tip)) / L[-1]

        def toe_r(u, u_j=u_j, u_c=u_c):
            if u <= u_c:
                r = rh(0.52 - 0.08 * u / u_c) + sum(0.06 * _bump(u, uj, 0.05) for uj in u_j)
            else:
                r = rh(0.42) + (_tip(0.1) - rh(0.42)) * ((u - u_c) / (1 - u_c)) ** 0.9
            return r
        _seam(ops, line, toe_r, 0.06)
        for p in pts[1:]:
            ops.add(Ellipsoid(p - dz * 0.22, (0.4, 0.45, 0.26)), 0.1)                               # digital pad
    return hip, hock, ankle


def _rat(ops, sub_ops, c, yaw, rng):
    """A rat turned to stone mid-flight: body, head, ears, legs, tail, with cracks and a chipped ear."""
    R = rot_matrix(0, 0, yaw)
    w = lambda x, y, zz: c + R @ np.array([x, y, zz])  # noqa: E731
    ops.add(Ellipsoid(w(0, 0.4, 1.25), (1.2, 2.0, 1.15), R @ rot_matrix(8, 0, 0)), 0.0)
    ops.add(Ellipsoid(w(0, -1.9, 1.6), (0.85, 1.15, 0.8), R @ rot_matrix(-15, 0, 0)), 0.45)
    ops.add(Cone(w(0, -2.6, 1.55), w(0, -3.3, 1.3), 0.5, _rf(0.3)), 0.2)
    for sx in (-1, 1):
        ops.add(Ellipsoid(w(sx * 0.6, -1.6, 2.4), (0.55, config.fdm_pick(0.3, 0.5), 0.55), R @ rot_matrix(0, sx * 25, 0)), 0.1)
        ops.add(Sphere(w(sx * 0.42, -2.45, 1.85), _rf(0.2)), 0.04)
        for y0, y1, z1 in ((-1.0, -1.9, 0.25), (1.4, 2.1, 0.25)):
            a, b = w(sx * 0.8, y0, 0.9), w(sx * 1.2, y1, z1)
            ops.add(Cone(a, b, config.r_haft(0.4), config.r_haft(0.34)), 0.1)
    tail = catmull([w(0, 2.3, 1.0), w(0.4, 3.4, 0.45), w(1.6, 4.0, 0.35), w(2.4, 3.2, 0.35)], 4)
    _tube(ops, tail, config.r_haft(0.45), config.r_haft(0.34), 0.05)
    # a chip broken off the right ear and a crack running over the back
    sub_ops.sub(Sphere(w(-0.95, -1.55, 2.85), 0.42), 0.04)
    crack = [w(-1.1, -0.3, 1.6), w(-0.4, 0.4, 2.3), w(0.3, 0.9, 2.35), w(1.1, 1.6, 1.6)]
    for p0, p1 in zip(crack[:-1], crack[1:]):
        sub_ops.sub(Cone(p0, p1, config.fdm_pick(0.14, 0.26)), 0.03)


def build(seed=91):
    global T_PLATE
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.1, 0.105))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 23.5), h)
    n2 = Noise3(1.6, seed + 2)
    T_PLATE = config.fdm_pick(0.7, 1.0)
    S = config.fdm_pick(1.0, 1.2)                         # feather / scale size factor
    down = np.array([0, 0, -1.0])
    back = np.array([0, 1.0, 0])

    # --------------------------------------------------------------- body, breast, neck, head
    body_c = np.array([0.0, 1.2, H + 9.2])
    breast = np.array([0.0, -1.4, H + 10.0])
    neck = catmull([np.array(p) + (0, 0, H) for p in
                    ((0, -1.5, 11.0), (0, -2.6, 13.3), (0, -2.3, 15.4), (0, -2.9, 17.0))], 4)
    hc = np.array([0.0, -3.7, H + 17.6])
    hdir = _n(np.array([0.0, -1.0, -0.15]))
    hu = _n(np.array([0, 0, 1.0]) - hdir * hdir[2])
    hs = np.cross(hu, hdir)
    Rh = np.stack([hs, hdir, hu], 1)

    ops = OpList()
    ops.add(Ellipsoid(body_c, (3.0, 4.3, 3.2), rot_matrix(-18, 0, 0)), 0.0)
    ops.add(Ellipsoid(breast, (2.7, 2.3, 2.9), rot_matrix(-10, 0, 0)), 0.8)
    ops.add(Ellipsoid(body_c + (0, 3.4, -0.6), (2.0, 1.8, 1.9)), 0.8)                             # rump
    _tube(ops, neck, 2.0, 1.25, 0.6)
    ops.add(Ellipsoid(hc, (1.5, 1.75, 1.45), Rh), 0.45)
    leg_info = [_leg(ops, sx, H) for sx in (-1, 1)]
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- serpent tail curling round the left side
    tail_pts = [np.array(p) + (0, 0, H) for p in
                ((0, 4.6, 7.6), (0.3, 6.6, 4.6), (1.4, 8.0, 1.6), (4.0, 8.2, 0.95), (6.8, 6.5, 0.95),
                 (8.4, 3.4, 1.0), (8.4, 0.0, 1.1), (7.6, -3.0, 1.5), (6.4, -4.8, 3.0), (6.9, -5.6, 4.8))]
    tail = catmull(tail_pts, 6)
    n_t = len(tail)
    rad = [1.7 - 1.2 * (i / (n_t - 1)) ** 0.85 for i in range(n_t)]
    rad = [max(r, config.r_haft(0.5)) for r in rad]
    ops = OpList()
    ops.add(Tube(np.asarray(tail, float), rad), 0.12)   # realism pass: one seamless trunk
    # leaf-shaped barb at the tip, flattened side to side
    tip, tdir = tail[-1], _n(tail[-1] - tail[-3])
    tu, tv, _ = frame(tdir)
    tb = config.fdm_pick(0.7, 1.05)
    _blade(ops, [tip - tdir * 0.3, tip + tdir * 0.6, tip + tdir * 1.4, tip + tdir * 2.1],
           [rad[-1], 0.95, 0.55, _tip(0.1)], tb, tu, k=0.08)
    f.apply_ops(ops.ops)

    # overlapping scales, rooted toward the body and lapping toward the tip, and a low dorsal ridge
    ops = OpList()
    ridge = []
    for i in range(2, n_t - 3):
        ax = _n(tail[i + 1] - tail[i - 1])
        u, v, _ = frame(ax)
        w = max(0.4 * rad[i], 0.3 * S)
        m = max(6, int(round(2 * math.pi * rad[i] / (1.55 * w))))
        for j in range(m):
            a = 2 * math.pi * (j + 0.5 * (i % 2)) / m
            d = _n(u * math.cos(a) + v * math.sin(a))
            p = f.surface_point(tail[i], d, rad[i] + 1.0)
            if p is None or p[2] < H + 0.45:
                continue
            _plate(ops, p, d, ax, 2.0 * w + 0.3, 0.55 * w, 0.95 * w, lift=0.045 * S)
        up = _n(np.array([0, 0, 1.0]) - ax * ax[2])
        p = f.surface_point(tail[i], up, rad[i] + 1.0)
        if p is not None:
            ridge.append((p, up, rad[i]))
    f.apply_ops(ops.ops)
    ops = OpList()
    tr = config.fdm_pick(0.7, 1.05)
    for (p0, u0, r0), (p1, u1, r1) in zip(ridge[:-1], ridge[1:]):
        if np.linalg.norm(p1 - p0) > 1.5:
            continue
        ops.add(FlatCone(p0, p1, 0.2 + 0.3 * r0, 0.2 + 0.3 * r1, tr, side=u0, rr=0.35 * tr), 0.06)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- tarsus scutes (front half), toe scutes
    if not config.FDM:
        ops = OpList()
        for hip, hock, ankle in leg_info:
            ax = _n(ankle - hock)
            fwd = _n(np.array([0, -1.0, 0]) - ax * ax[1])
            sd = np.cross(ax, fwd)
            for t in np.linspace(0.12, 0.9, 8):
                o = hock + (ankle - hock) * t
                ring = [p for p in (f.surface_point(o, _n(fwd * math.cos(a) + sd * math.sin(a)), 2.0)
                                    for a in np.linspace(-1.35, 1.35, 9)) if p is not None]
                for p0, p1 in zip(ring[:-1], ring[1:]):
                    ops.sub(Cone(p0 - ax * 0.12, p1 - ax * 0.12, 0.11), 0.03)
            for s in (-1, 1):                                                       # seam between scute rows
                a0 = f.surface_point(hock + (ankle - hock) * 0.1, _n(fwd * 0.2 + sd * s), 2.0)
                a1 = f.surface_point(hock + (ankle - hock) * 0.92, _n(fwd * 0.2 + sd * s), 2.0)
                if a0 is not None and a1 is not None:
                    ops.sub(Cone(a0, a1, 0.1), 0.03)
        f.apply_ops(ops.ops)

    # --------------------------------------------------------------- shingled body, thigh and neck feathers
    ops = OpList()
    for zi, z in enumerate(np.arange(H + 6.0, H + 12.6, 0.72 * S)):
        o = np.array([0.0, 0.9, z])
        for j in range(26):
            a = 2 * math.pi * (j + 0.5 * (zi % 2)) / 26 + rng.uniform(-0.05, 0.05)
            d = np.array([math.sin(a), -math.cos(a), 0.0])
            p = f.surface_point(o, d, 6.0)
            if p is None:
                continue
            nrm = _grad(f, p)
            flow = _n(down * 0.85 + back * 0.4 + rng.normal(0, 0.06, 3))
            sc = rng.uniform(0.9, 1.1) * S
            _plate(ops, p, nrm, flow, 1.35 * sc, 0.35 * sc, 0.92 * sc, lift=0.04, rr=0.22, sink=0.3)   # realism: broad, flat contour feather
    for hip, hock, ankle in leg_info:                                              # thigh "trousers"
        c = 0.5 * (hip + hock) + np.array([np.sign(hip[0]) * 0.2, -0.3, 0.4])
        for zi, z in enumerate(np.arange(hock[2] + 0.9, hip[2] + 0.3, 0.8 * S)):
            for j in range(10):
                a = 2 * math.pi * (j + 0.5 * (zi % 2)) / 10
                d = np.array([math.sin(a), -math.cos(a), 0.0])
                p = f.surface_point(np.array([c[0], c[1], z]), d, 3.5)
                if p is None:
                    continue
                _plate(ops, p, _grad(f, p), down + back * 0.15, 1.3 * S, 0.32 * S, 0.8 * S, lift=0.03, rr=0.22, sink=0.3)
    f.apply_ops(ops.ops)
    # hackles: long narrow pointed feathers streaming down the neck onto the shoulders
    ops = OpList()
    for i in range(1, len(neck) - 2):
        ax = _n(neck[i + 1] - neck[max(i - 1, 0)])
        u, v, _ = frame(ax)
        for j in range(13):
            a = 2 * math.pi * (j + 0.5 * (i % 2)) / 13
            d = _n(u * math.cos(a) + v * math.sin(a))
            if np.dot(d, np.array([0, -1.0, 0])) > 0.6 and i > len(neck) - 6:
                continue                                                           # bare throat under the head
            p = f.surface_point(neck[i], d, 3.5)
            if p is None:
                continue
            flow = _n(-ax + back * 0.3 + down * 0.2)
            L = rng.uniform(1.8, 2.2) * S
            nrm = _grad(f, p)
            fl = _n(flow - nrm * (flow @ nrm))
            side = np.cross(nrm, fl)
            a0 = p - fl * L * 0.25 - nrm * 0.25
            a1 = p + fl * L * 0.45 + nrm * 0.0
            a2 = p + fl * L * 0.8 + nrm * 0.1
            ops.add(FlatCone(a0, a1, _rf(0.28 * S), _rf(0.44 * S), T_PLATE, side=side, rr=0.25 * T_PLATE), 0.03)
            ops.add(FlatCone(a1, a2, _rf(0.44 * S), _rf(0.15), T_PLATE, side=side, rr=0.25 * T_PLATE), 0.02)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- sickle feathers and tail coverts over the tail root
    ops = OpList()
    root = body_c + np.array([0, 3.8, 0.6])
    tf = config.fdm_pick(0.7, 1.05)
    sick = ((-1.4, 3.6, 4.8, 0.85), (-0.5, 4.6, 5.6, 0.95), (0.5, 4.4, 5.0, 0.9), (1.4, 3.8, 3.9, 0.8),
            (-0.9, 3.0, 2.6, 0.7), (0.9, 3.2, 2.4, 0.7), (0.0, 2.6, 1.6, 0.65))
    for ax_, ay, az, wmax in sick:
        top = root + np.array([ax_, ay * 0.55, az])
        end = root + np.array([ax_ * 1.3, ay, az * 0.3])
        path = catmull([root - np.array([0, 0.8, 0]), top, end], 8)
        n = len(path)
        ws = [_rf(wmax * math.sin(math.pi * min(1.0, 0.18 + 0.82 * i / (n - 1)) ** 0.9)) if i < n - 1 else _rf(0.15)
              for i in range(n)]
        nrm = _n(np.array([1.0, 0, 0]) + np.array([0, 0, 0.0]) * ax_)
        _blade(ops, path, ws, tf, nrm, k=0.03)
    # saddle feathers draping from the back over the tail root
    for j, x in enumerate(np.linspace(-1.8, 1.8, 7)):
        p0 = body_c + np.array([x, 2.2, 2.4 - 0.15 * abs(x)])
        p = f.surface_point(body_c + np.array([x * 0.5, 1.5, 0]), _n(p0 - body_c - np.array([x * 0.5, 1.5, 0])), 6.0)
        if p is not None:
            nrm = _grad(f, p)
            ff = _n(back * 0.8 + down * 0.6 + np.array([x * 0.15, 0, 0]))
            fl = _n(ff - nrm * (ff @ nrm))
            side = np.cross(nrm, fl)
            ops.add(FlatCone(p - nrm * 0.25, p + fl * 2.2 * S + nrm * 0.12, _rf(0.36 * S), _rf(0.44 * S), T_PLATE, side=side,
                             rr=0.25 * T_PLATE), 0.03)
            ops.add(FlatCone(p + fl * 2.2 * S + nrm * 0.12, p + fl * 3.0 * S + nrm * 0.25, _rf(0.44 * S), _tip(0.1),
                             T_PLATE, side=side, rr=0.25 * T_PLATE), 0.02)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- wings, feathered at the arm
    for sx in (-1, 1):
        wops, arm, nrm, tips = _wing(sx, H)
        f.apply_ops(wops)
        f.apply_ops(_wing_coverts(sx, arm, nrm, tips))

    # --------------------------------------------------------------- head: beak, tongue, comb, wattles, eyes
    ops = OpList()
    bb = hc + hdir * 1.2 + hu * 0.05                                              # beak base
    upper = bezier(bb + hu * 0.25, bb + hdir * 1.15 + hu * 0.3, bb + hdir * 1.5 - hu * 0.6)
    for u in np.linspace(0, 1, 12):
        q = upper(u)
        tg = _n(upper(min(u + 0.05, 1)) - upper(max(u - 0.05, 0)))
        R = np.stack([hs, tg, np.cross(hs, tg)], 1)
        wv = 0.58 - 0.36 * u ** 1.2
        hv = 0.72 - 0.5 * u ** 0.9
        ops.add(Ellipsoid(q, (_rf(wv) if u < 0.9 else max(wv, _tip(0.15)), 0.3, max(hv, _tip(0.15))), R), 0.08)
    low_dir = _n(hdir - hu * 0.55)                                                # gaping lower mandible
    lb = bb - hu * 0.45
    lower = bezier(lb, lb + low_dir * 0.7, lb + low_dir * 1.15 + hu * 0.12)
    for u in np.linspace(0, 1, 9):
        q = lower(u)
        R = np.stack([hs, low_dir, np.cross(hs, low_dir)], 1)
        ops.add(Ellipsoid(q, (_rf(0.48 - 0.24 * u), 0.3, _rf(0.36 - 0.14 * u)), R), 0.06)
    ops.add(Cone(bb - hu * 0.15, lb + low_dir * 0.6 + hu * 0.25, 0.3, _rf(0.22)), 0.05)          # tongue
    ops.add(Cone(lb + low_dir * 0.6 + hu * 0.25, lb + low_dir * 0.9 + hu * 0.55, _rf(0.22), _tip(0.12)), 0.03)
    # serrated blade comb along the crown
    tc = config.fdm_pick(0.75, 1.1)
    c0 = hc + hdir * 1.15 + hu * 0.75
    c1 = hc + hdir * 0.2 + hu * 1.35
    c2 = hc - hdir * 1.3 + hu * 1.0
    crown = bezier(c0, c1, c2)
    cpts = [crown(u) for u in np.linspace(0, 1, 7)]
    _blade(ops, cpts, [0.45, 0.6, 0.65, 0.65, 0.6, 0.5, 0.4], tc, hs, k=0.08)
    for i, u in enumerate(np.linspace(0.08, 0.95, 6)):
        b = crown(u) + hu * 0.3
        hgt = 0.8 + 0.75 * math.sin(math.pi * (0.25 + 0.65 * u))
        tp = b + hu * hgt - hdir * (0.15 + 0.35 * u)
        _blade(ops, [b, tp], [0.42, _tip(0.14)], tc, hs, k=0.06)
    # pendulous wattles and earlobes
    for sx in (-1, 1):
        w0 = lb - hu * 0.3 + hs * sx * 0.32 - hdir * 0.15
        Rw = Rh @ rot_matrix(-12, sx * 10, 0)
        ops.add(Ellipsoid(w0 - hu * 0.55, (config.fdm_pick(0.36, 0.5), 0.5, 0.75), Rw), 0.15)
        ops.add(Ellipsoid(w0 - hu * 1.25 - hdir * 0.1, (config.fdm_pick(0.42, 0.55), 0.62, 0.6), Rw), 0.25)
        ops.add(Ellipsoid(hc + hs * sx * 1.2 - hu * 0.55 + hdir * 0.15, (0.28, 0.45, 0.42), Rh), 0.15)
    # eyes under a brow ridge
    eyes = []
    for sx in (-1, 1):
        e = hc + hs * sx * 1.1 + hdir * 0.45 + hu * 0.35
        eyes.append((sx, e))
        ops.add(Sphere(e, 0.52), 0.1)
        ops.add(Cone(e + hu * 0.55 - hdir * 0.5, e + hu * 0.45 + hdir * 0.55 + hs * sx * 0.05, 0.28, 0.22), 0.1)
    f.apply_ops(ops.ops)
    ops = OpList()
    for sx, e in eyes:
        d = _n(hs * sx * 0.7 + hdir * 0.7)
        p = f.surface_point(e, d, 1.5)
        if p is not None:
            ops.sub(Sphere(p + d * 0.05, config.fdm_pick(0.22, 0.3)), 0.03)                          # pupil
        p = f.surface_point(upper(0.22), _n(hs * sx + hu * 0.6), 1.5)
        if p is not None:
            ops.sub(Ellipsoid(p, (config.fdm_pick(0.16, 0.25), 0.26, config.fdm_pick(0.12, 0.22)), Rh), 0.03)  # nostril
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- ground: petrified rat, eggshell, pebbles
    ops = OpList()
    cut = OpList()
    _rat(ops, cut, np.array([-5.2, -6.4, H - 0.1]), -35.0, rng)
    f.apply_ops(ops.ops)
    f.apply_ops(cut.ops)

    ops = OpList()
    egg_c = np.array([-6.6, 5.2, H + 1.0])
    Re = rot_matrix(0, 65, 20)
    ops.add(Ellipsoid(egg_c, (1.6, 1.6, 2.1), Re), 0.0)
    f.apply_ops(ops.ops)
    ops = OpList()
    ops.sub(Ellipsoid(egg_c, (1.6 - config.fdm_pick(0.75, 1.0),) * 2 + (2.1 - config.fdm_pick(0.75, 1.0),), Re), 0.0)
    ax = Re @ np.array([0, 0, 1.0])
    for a in np.linspace(0, 2 * math.pi, 9, endpoint=False):           # jagged open end
        u, v, _ = frame(ax)
        r = 1.8 + 0.5 * (a % 1.4)
        ops.sub(Sphere(egg_c + ax * (1.6 + rng.uniform(0, 0.45)) + (u * math.cos(a) + v * math.sin(a)) * 0.6, r), 0.03)
    f.apply_ops(ops.ops)
    ops = OpList()
    for c, rot in (((-4.0, 7.6), 30), ((-8.2, 2.2), 110), ((5.6, 1.5), 75)):
        ops.add(Ellipsoid((c[0], c[1], H + 0.2), (0.9, 0.65, config.fdm_pick(0.32, 0.5)), rot_matrix(12, 0, rot)), 0.1)
    for c, rr in (((-8.6, -2.4), 0.7), ((-2.2, -9.0), 0.5), ((2.4, -8.8), 0.65), ((-1.6, 9.8), 0.55), ((3.4, 4.4), 0.45)):
        ops.add(Displace(Ellipsoid((c[0], c[1], H + 0.15), (rr * 1.2, rr, rr * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))),
                         lambda X, Y, Z: 0.05 * n2(X, Y, Z), 0.05), 0.15)
    f.apply_ops(ops.ops)

    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    fig = f.to_manifold()

    global FIG_TOP
    base, _ = textured_base(D, "earth", seed=seed)
    out = base + fig
    FIG_TOP = out.bounding_box()[5] - H
    return out


FIG_TOP = None


def measure_height(m):
    return FIG_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cockatrice.py",
#  "items": [
#   {"id": "detail:cockatrice", "name": "Cockatrice", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/cockatrice.jpg", "hp": 27, "armor_class": 11, "challenge": 0.5, "stat_block": "Cockatrice (SRD 5.1)", "engraved": "HP 27",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["desert", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "swamp"],
#     "features": ["beak", "claws", "feathers", "scales", "tail", "wings"],
#     "gear": ["eggshell", "pebbles", "petrified rat"],
#     "origin": ["britannic"],
#     "pose": ["hissing"],
#     "race": ["cockatrice"],
#     "role": ["monster"]}}
#  ]}
# ///
