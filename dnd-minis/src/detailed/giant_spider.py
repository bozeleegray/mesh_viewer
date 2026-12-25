"""Giant Spider (#71), Large: a crouched hunting spider (wolf-spider / tarantula build).

Eight legs of seven segments (coxa, trochanter, femur, patella, tibia, metatarsus, tarsus) posed by
forward kinematics in a crouched gait: the femora rise steeply to high knees, the tibiae fall away and
the metatarsi and tarsi are solved so every tip is planted on the rock; the front pairs sweep forward
and the hind pairs back. Each podomere is one seamless tapering tube, pinched to a narrow articular
membrane at both ends and swelling to its own belly (stout coxa, femur thickest a third of the way out,
swollen patella at the knee, slimmer metatarsus and tarsus), so the joints read as hinges rather than
balls; the coxae blend into the sternum edge. The legs carry low, sunken, combed setae broken into short
strands and conical, raked macrosetae (a dorsal femoral spine, paired ventro-lateral rows on the tibiae
and metatarsi). Leg-like pedipalps built the same way; robust chelicerae with curved fangs; a low domed
carapace with a raised eye tubercle (four small anterior eyes, two large posterior medians, two posterior
laterals; domed lenses set in low rims), a fovea, radiating striae and radial hair; sternum and coxae
underneath; a narrow pedicel; an ovoid abdomen under a pile of fine front-to-back combed hair, with a
raised lanceolate heart mark, sigilla and chevrons, an epigastric furrow with book-lung opercula and
slits and a tracheal spiracle on the venter, ending in finger-like spinnerets; web strands (>= 0.9 mm)
over a rocky 50 mm base. Realism passes: #351, a later anatomy pass, and a podomere/setae pass."""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.parts import bezier_tube_ops
from detailed.undead import HardUnion, Tube

META = {"name": "Giant Spider", "diam": 50.0, "size": "L", "height": 20.0, "color": (150, 140, 128)}
TAGS = {"category": "monster", "race": "giant spider", "creature_type": "beast", "role": "animal", "weapons": [],
        "gear": [], "armor": "none", "features": ["fangs", "many legs"], "pose": "crouching"}
BODY_TOP = None


def _smooth(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0.0, 1.0)
    return t * t * (3 - 2 * t)


def _perp(d):
    d = np.asarray(d, float) / np.linalg.norm(d)
    ref = np.array([0.0, 0.0, 1.0]) if abs(d[2]) < 0.9 else np.array([1.0, 0.0, 0.0])
    e1 = ref - d * (ref @ d)
    e1 /= np.linalg.norm(e1)
    return d, e1, np.cross(d, e1)


def _setae(a, b, noise, amp, r_mid, period=0.4):
    """Setose relief for a podomere from a to b: short, sunken hair strands combed along the segment (fine
    lengthwise grooves broken into dashes by noise), fading out at both articulations so the joint
    membranes stay smooth. Returns a displacement (positive = sunk)."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    d, e1, e2 = _perp(b - a)
    n = max(6, int(round(2 * math.pi * r_mid / period)))

    def fn(X, Y, Z):
        px, py, pz = X - a[0], Y - a[1], Z - a[2]
        s = (px * d[0] + py * d[1] + pz * d[2]) / L
        th = np.arctan2(px * e2[0] + py * e2[1] + pz * e2[2], px * e1[0] + py * e1[1] + pz * e1[2])
        nz = noise(X, Y, Z)
        g = 0.5 + 0.5 * np.sin(n * th + 2.4 * nz)
        dash = _smooth(0.15, 0.75, 0.5 + 0.5 * np.sin(2 * math.pi * s * L / 0.85 + 4.0 * nz + 1.7 * th))
        return amp * g * (0.35 + 0.65 * dash) * _smooth(0.0, 0.14, s) * _smooth(1.0, 0.86, s)
    return fn


def _podomere(a, b, ra, rm, rb, tm, waist_a, waist_b, noise, amp):
    """One seamless leg segment (Tube) from a to b: narrowed to a pinched articular membrane at each end
    (waist_*), swelling to rm at tm, its surface carrying low combed setae."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    ts = [0.0, 0.1, tm, 0.9, 1.0]
    rs = [ra * waist_a, ra, rm, rb, rb * waist_b]
    Q = [a + (b - a) * t for t in ts]
    tube = Tube(Q, rs)
    if amp <= 0:
        return tube
    return Displace(tube, _setae(a, b, noise, amp, rm), amp)


