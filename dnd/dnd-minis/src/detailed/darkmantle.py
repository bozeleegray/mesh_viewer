"""Darkmantle, Small, 25 mm base: a stalactite-shelled cave cephalopod rearing off a boulder to drop on its
prey, its webbed skirt of tentacles flared open toward the viewer.

Pose: the darkmantle has crawled up a craggy boulder on the cave floor. Its body axis leans back about 30
degrees, so the umbrella of webbed tentacles opens forward and down, showing the underside: the beak at the
hub, the suckers along the inner face of every arm, and the web stretched between them. The three rear arms
drape back over the boulder and grip it, the side arms spread wide, and the two front arms reach out at the
viewer with their tips curled up.

Body (realism pass): one lofted conical mantle shaped like a stalactite (its camouflage on the cave roof),
bulb drawing out into a drooping point, with low wavy flowstone growth bands, shallow drip rills and
flattened stony nodules, and a pair of flat lateral fins hugging it near the tip. Two large eyes sit sunk
into the front of the mantle above the web, each a low dome in a rolled lid ring under a brow fold. The hub under the
mantle carries a ring of lips round a hooked two-part beak.

Arms: eight seamless tentacles round the hub, tapering from 0.82 mm to the feature minimum, gently waving,
cupped toward the body's underside; two staggered rows of low cupped suckers run down the inner face of each. Webbing joins
neighbouring arms to about two thirds of their length, billowed outward, with a scalloped, hemmed edge.

Base (rocky cave floor): the craggy boulder (fractured noise, a ledge and loose scree), two stalagmites with
drip rings, a cluster of three cave mushrooms with gilled caps, a dropped torch with a wrapped head still
guttering a small flame, and pebbles.

Conventions: millimetres, Z up, the darkmantle faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, rot_matrix
from detailed.imp import _flame_ops, _n, _perp, _rf, rot_axis
from detailed.kobold import catmull
from detailed.membrane import polyline
from detailed.stirge import _membrane
from detailed.undead import Tube

META = {"name": "Darkmantle", "diam": 25.0, "size": "M", "height": 17.0, "color": (122, 116, 134)}
TAGS = {"category": "monster", "race": "darkmantle", "creature_type": "monstrosity", "role": "monster", "weapons": [],
        "gear": ["boulder", "stalagmite", "mushroom", "torch"], "armor": "none", "features": ["beak", "tentacles",
        "shell"], "pose": "rearing"}

N_ARMS = 8


def _chain(ops, pts, r0, r1, k=0.08, disp=None, amp=0.0):
    """Tapered tube along a dense point list."""
    n = len(pts)
    for i in range(n - 1):
        ra = r0 + (r1 - r0) * i / (n - 1)
        rb = r0 + (r1 - r0) * (i + 1) / (n - 1)
        p = Cone(pts[i], pts[i + 1], ra, rb)
        ops.add(Displace(p, disp, amp) if disp is not None else p, k)


def _frame(z, y_hint):
    """Columns (x, y, z) with z along z and y as close as possible to y_hint."""
    z = _n(z)
    y = _perp(y_hint, z)
    return np.stack([np.cross(y, z), y, z], 1)


# ------------------------------------------------------------------ boulder
BOULDER_C = np.array([0.4, 3.6, 0.0])   # z filled in from the base height
BOULDER_R = np.array([5.6, 4.6, 6.2])


def _snap_out(q, c, r, lift):
    """Push q out of the ellipsoid (c, r) onto its surface plus `lift` along the normal."""
    v = (q - c) / r
    s = np.linalg.norm(v)
    if s >= 1.0 + lift / r.min():
        return q
    v = v / max(s, 1e-6)
    p = c + v * r
    nrm = _n(v / r)
    return p + nrm * lift


# ------------------------------------------------------------------ arms
def _arm_path(C, a, rad, L, kind, phase, boulder):
    """Centre line of one arm from the hub. kind: 'front', 'side' or 'rear'."""
    tang = _n(np.cross(a, rad))
    pts = []
    for s in np.linspace(0.0, 1.0, 9):
        if kind == "front":
            R = 1.6 + L * s * 0.95
            D = L * (0.3 * s + 0.2 * s * s) - L * 0.5 * max(s - 0.7, 0.0) ** 2 * 3.0
            back = 0.0
        elif kind == "side":
            R = 1.6 + L * s * 0.9
            D = L * (0.2 * s + 0.4 * s * s)
            back = L * 0.45 * max(s - 0.72, 0.0) ** 2 * 3.0
        else:
            R = 1.6 + L * s * 0.85
            D = L * (0.3 * s + 0.55 * s * s)
            back = 0.0
        q = C + rad * (R - back) - a * D + tang * 0.45 * math.sin(math.pi * 1.4 * s + phase) * s
        pts.append(q)
    pts = catmull(pts, 4)
    if kind == "rear":  # drape over the boulder
        pts = np.array([_snap_out(q, boulder[0], boulder[1], 0.45) for q in pts])
    return pts


def _arm_ops(ops, det, cut, pts, a, r0, r1, skin, phase=0.0):
    """Arm as one seamless tapering tube (realism pass: no bead at every sample), thick at the root and
    drawn out to a fine tip, with a slight muscular swelling; two staggered rows of cupped suckers run
    down the inner (oral) face, shrinking toward the tip."""
    pts = np.asarray(pts, float)
    n = len(pts)
    us = np.linspace(0.0, 1.0, n)
    rs = [max(r1, r1 + (r0 - r1) * (1 - u) ** 1.15 + 0.05 * math.sin(math.pi * u) * (1 - u)) for u in us]
    ops.add(Displace(Tube(pts, rs), skin, 0.03), 0.18)
    rs_max = config.fdm_pick(0.27, 0.5)
    for i in range(2, int(n * 0.86)):
        t = _n(pts[min(i + 1, n - 1)] - pts[i - 1])
        inner = _perp(-a, t)
        side = np.cross(t, inner)
        r = rs[i]
        if config.FDM:
            if i % 3 or r < 0.5:
                continue
            det.add(Sphere(pts[i] + inner * (r * 0.8), _rf(0.5)), 0.06)
            continue
        if r < 0.34:
            break
        rr = max(0.17, rs_max * min(1.0, r / 0.62))
        off = side * r * 0.34 * (1 if i % 2 else -1)       # alternate rows
        base = pts[i] + off * (1.0 if r > 0.45 else 0.4)
        top = base + inner * (r * 0.9 + rr * 0.35)
        det.add(Sphere(top - inner * rr * 0.4, rr), 0.05)                       # low sucker dome
        if rr > 0.2:
            cut.add(Sphere(top + inner * rr * 0.42, rr * 0.5), 0.03)             # shallow cup


# ------------------------------------------------------------------ build
def build(seed=2077):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    T = H
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), config.vox(0.085))
    n1 = Noise3(0.32, seed + 1)
    n2 = Noise3(1.3, seed + 2)
    n3 = Noise3(0.16, seed + 3)
    n4 = Noise3(0.6, seed + 4)

    def skin(X, Y, Z):
        return 0.025 * n3(X, Y, Z) + 0.03 * n1(X, Y, Z)

    def stone(X, Y, Z):
        return 0.22 * n2(X, Y, Z) + 0.08 * n4(X, Y, Z) + 0.03 * n3(X, Y, Z)

    def shell(X, Y, Z):
        return 0.07 * n4(X, Y, Z) + 0.04 * n1(X, Y, Z)

    # --------------------------------------------------------------- boulder, scree, stalagmites
    bc = BOULDER_C + np.array([0, 0, T - 0.6])
    boulder = (bc, BOULDER_R)
    ops = OpList()
    ops.add(Displace(Ellipsoid(bc, BOULDER_R, rot_matrix(0, 0, 12)), stone, 0.3), 0.0)
    ops.add(Displace(Ellipsoid(bc + np.array([4.4, 1.8, 1.0]), (2.6, 2.3, 2.6), rot_matrix(10, 0, 30)), stone, 0.3), 0.5)  # ledge
    ops.add(Displace(Ellipsoid(bc + np.array([-4.2, 2.8, 0.2]), (2.2, 2.0, 2.0)), stone, 0.3), 0.5)
    for c, r in (((-6.4, 5.8), 0.9), ((6.9, 6.2), 0.7), ((-5.6, 1.0), 0.55), ((5.8, 0.4), 0.5), ((1.8, 9.4), 0.65)):
        ops.add(Displace(Ellipsoid((c[0], c[1], T + 0.1), (r * 1.25, r, r * 0.8), rot_matrix(0, 0, rng.uniform(0, 180))),
                         stone, 0.1), 0.15)
    # stalagmites with drip rings
    sgs = (((8.1, -3.0), 1.35, 5.2), ((9.3, -0.4), 0.85, 2.9), ((-8.6, 3.2), 1.1, 3.6))
    for (x, y), rb, hgt in sgs:
        tip = np.array([x + 0.25, y + 0.15, T + hgt])
        ops.add(Displace(Cone((x, y, T - 0.2), tip, rb, _rf(0.22)), shell, 0.08), 0.0)
        ops.add(Ellipsoid((x, y, T + 0.15), (rb * 1.6, rb * 1.5, 0.5)), 0.4)
    f.apply_ops(ops.ops)
    ops = OpList()
    for (x, y), rb, hgt in sgs:
        for t in (0.25, 0.5):
            c = np.array([x + 0.25 * t, y + 0.15 * t, T + hgt * t])
            rr = rb * (1 - t) + 0.11
            ring = [c + np.array([rr * math.cos(q), rr * math.sin(q), 0.0]) for q in np.linspace(0, 2 * math.pi, 13)]
            _chain(ops, ring, config.fdm_pick(0.2, 0.4), config.fdm_pick(0.2, 0.4), k=0.05)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- body frame
    a = _n(np.array([0.0, 0.42, 1.0]))          # body axis: hub -> mantle tip, leaning back
    e1 = np.array([1.0, 0, 0])
    e2 = _n(np.cross(a, e1))                    # back and down
    fwd = -e2                                   # front of the body (toward the viewer, up)
    C = np.array([0.0, 1.0, T + 8.6])           # hub centre
    MB = np.stack([e1, fwd, a], 1)
    P = lambda q: C + MB @ np.asarray(q, float)  # noqa: E731  body coords (x, front, axis)

    # --------------------------------------------------------------- arms and web
    arms = []
    ops, det, scut = OpList(), OpList(), OpList()
    for i in range(N_ARMS):
        th = math.radians(-67.5 + 45.0 * i)
        rad = math.cos(th) * e1 + math.sin(th) * e2
        rear = math.sin(th)
        kind = "front" if rear < -0.5 else ("rear" if rear > 0.5 else "side")
        L = {"front": 7.6, "side": 7.4, "rear": 6.6}[kind]
        if kind == "side" and rear > 0:
            kind, L = "rear", 7.2
        pts = _arm_path(C, a, rad, L, kind, phase=1.3 * i, boulder=boulder)
        # keep every arm inside the base footprint
        for q in pts:
            rr = math.hypot(q[0], q[1])
            if rr > R_top - 1.3:
                q[:2] *= (R_top - 1.3) / rr
            q[2] = max(q[2], T + 0.55)
        arms.append(pts)
        _arm_ops(ops, det, scut, pts, a, config.fdm_pick(0.82, 0.88), _rf(0.3), skin, phase=1.3 * i)
    f.apply_ops(ops.ops)

    t_web = config.fdm_pick(0.66, 1.1)
    hem = config.fdm_pick(0.34, 0.55)
    web = []
    for i in range(N_ARMS):
        A, B = arms[i], arms[(i + 1) % N_ARMS]
        k = int(len(A) * 0.72)
        web += _membrane(polyline(A[:k]), polyline(B[:k]), t_web, nu=8, nv=5, scallop=0.28, sag=0.6,
                         hint=a, hem=hem)
    f.apply_ops(web)

    # --------------------------------------------------------------- hub, mantle, fins
    # realism pass: the mantle is one lofted, seamless body (bulb drawing out into the drooping stalactite
    # point) instead of an ellipsoid with two cones blended on, so there is no waist or seam between them
    prof = catmull([(0.0, 2.05), (1.2, 2.42), (2.4, 2.5), (3.6, 2.22), (5.0, 1.78), (6.6, 1.3), (8.2, 0.84),
                    (9.4, 0.48), (10.0, 0.32), (10.5, 0.26)], 6)

    def mr(z):
        return float(np.interp(z, prof[:, 0], prof[:, 1]))

    def my(z):  # forward droop of the point
        return -0.75 * max(z - 5.6, 0.0) ** 2 / 4.9 ** 2

    zs = np.linspace(0.0, 10.5, 43)
    ax_pts = np.array([P((0, my(z), z)) for z in zs])
    ax_r = [max(_rf(0.22), mr(z)) for z in zs]
    ops = OpList()
    ops.add(Displace(Ellipsoid(C, (2.3, 2.3, 1.35), MB), skin, 0.05), 0.4)                      # hub
    ops.add(Displace(Tube(ax_pts, ax_r), shell, 0.1), 0.6)                                       # mantle
    for sx in (-1, 1):  # flat, swept-back lateral fins hugging the mantle near the tip
        fb = P((sx * 0.7, my(7.7) - 0.1, 7.7))
        ft = P((sx * 1.6, my(7.1) + 0.1, 6.6))
        ops.add(Ellipsoid(0.5 * (fb + ft), (0.6, config.fdm_pick(0.32, 0.55), 1.15),
                          _frame(_n(ft - fb), fwd)), 0.4)
    f.apply_ops(ops.ops)

    def surf(z, phi, lift=0.0):
        """Point on the mantle surface at height z and angle phi (0 = its left, pi/2 = front), and its normal."""
        r = mr(z)
        dr = (mr(z + 0.05) - mr(z - 0.05)) / 0.1
        radial = MB @ np.array([math.cos(phi), math.sin(phi), 0.0])
        nrm = _n(radial - a * dr)
        return P((r * math.cos(phi), r * math.sin(phi) + my(z), z)) + nrm * lift, nrm

    def eye_clear(z, phi):
        return math.sin(phi) > 0.35 and abs(math.cos(phi)) > 0.15 and z < 3.4

    # flowstone: low rounded growth bands round the shell (raised, soft, slightly wavy) in place of the
    # earlier cut grooves, which read as seams
    ops = OpList()
    bw = config.fdm_pick(0.16, 0.5)
    for zb in (3.7, 5.1, 6.5, 7.9):
        ring = []
        for q in np.linspace(0, 2 * math.pi, 37):
            z = zb + 0.18 * math.sin(3 * q + zb)
            ring.append(surf(z, q, -bw * 0.45)[0])
        ops.add(Tube(np.array(ring), [bw] * len(ring)), 0.14)
    # stony nodules: flattened, embedded lumps aligned to the surface, smaller and denser toward the point
    for _ in range(70):
        z = 1.6 + 8.2 * rng.uniform() ** 0.8
        phi = rng.uniform(0, 2 * math.pi)
        if eye_clear(z, phi):
            continue
        rs = rng.uniform(0.2, 0.38) * min(1.0, mr(z) / 1.6 + 0.3)
        q, nrm = surf(z, phi, -rs * 0.15)
        ops.add(Ellipsoid(q, (rs, rs * rng.uniform(0.8, 1.2), max(rs * 0.45, config.fdm_pick(0.12, 0.5))),
                          _frame(nrm, a)), 0.1)
    f.apply_ops(ops.ops)
    if not config.FDM:  # drip rills: shallow wavering channels running down to the point
        cut = OpList()
        for j in range(8):
            ph = 2 * math.pi * j / 8 + rng.uniform(-0.15, 0.15)
            line = []
            for z in np.linspace(3.2 + rng.uniform(0, 1.2), 9.6, 16):
                q = ph + 0.12 * math.sin(1.7 * z + j)
                if eye_clear(z, q):
                    continue
                line.append(surf(z, q, 0.08)[0])
            if len(line) > 2:
                cut.add(Tube(np.array(line), [0.16] * len(line)), 0.12)
        f.apply_ops([("sub", p, k) for _o, p, k in cut.ops])

    # --------------------------------------------------------------- eyes, beak, suckers
    # realism pass: the eyes sit in the mantle wall (only a low dome shows), ringed by a rolled lid fold with
    # a heavier upper lid, and a horizontal, slightly bowed pupil slit
    eyes = []
    for sx in (-1, 1):
        phi = math.atan2(2.2, sx * 1.25)
        es, en = surf(1.75, phi)
        eyes.append((es, en))
    ops = OpList()
    lid_r = config.fdm_pick(0.15, 0.5)
    for es, en in eyes:
        ops.add(Sphere(es - en * 0.25, 0.68), 0.12)                                              # eyeball dome
        u = _perp(a, en)
        v = np.cross(en, u)
        ring = [es + en * 0.05 + (u * math.cos(q) + v * math.sin(q)) * 0.66 for q in np.linspace(0, 2 * math.pi, 25)]
        ops.add(Tube(np.array(ring), [lid_r + 0.08 * max(0.0, math.cos(q)) for q in np.linspace(0, 2 * math.pi, 25)]), 0.1)
        ops.add(Ellipsoid(es + u * 0.55 + en * 0.0, (0.8, 0.42, 0.26), _frame(en, a)), 0.18)       # brow fold
    f.apply_ops(ops.ops)
    if not config.FDM:
        cut = OpList()
        for es, en in eyes:
            u = _perp(a, en)
            v = np.cross(en, u)
            sl = [es + en * 0.43 + v * x * 0.3 - u * 0.06 * (1 - (x) ** 2) for x in np.linspace(-1, 1, 7)]
            cut.add(Tube(np.array(sl), [0.065] * len(sl)), 0.02)
        f.apply_ops([("sub", p, k) for _o, p, k in cut.ops])
    ops = OpList()
    oc = C - a * 1.15
    lips = [oc + MB @ np.array([0.85 * math.cos(q), 0.85 * math.sin(q), 0]) for q in np.linspace(0, 2 * math.pi, 13)]
    _chain(ops, lips, config.fdm_pick(0.3, 0.45), config.fdm_pick(0.3, 0.45), k=0.1)
    for sgn in (1, -1):  # two hooked beak halves
        b0 = oc + fwd * 0.18 * sgn
        b1 = oc - a * 0.75 + fwd * 0.3 * sgn
        b2 = oc - a * 1.05 - fwd * 0.05 * sgn
        ops.add(Cone(b0, b1, 0.48, 0.32), 0.1)
        ops.add(Cone(b1, b2, 0.32, _rf(0.12)), 0.05)
    f.apply_ops(ops.ops)
    f.apply_ops(det.ops)
    f.apply_ops([("sub", p, k) for _o, p, k in scut.ops])

    # --------------------------------------------------------------- dropped torch, mushrooms, pebbles
    ops = OpList()
    t0, t1 = np.array([-8.0, -3.2, T + 0.45]), np.array([-3.6, -6.9, T + 1.05])
    ops.add(Displace(Cone(t0, t1, 0.48, 0.52), lambda X, Y, Z: 0.03 * n1(X, Y, Z), 0.03), 0.05)  # haft
    td = _n(t1 - t0)
    head = t1 + td * 0.85
    ops.add(Ellipsoid(head, (0.85, 0.85, 1.1), _frame(td, (0, 0, 1))), 0.15)                       # wrapped head
    for s in (-0.6, -0.15, 0.3, 0.75):
        ops.add(Cone(head + td * s + _perp((0, 0, 1), td) * 0.0, head + td * (s + 0.12), 0.9 - abs(s) * 0.25), 0.04)
    ops.add(Sphere(head - np.array([0, 0, 0.5]), 0.6), 0.2)                                         # rests on a stone
    ops.ops += _flame_ops(head + np.array([0.0, 0.0, 1.05]), 0.75, rng, n2)
    # mushrooms
    for (x, y), hgt, cr, lean in (((4.6, -8.0), 2.6, 1.15, (0.15, -0.3)), ((6.0, -7.1), 1.8, 0.85, (0.35, 0.0)),
                                  ((3.4, -7.0), 1.4, 0.7, (-0.3, 0.1))):
        b = np.array([x, y, T + 0.1])
        tp = np.array([x + lean[0], y + lean[1], T + hgt])
        ops.add(Cone(b, tp, config.fdm_pick(0.36, 0.52), config.fdm_pick(0.3, 0.5)), 0.12)
        ops.add(Ellipsoid(tp + np.array([0, 0, 0.12]), (cr, cr, cr * 0.5)), 0.12)
    for c, r in (((-1.8, -9.4), 0.55), ((0.6, -8.6), 0.4), ((-9.4, -0.6), 0.5), ((9.2, -5.2), 0.45),
                 ((-6.4, -6.8), 0.42)):
        ops.add(Displace(Ellipsoid((c[0], c[1], T + 0.12), (r * 1.2, r, r * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))),
                         lambda X, Y, Z: 0.05 * n2(X, Y, Z), 0.05), 0.15)
    f.apply_ops(ops.ops)
    cut = OpList()  # gills under the mushroom caps
    for (x, y), hgt, cr, lean in (((4.6, -8.0), 2.6, 1.15, (0.15, -0.3)), ((6.0, -7.1), 1.8, 0.85, (0.35, 0.0))):
        tp = np.array([x + lean[0], y + lean[1], T + hgt])
        cut.add(Ellipsoid(tp - np.array([0, 0, 0.32]), (cr * 0.72, cr * 0.72, 0.22)), 0.08)
    f.apply_ops([("sub", p, k) for _o, p, k in cut.ops])
    ops = OpList()  # re-seat the stems inside the gill hollows
    for (x, y), hgt, cr, lean in (((4.6, -8.0), 2.6, 1.15, (0.15, -0.3)), ((6.0, -7.1), 1.8, 0.85, (0.35, 0.0))):
        tp = np.array([x + lean[0], y + lean[1], T + hgt])
        ops.add(Cone(tp - np.array([0, 0, 0.8]), tp, config.fdm_pick(0.32, 0.5)), 0.05)
    f.apply_ops(ops.ops)

    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    fig = f.to_manifold()

    global FIG_TOP
    base, _ = textured_base(D, "rocky", seed=seed)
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