def _spines(ops, a, b, r_at, rng, rows, n, length, t0=0.25, t1=0.85, rake=0.3):
    """Macrosetae: tapering thorns set in rows (angle around the leg measured from its dorsal line),
    raked toward the leg tip and blended in from a broad socket so they read as spines, not flaps."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = np.linalg.norm(b - a)
    d = (b - a) / L
    up = np.array([0.0, 0.0, 1.0]) - d * d[2]
    up /= np.linalg.norm(up) + 1e-9
    side = np.cross(d, up)
    r0 = config.r_feature(config.fdm_pick(0.5, 0.62))
    r1 = config.r_feature(0.3)
    for ang in rows:
        radial = math.cos(ang) * up + math.sin(ang) * side
        for k in range(n):
            t = t0 + (t1 - t0) * (k + 0.5) / n + rng.uniform(-0.04, 0.04)
            base = a + d * L * t + radial * r_at(t) * 0.7
            ln = length * rng.uniform(0.85, 1.1)
            tip = base + (radial * rake + d) / math.hypot(rake, 1.0) * ln
            ops.append(("add", Cone(base, tip, r0, r1), 0.07))


def _hvec(s, yaw):
    a = math.radians(yaw)
    return np.array([s * math.cos(a), math.sin(a), 0.0])


def _limb_points(hip, s, yaw, yaw_step, lens, elevs, ground, tar_rel=28.0):
    """Joint positions by forward kinematics. lens/elevs cover all segments but the last two,
    whose elevations are solved (bisection) so the tip lands at z = ground (tarsus flatter than
    the metatarsus by tar_rel degrees). ground=None keeps the given elevations for every segment."""
    pts = [np.asarray(hip, float)]
    nfix = len(lens) - (2 if ground is not None else 0)
    for i in range(nfix):
        e = math.radians(elevs[i])
        pts.append(pts[-1] + lens[i] * (math.cos(e) * _hvec(s, yaw + yaw_step * i) + np.array([0, 0, math.sin(e)])))
    if ground is None:
        return pts
    Lm, Lt = lens[-2:]
    hm, ht = _hvec(s, yaw + yaw_step * nfix), _hvec(s, yaw + yaw_step * (nfix + 1))
    p = pts[-1]
    drop = p[2] - ground
    while Lm * math.sin(math.radians(85)) + Lt * math.sin(math.radians(85 - tar_rel)) < drop:
        Lm *= 1.05
        Lt *= 1.05
    lo, hi = -85.0, 0.0
    for _ in range(40):
        m = 0.5 * (lo + hi)
        z = p[2] + Lm * math.sin(math.radians(m)) + Lt * math.sin(math.radians(m + tar_rel))
        lo, hi = (m, hi) if z < ground else (lo, m)
    m = math.radians(0.5 * (lo + hi))
    t = m + math.radians(tar_rel)
    q = p + Lm * (math.cos(m) * hm + np.array([0, 0, math.sin(m)]))
    pts.append(q)
    pts.append(q + Lt * (math.cos(t) * ht + np.array([0, 0, math.sin(t)])))
    return pts


def _limb_ops(ops, pts, rj, mids, noise, amp, waist=0.8, k_base=0.3):
    """Leg (or palp) through the joint points pts: rj are radii at the joints (len(pts)), mids the
    (radius, position) of each segment's belly. Each podomere is one seamless tube pinched at its
    articulations, so consecutive segments meet in a narrow hinge (no ball joints); the distal ones are
    hard-unioned into one primitive and the coxa is blended into the body."""
    segs = []
    n = len(pts) - 1
    for i in range(n):
        rm, tm = mids[i]
        wa = 1.0 if i == 0 else waist
        wb = 1.0 if i == n - 1 else waist
        segs.append(_podomere(pts[i], pts[i + 1], rj[i], rm, rj[i + 1], tm, wa, wb, noise, amp))
    ops.append(("add", segs[0], k_base))
    ops.append(("add", HardUnion(segs[1:]), 0.04))


def _abdomen_relief(c):
    """Dorsal relief over XY: raised lanceolate heart mark bordered by a groove, two pairs of sigilla
    dimples beside it and four chevron ridges behind. Returns a displacement (negative = raised)."""
    def disp(X, Y, Z):
        u = X - c[0]
        v = Y - c[1]
        # heart mark: lanceolate, broadest a third of the way back, pointed at both ends
        t = (v + 7.2) / 8.4
        w = 1.35 * np.sqrt(np.clip(t * (1.0 - t), 0.0, None)) * 2.0 * (1.0 - 0.35 * t)
        e = w - np.abs(u)
        inside = (t > 0) & (t < 1)
        heart = np.where(inside, _smooth(-0.12, 0.25, e), 0.0)
        rim = np.where(inside, _smooth(0.32, 0.0, np.abs(e + 0.32)), 0.0)
        out = -0.3 * heart + 0.26 * rim
        # sigilla: muscle-attachment dimples in two pairs beside the heart mark
        for sv, su in ((-3.6, 2.1), (-1.2, 2.5)):
            for sg in (-1, 1):
                rr = np.hypot(u - sg * su, (v - sv) * 0.8)
                out = out + 0.24 * _smooth(0.55, 0.0, rr)
        # chevrons: ridges pointing forward, behind the heart mark, with grooves between
        for k, cc in enumerate((2.0, 3.6, 5.0, 6.2)):
            band = v - cc - 0.5 * np.abs(u)
            lim = _smooth(-0.3, 0.3, (4.4 - 0.75 * k) - np.abs(u))
            out = out - 0.24 * lim * _smooth(0.36, 0.0, np.abs(band)) + 0.18 * lim * _smooth(0.3, 0.0, np.abs(band - 0.62))
        return out * _smooth(c[2] + 0.5, c[2] + 3.0, Z)
    return disp


def _abdomen_hair(c, noise, amp):
    """Pile of fine hair combed from front to back: noise stretched along the long (Y) axis and
    thresholded into short sunken strands, so it reads as setae rather than turned rings; it fades
    toward the poles, where the strands would end-on."""
    def fn(X, Y, Z):
        u, w = X - c[0], Z - c[2]
        rho = np.hypot(u, w)
        g = _smooth(-0.15, 0.45, noise(X * 2.6, Y * 0.55, Z * 2.6))
        return amp * _smooth(1.0, 3.5, rho) * g
    return fn


def build(seed=11):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.12)
    rh = config.r_haft
    amp = config.fdm_pick(0.07, 0.06)  # setae groove depth
    hair = Noise3(0.7, seed + 3)
    ops = []
    ceph_c = np.array([0.0, -2.6, H + 7.6])
    abd_c = np.array([0.0, 10.3, H + 9.0])

    # ---- prosoma: low domed carapace, raised head and eye tubercle, sternum below
    ops.append(("add", Ellipsoid(ceph_c, (4.9, 5.9, 2.5)), 0.0))
    ops.append(("add", Ellipsoid(ceph_c + (0, -3.0, 0.9), (3.0, 3.0, 2.2)), 1.2))  # head region
    ops.append(("add", Ellipsoid(ceph_c + (0, -4.1, 2.0), (1.9, 1.5, 1.1)), 0.7))  # eye tubercle
    ops.append(("add", Ellipsoid(ceph_c + (0, 0.4, -1.5), (3.7, 4.5, 1.5)), 0.8))  # pleural flanks
    ops.append(("add", Ellipsoid(ceph_c + (0, 0.6, -2.4), (2.7, 3.5, 0.9)), 0.4))  # sternum
    ops.append(("add", Ellipsoid(ceph_c + (0, -3.3, -2.1), (1.1, 0.8, 0.6)), 0.25))  # labium
    # pedicel: a narrow waist from the back of the carapace into the front of the abdomen
    ops.append(("add", Cone(ceph_c + (0, 5.0, -0.6), abd_c + (0, -7.4, -2.2), 1.15, 1.25), 0.25))

    # ---- opisthosoma: hairy ovoid, broadest behind the middle, tilted tail-down
    rel = _abdomen_relief(abd_c)
    ahair = _abdomen_hair(abd_c, Noise3(0.9, seed + 7), amp * 1.2)
    Rab = rot_matrix(-8, 0, 0)
    ops.append(("add", Displace(Ellipsoid(abd_c, (5.9, 7.9, 5.3), Rab),
                                lambda X, Y, Z: rel(X, Y, Z) + ahair(X, Y, Z), 0.45), 0.0))
    ops.append(("add", Displace(Ellipsoid(abd_c + (0, 1.8, -0.4), (6.0, 5.2, 5.1)), ahair, amp), 1.0))  # rear swell
    ops.append(("add", Ellipsoid(abd_c + (0, -6.0, -1.4), (3.4, 2.8, 3.0)), 1.2))  # taper to the pedicel
    # spinnerets: a short anterior pair and a longer, two-segment posterior pair at the tip
    sp = abd_c + np.array([0, 7.4, -2.8])
    for s in (-1, 1):
        a0 = sp + (s * 0.55, -0.8, -0.2)
        ops.append(("add", Cone(a0, a0 + (s * 0.2, 0.9, -0.5), 0.55, rh(0.45)), 0.12))
        b0 = sp + (s * 0.85, -0.6, 0.5)
        b1 = b0 + (s * 0.45, 1.3, -0.2)
        ops.append(("add", Cone(b0, b1, 0.62, 0.52), 0.15))
        ops.append(("add", Cone(b1, b1 + (s * 0.35, 1.0, -0.55), 0.5, rh(0.45)), 0.05))

    # ---- chelicerae: robust hairy basal segments below the eyes, curved fangs folded beneath
    for s in (-1, 1):
        cc = ceph_c + np.array([s * 1.2, -6.0, -1.7])
        ops.append(("add", Displace(Ellipsoid(cc, (1.3, 1.35, 1.95), rot_matrix(-22, 0, s * 5)),
                                    lambda X, Y, Z: 0.07 * hair(X * 2, Y * 2, Z), 0.08), 0.35))
        ops.append(("add", Ellipsoid(cc + (s * 0.5, -0.2, 0.5), (0.85, 0.9, 0.85)), 0.4))  # lateral boss
        f0 = cc + np.array([s * 0.35, -0.7, -1.6])
        ops.append(("add", Sphere(f0, 0.55), 0.2))  # fang base
        ops += bezier_tube_ops(f0, f0 + (s * 0.15, -0.85, -1.05), f0 + (-s * 0.95, -0.15, -1.15),
                               0.47, rh(0.3), n=10, k=0.03)

    # ---- pedipalps: leg-like, held forward and down beside the chelicerae
    for s in (-1, 1):
        hip = ceph_c + np.array([s * 2.0, -5.1, -1.7])
        pts = _limb_points(hip, s, -62.0, -8.0, [0.9, 0.7, 3.0, 1.2, 2.2, 2.0],
                           [-20, 10, 42, 0, -48, -70], None)
        rj = [0.85, 0.76, 0.66, 0.74, 0.7, 0.64, rh(0.45)]
        mids = [(0.9, 0.5), (0.78, 0.5), (0.8, 0.55), (0.8, 0.5), (0.74, 0.4), (0.68, 0.3)]
        _limb_ops(ops, pts, rj, mids, hair, amp, waist=0.82)

    # ---- legs
    hips = ((-2.6, -50.0, -5.0, 1.0), (-1.0, -20.0, -3.0, 0.94), (0.6, 18.0, 3.0, 0.88), (2.2, 50.0, 4.0, 1.04))
    lens0 = [1.4, 0.9, 7.8, 2.5, 6.2, 6.8, 2.8]
    elevs = [-12.0, 22.0, 50.0, 6.0, -30.0]
    ground = H + 0.45
    for s in (-1, 1):
        for i, (hy, yaw, ystep, sc) in enumerate(hips):
            hip = ceph_c + np.array([s * 3.5, hy, -1.7])
            k = sc
            while True:
                lens = [L * k for L in lens0]
                lens[0], lens[1] = lens0[0], lens0[1]
                pts = _limb_points(hip, s, yaw, ystep, lens, elevs, ground)
                if max(np.hypot(*p[:2]) for p in pts) <= R_top - 1.8:
                    break
                k *= 0.97
            fr = 1.0 if i < 2 else 0.95  # front legs a little stouter
            # joint radii: hip, coxa|trochanter, trochanter|femur, femur|patella, patella|tibia,
            # tibia|metatarsus, metatarsus|tarsus, tip; then each podomere's belly (radius, position)
            rj = [1.35 * fr, 1.18 * fr, 1.04 * fr, 1.06 * fr, 1.0 * fr, 0.8 * fr, 0.6, rh(0.45)]
            mids = [(1.42 * fr, 0.5), (1.12 * fr, 0.5), (1.36 * fr, 0.38), (1.16 * fr, 0.5), (1.04 * fr, 0.35),
                    (0.74 * fr, 0.3), (0.58, 0.25)]
            _limb_ops(ops, pts, rj, mids, hair, amp)
            ops.append(("add", Ellipsoid(hip, (1.3, 1.3, 1.0)), 0.45))  # coxa socket into the sternum edge

            def r_of(j):
                return lambda t: rj[j] + (rj[j + 1] - rj[j]) * t + (mids[j][0] - rj[j]) * math.sin(math.pi * t) * 0.6
            # macrosetae: a dorsal femoral pair, paired ventro-lateral rows on the tibia and metatarsus
            if not config.FDM:
                _spines(ops, pts[2], pts[3], r_of(2), rng, (0.0,), 1, 0.8, 0.45, 0.6, rake=0.25)
                _spines(ops, pts[4], pts[5], r_of(4), rng, (-2.2, 2.2), 3, 0.9, 0.25, 0.85)
                _spines(ops, pts[5], pts[6], r_of(5), rng, (-2.2, 2.2), 2, 0.75, 0.15, 0.6)
            else:
                _spines(ops, pts[4], pts[5], r_of(4), rng, (-1.8, 1.8), 2, 1.1)
                _spines(ops, pts[5], pts[6], r_of(5), rng, (-2.0, 2.0), 1, 1.0, 0.4, 0.6)
            foot = pts[-1]
            ops.append(("add", Ellipsoid(foot + (0, 0, -0.05), (0.62, 0.62, 0.42)), 0.1))  # claw tuft / scopula
    body = field_from_ops(ops, h, pad=0.8)

    # ---- carapace sculpture: fovea, radial striae toward the coxae, radiating hair, a marginal line
    top = body.surface_point(ceph_c + (0, 0.8, 0), (0, 0, 1))
    if top is not None:
        body.sub(Ellipsoid(top + (0, 0, 0.15), (0.75, 0.32, 0.32)), k=0.08)  # transverse fovea
        for s in (-1, 1):
            for i, (hy, yaw, _, _) in enumerate(hips):
                a = math.radians(yaw * 0.85)
                p1 = body.surface_point(ceph_c + (0, 0.4, -0.6), (s * math.cos(a) * 4.6, math.sin(a) * 4.6, 1.15))
                if p1 is None:
                    continue
                p0 = top + np.array([s * 0.7, math.sin(a) * 0.4, -0.08])
                for t0, t1, r in ((0.0, 0.55, 0.2), (0.55, 0.85, 0.17)):
                    q0, q1 = p0 + (p1 - p0) * t0, p0 + (p1 - p0) * t1
                    out0 = body.surface_point(ceph_c + (0, 0.4, -0.6), q0 - (ceph_c + (0, 0.4, -0.6)))
                    out1 = body.surface_point(ceph_c + (0, 0.4, -0.6), q1 - (ceph_c + (0, 0.4, -0.6)))
                    if out0 is not None and out1 is not None:
                        body.sub(Cone(out0 + (0, 0, 0.1), out1 + (0, 0, 0.1), r), k=0.06)
        fov = top.copy()
        tufts = Noise3(0.6, seed + 11)

        def chair(X, Y, Z):
            th = np.arctan2(Y - fov[1], X - fov[0])
            rr = np.hypot(X - fov[0], Y - fov[1])
            g = 0.5 + 0.5 * np.sin(44 * th + 2.0 * tufts(X, Y, Z))
            return -amp * 0.9 * g * _smooth(1.0, 2.2, rr) * _smooth(ceph_c[2] - 0.5, ceph_c[2] + 1.0, Z)
        lo = ceph_c - (5.6, 6.6, 0.0)
        hi = ceph_c + (5.6, 6.6, 4.0)
        body.d = body.d.copy()
        sl = tuple(slice(max(0, int((lo[j] - body.lo[j]) / body.h)), min(body.n[j], int((hi[j] - body.lo[j]) / body.h) + 1))
                   for j in range(3))
        ax = [body.lo[j] + body.h * np.arange(sl[j].start, sl[j].stop) for j in range(3)]
        X, Y, Z = np.meshgrid(*ax, indexing="ij")
        sub = body.d[sl]
        # carapace only (inside the dome's footprint, not the legs crossing over it), faded smoothly
        # with distance from the surface so later blends see a continuous field
        wgt = _smooth(0.7, 0.3, np.abs(sub)) * _smooth(0.0, -0.6, Ellipsoid(ceph_c + (0, -0.5, 0.4), (5.0, 6.5, 3.2))(X, Y, Z))
        msk = wgt > 0
        sub[msk] -= (wgt[msk] * chair(X[msk], Y[msk], Z[msk])).astype(np.float32)

    # ---- venter of the abdomen: epigastric furrow with a pair of book-lung opercula and their slits in
    # front of it, and a tracheal spiracle just ahead of the spinnerets
    vb = body.surface_point(abd_c + (0, -4.0, 0), (0, 0, -1))
    if vb is not None:
        body.sub(Cone(vb + (-2.3, 0.6, 0.05), vb + (2.3, 0.6, 0.05), 0.22), k=0.08)
        for s in (-1, 1):
            op = vb + np.array([s * 1.6, -0.5, 0.0])
            body.add(Ellipsoid(op + (0, 0, 0.12), (1.05, 0.8, 0.25)), k=0.15)
            body.sub(Ellipsoid(op + (s * 0.15, 1.0, -0.05), (0.75, 0.16, 0.2)), k=0.05)
    vs = body.surface_point(abd_c + (0, 4.5, -1.0), (0, 0.15, -1))
    if vs is not None:
        body.sub(Ellipsoid(vs + (0, 0, -0.05), (0.6, 0.16, 0.2)), k=0.05)

    # ---- eyes on the tubercle: anterior row of four small eyes, two large posterior medians
    # facing forward above them, and two posterior laterals set back on the top corners
    hc = ceph_c + np.array([0, -3.4, 1.4])
    eyes = [(0.3, -1.0, -0.1, 0.36), (0.72, -1.0, 0.02, 0.33), (0.55, -1.0, 0.62, 0.76), (1.25, -0.25, 1.15, 0.58)]
    for ex, ey, ez, er in eyes:
        for s in (-1, 1):
            p = body.surface_point(hc, (s * ex, ey, ez))
            if p is None:
                continue
            n = (p - hc) / np.linalg.norm(p - hc)
            body.add(Sphere(p - n * er * 0.85, er * 1.2), k=0.18)  # low black rim of the eye
            body.sub(Sphere(p + n * er * 0.15, er * 1.05), k=0.06)
            body.add(Sphere(p - n * er * 0.4, config.r_feature(er)), k=0.02)  # domed lens set in it
    m_body = body.to_manifold()
    global BODY_TOP
    BODY_TOP = m_body.bounding_box()[5] - H

    # ground layer: rocks and web strands
    gops = []
    for (x, y, rx, ry, rz) in [(-14.0, 11.0, 3.2, 2.6, 2.2), (15.5, 9.0, 2.6, 2.2, 1.8), (-6.0, -17.5, 2.0, 1.7, 1.4),
                               (9.0, 18.0, 1.8, 1.5, 1.2)]:
        gops.append(("add", Displace(Ellipsoid((x, y, H - 0.4), (rx, ry, rz)),
                                     (lambda n: lambda X, Y, Z: 0.35 * n(X, Y, Z))(Noise3(1.4, abs(int(x * 10 + y)) + 5)), 0.4), 0.3))
    wr = rh(0.45)
    hub = np.array([-11.5, 5.0, H + 0.3])
    spokes = [hub + np.array([8.5 * math.cos(t), 8.5 * math.sin(t), 0]) for t in np.radians([-30, 20, 75, 130, 185, 235])]
    for sp_ in spokes:
        sp_[:2] *= min(1.0, (R_top - 2.0) / np.hypot(*sp_[:2]))
        gops.append(("add", Cone(hub, sp_, wr), 0.0))
    for frac in (0.38, 0.68, 0.95):
        for k in range(len(spokes) - 1):
            p = hub + (spokes[k] - hub) * frac
            q = hub + (spokes[k + 1] - hub) * frac
            gops += bezier_tube_ops(p, (p + q) / 2 + (hub - (p + q) / 2) * 0.12, q, wr, wr, n=5, k=0.0)
    gops.append(("add", Sphere(hub, 0.8), 0.2))
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    ground.d = np.maximum(ground.d, (H - 0.7) - np.broadcast_to(ground.grid()[2], ground.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_body


def measure_height(m):
    return BODY_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), BODY_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_spider.py",
#  "items": [
#   {"id": "detail:giant_spider", "name": "Giant Spider", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/giant_spider.jpg", "hp": 26, "armor_class": 14, "challenge": 1.0, "stat_block": "Giant Spider (SRD 5.1)", "engraved": "HP 26",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "feywild", "forest", "jungle", "ruins", "shadowfell", "swamp", "underdark", "urban"],
#     "features": ["fangs", "many legs"],
#     "pose": ["crouching"],
#     "race": ["giant spider"],
#     "role": ["animal"]}}
#  ]}
# ///
