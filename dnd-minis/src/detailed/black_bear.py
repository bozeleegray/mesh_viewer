"""Black Bear, Medium, 25 mm base: a black bear clambering up onto a mossy tree stump, the right forepaw
hooked over the stump's rim, head lifted and nose raised, sniffing the air.

Built on the Brown Bear's method (`brown_bear.py`: one seamless body swept along a Catmull-Rom spline
with a changing section, directional lock fur from `bodyfur`) but as a black bear, not a small grizzly:
no shoulder hump (the back runs level and the rump stands as high as the shoulders), a long body slung
low and deep on short, thick legs, a straight "Roman" facial profile without the dished stop, a longer, narrower muzzle,
and larger, upright, rounder-tipped ears set high. The coat is short and glossy (shallow, close locks)
with a slightly fuller ruff behind the jaw. Claws are short and strongly hooked for climbing: the paw
on the stump grips its rim with them; the other three paws stand flat (plantigrade hind feet, heel down).
The mouth is closed, the nose pad tipped up with flared nostrils.

Modelled at the Brown Bear's 50 mm scale and scaled by SCALE onto a 25 mm base; every feature-size
clamp (`config.r_feature`, `config.r_haft`) is divided by SCALE while it is built (`_true_scale`, as
the Lion does for its scale-up), so claws, splinters and fern leaflets come out at the printer minimum.

Base (rocky forest floor): the stump, with ridged bark, splayed roots, growth rings and a radial crack on
its cut top and fresh claw scores down its front; a broken slab of wild honeycomb with hexagonal cells
fallen at its foot, a bramble sprig with berries, a fern, mushrooms and pebbles.

Engraved HP 19 (SRD 5.1 Black Bear).

Conventions: millimetres, Z up, the bear faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Func, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bodyfur import LockFur, limb_regions, spline_regions
from detailed.canine import _n, fur_pass
from detailed.imp import _Cyl
from detailed.parts import bezier_tube_ops

SCALE = 0.56
META = {"name": "Black Bear", "diam": 25.0, "size": "M", "height": 11.0, "color": (78, 66, 60)}
TAGS = {"category": "monster", "race": "black bear", "creature_type": "beast", "role": "brute",
        "weapons": ["bite", "claws"], "gear": ["tree stump", "honeycomb"], "armor": "none",
        "features": ["glossy fur", "upright ears", "straight muzzle", "climbing claws"],
        "pose": "clambering onto a stump, nose raised sniffing"}
# nose to tail at Brown-Bear scale (ground at z = 0): head lifted, back level, rump as high as the withers
# (realism pass: the whole body sits 1.4 lower on shorter legs and the muzzle is 1.0 shorter)
CTRL = [(-1.0, -15.4, 16.0), (-0.8, -13.9, 15.1), (-0.5, -11.8, 14.0), (-0.2, -8.8, 12.3), (0.0, -4.2, 11.5),
        (0.0, 0.8, 11.2), (0.0, 5.6, 11.6), (0.0, 9.4, 11.4), (0.0, 11.8, 9.9)]
OY = 2.2  # the bear stands this far back of centre (model scale) so nose and stump sit inside the base
TOP = None


class _true_scale:
    """Clamp thin features to the printer minimum divided by SCALE while the bear is built at the larger
    model scale, so they come out at the minimum after the scale-down."""

    def __enter__(self):
        self.rf, self.rh = config.r_feature, config.r_haft
        mf = config.min_feature() / 2.0 / SCALE
        mh = (1.0 if config.FDM else 0.9) / 2.0 / SCALE
        config.r_feature = lambda r: max(r, mf)
        config.r_haft = lambda r: max(r, mh)
        return self

    def __exit__(self, *exc):
        config.r_feature, config.r_haft = self.rf, self.rh
        return False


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
    """(half width, half height) along the body: a long, narrow muzzle running straight into the skull
    (no stop), a slimmer neck and barrel than the Brown Bear's, a rounded rump."""
    k = np.array([(0.0, 1.7, 1.45), (0.05, 1.95, 1.65), (0.1, 2.4, 2.0), (0.15, 3.1, 2.7), (0.21, 3.25, 3.0),
                  (0.3, 3.5, 3.8), (0.45, 4.2, 4.4), (0.65, 4.3, 4.3), (0.82, 4.2, 4.1), (0.95, 3.2, 3.0), (1.0, 1.6, 1.5)])
    return float(np.interp(u, k[:, 0], k[:, 1])), float(np.interp(u, k[:, 0], k[:, 2]))


def frame_at(t):
    t = _n(t)
    x = _n(np.cross(t, (0, 0, 1.0)))
    z = np.cross(x, t)
    return np.stack([x, t, z], 1)


STUMP_C = np.array([-6.4, -12.6])  # model scale, before the OY shift
STUMP_R = 3.3
STUMP_TOP = 7.8


def build(seed=71):
    with _true_scale():
        return _build(seed)


def _build(seed):
    global TOP
    D = META["diam"]
    R25, H25, R_top25 = base_dims(D)
    H = 0.0  # ground plane at model scale
    R_lim = R_top25 / SCALE - 0.5  # footprint limit at model scale, about the base centre
    h = config.vox(config.fdm_pick(0.17, 0.18))
    rh, rf = config.r_haft, config.r_feature
    pts, u = catmull([(x, y, H + z) for x, y, z in CTRL])
    tang = np.gradient(pts, axis=0)
    N = len(pts) - 1
    ops = []
    for i in range(0, len(pts), 2):
        w, hh = profile(u[i])
        Rm = frame_at(tang[i])
        ops.append(("add", Ellipsoid(pts[i], (w, np.linalg.norm(tang[i]) * 1.8 + 0.4, hh), Rm), 0.8))
    ops.append(("add", Ellipsoid(pts[-1] + np.array([0, 1.1, 0.3]), (0.9, 0.8, 0.8)), 0.4))  # stub tail
    ops.append(("add", Ellipsoid((0, -6.8, H + 8.2), (2.8, 3.6, 2.2)), 1.2))  # deep brisket
    ops.append(("add", Ellipsoid((0, 2.6, H + 8.0), (3.2, 5.0, 2.0)), 1.3))  # belly, full and low
    ops.append(("add", Ellipsoid((0, 7.0, H + 13.2), (3.0, 3.0, 1.5)), 1.3))  # rump as high as the withers
    # ---- head: a straight profile from the nose up over the forehead, a modest crown, full cheeks and
    # a ruff of longer hair behind the jaw
    ih = int(0.13 * N)
    Rh = frame_at(tang[ih])
    hx, hy, hz = Rh[:, 0], Rh[:, 1], Rh[:, 2]
    ops.append(("add", Ellipsoid(pts[ih] + hz * 1.0 + hy * 1.0, (2.7, 2.1, 1.4), Rh), 0.9))  # crown: broad, low
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(pts[ih] + hx * sx * 1.9 - hz * 0.5 + hy * 0.8, (1.45, 1.8, 1.5), Rh), 0.8))  # full cheek
        ops.append(("add", Ellipsoid(pts[int(0.22 * N)] + hx * sx * 2.4 - hz * 1.0, (1.4, 1.6, 2.0), Rh), 0.9))  # ruff
    im = int(0.04 * N)
    ops.append(("add", Ellipsoid(pts[im] + hz * 0.3, (1.4, 2.4, 1.0), Rh), 0.6))  # straight muzzle bridge, blunter
    # ---- legs: longer and slimmer than the Brown Bear's; the right forepaw reaches up onto the stump
    paws = []
    legsegs = []
    for y, front in ((-6.4, True), (8.2, False)):
        for sx in (-1, 1):
            sh = np.array([sx * 3.1, y, H + (9.8 if front else 10.4)])
            raised = front and sx == -1
            if front:
                if raised:
                    el = np.array([-4.6, y - 1.4, H + 6.8])
                    pw = np.array([STUMP_C[0] + 0.6, STUMP_C[1] + 1.7, H + STUMP_TOP + 1.05])
                else:
                    el = np.array([sx * 3.7, y + 0.6, H + 5.4])  # elbow tucked back
                    pw = np.array([sx * 3.8, y - 1.2, H + 1.3])
                r0 = 2.55
                ops.append(("add", Ellipsoid(sh + np.array([sx * 0.25, 0.0, 0.0]), (2.7, 2.9, 3.1)), 1.2))
                ops.append(("add", Sphere(el + np.array([sx * 0.2, 0.7, 0.2]), r0 * 0.7), 0.5))  # point of the elbow
                ops.append(("add", Cone(sh, el, r0, r0 * 0.8), 1.1))
                ops.append(("add", Cone(el, pw, r0 * 0.8, r0 * 0.62), 0.6))
                fm = el + (pw - el) * 0.3 + np.array([sx * 0.25, -0.2, 0.0])
                ops.append(("add", Ellipsoid(fm, (1.6, 1.6, 1.9)), 0.6))  # forearm muscle
                Rp = rot_matrix(-12, 0, 8) if raised else None
                ops.append(("add", Ellipsoid(pw + np.array([0, -1.0, -0.25]), (1.9, 2.3, 1.05), Rp), 0.5))  # paw
                legsegs += [(sh, el, r0), (el, pw, r0 * 0.75)]
            else:
                kn = np.array([sx * 3.8, y - 1.3, H + 5.9])
                heel = np.array([sx * 3.85, y + 1.5, H + 1.9])
                pw = np.array([sx * 3.9, y - 0.9, H + 1.2])
                ops.append(("add", Ellipsoid(sh + np.array([sx * 0.25, 0.6, 0.0]), (2.8, 3.6, 3.4)), 1.2))  # haunch
                ops.append(("add", Cone(sh, kn, 3.0, 2.2), 1.0))
                ops.append(("add", Cone(kn, heel, 2.1, 1.4), 0.7))
                ops.append(("add", Sphere(heel + np.array([0, 0.3, -0.1]), 1.25), 0.4))  # heel
                ops.append(("add", Ellipsoid((sx * 3.85, y + 0.6, H + 0.9), (1.8, 3.0, 0.95)), 0.5))  # plantigrade sole
                ops.append(("add", Ellipsoid(pw + np.array([0, -1.0, -0.3]), (1.9, 1.5, 0.95)), 0.4))  # toes
                legsegs += [(sh, kn, 3.0), (kn, heel, 1.9)]
            paws.append((pw, sx, front, raised))
    f = field_from_ops(ops, h, pad=2.4)
    # ---- coat: short, glossy, close; a little fuller over the ruff and the backs of the legs
    regions = spline_regions(pts, u, profile, [
        (0.0, 0.11, 0.4, 0.6, 0.05),    # muzzle: velvet
        (0.11, 0.2, 0.55, 0.9, 0.07),   # skull
        (0.2, 0.34, 0.95, 2.0, 0.17),   # neck ruff
        (0.34, 0.72, 0.8, 1.7, 0.11),   # back and flanks: short, glossy
        (0.72, 1.0, 0.8, 1.5, 0.11),    # rump
    ], seed, pieces=3, droop=0.5)
    regions += limb_regions(legsegs, seed + 50, 0.8, 1.6, 0.12)
    regions += limb_regions([(pw + np.array([0, 0, 1.4]), pw + np.array([0, -1.4, -0.2]), 1.4) for pw, *_ in paws],
                            seed + 70, 0.35, 0.5, 0.04)
    body_fur = LockFur([], (0, 0.9, -0.45), 0.8, 1.6, 0.11, seed + 90)
    nose = pts[0] - hy * 0.25 + hz * 0.45
    quiet = [(pts[0], pts[im], 1.1)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=1.0)
    # ---- claws: short, strongly hooked; on the stump paw they curl down over the rim
    for pw, sx, front, raised in paws:
        for k in range(5):
            a = math.radians(-34 + 17 * k)
            if raised:
                b = pw + np.array([math.sin(a) * 1.3, -2.55, -0.35])
                c1 = b + np.array([math.sin(a) * 0.4, -0.75, 0.05])
                c2 = c1 + np.array([math.sin(a) * 0.2, -0.35, -0.85])
            else:
                d = np.array([math.sin(a), -math.cos(a), 0.0])
                b = pw + np.array([math.sin(a) * 1.25, -2.4, -0.45])
                L = 1.2 if front else 0.95
                c1 = b + d * L * 0.6 + np.array([0, 0, 0.2])
                c2 = b + d * L + np.array([0, 0, -0.5])
            f.add(Cone(b, c1, rh(0.42), rh(0.34)), k=0.1)
            f.add(Cone(c1, c2, rh(0.34), rf(0.14)), k=0.04)
    # ---- head details: small eyes, big upright ears, a tipped-up nose pad, closed mouth
    w, hh = profile(u[ih])
    for sx in (-1, 1):
        e = pts[ih] + hx * sx * (w - 0.45) + hz * 1.05 - hy * 0.6
        f.sub(Sphere(e, 0.5), k=0.15)
        f.add(Sphere(e + hy * 0.12, 0.38), k=0.05)  # eye
        f.add(Ellipsoid(e + hz * 0.45, (0.8, 0.5, 0.28), Rh), k=0.3)  # light brow (no heavy ridge)
        ea = pts[int(0.19 * N)] + hx * sx * 2.35 + hz * 3.25
        Re = Rh @ rot_matrix(-8, sx * 16, 0)
        f.add(Ellipsoid(ea - hz * 0.6, (1.0, 0.95, 0.8), Re), k=0.4)  # ear base, furred into the crown
        f.add(Ellipsoid(ea, (1.3, config.fdm_pick(0.75, 0.95), 1.6), Re), k=0.3)  # tall, upright, round-tipped ear
        f.sub(Ellipsoid(ea - hy * 0.68 + hz * 0.2, (0.75, 0.3, 1.05), Re), k=0.1)  # ear cup, open to the front
    f.add(Ellipsoid(nose + hz * 0.05 + hy * 0.15, (1.0, 0.7, 0.75), Rh @ rot_matrix(25, 0, 0)), k=0.35)  # nose pad, tipped up
    for sx in (-1, 1):
        f.sub(Ellipsoid(nose - hy * 0.55 + hx * sx * 0.42 + hz * 0.05, (0.24, 0.16, 0.17), Rh), k=0.05)  # nostril
        # closed mouth: a lip line from under the nose back to the corner, a little chin
    mo0 = pts[int(0.01 * N)] - hz * 0.75
    for sx in (-1, 1):
        mo1 = pts[int(0.09 * N)] + hx * sx * 1.55 - hz * 0.85
        f.sub(Cone(mo0 + hx * sx * 0.5, mo1, 0.2), k=0.06)  # a cut: no feature clamp
    f.add(Ellipsoid(pts[int(0.05 * N)] - hz * 1.05 + hy * 0.2, (0.85, 1.4, 0.45), Rh), k=0.4)  # chin
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point((0, 6.0, H + 15.0), (0, 0, 1), t_max=8.0)
    TOP = float(top[2] - H) * SCALE if top is not None else None
    # ---- forest floor: the stump, honeycomb, bramble, fern, mushrooms, pebbles
    gops = []
    rng = np.random.default_rng(seed)
    T = H + 0.1
    sc = np.array([STUMP_C[0], STUMP_C[1], H + STUMP_TOP / 2 - 0.4])
    bark = Noise3(0.8, seed + 5)
    gops.append(("add", Displace(_Cyl(sc, (0, 0, 1), STUMP_R, STUMP_TOP / 2 + 0.4, 0.35),
                                 lambda X, Y, Z: 0.16 * bark(X * 2.2, Y * 2.2, Z * 0.35), 0.18), 0.0))
    for k in range(5):  # splayed roots running into the ground
        a = math.radians(30 + 72 * k + rng.uniform(-12, 12))
        d = np.array([math.cos(a), math.sin(a), 0.0])
        r0 = sc + d * (STUMP_R - 0.4) + np.array([0, 0, 0.3])
        r2 = np.array([sc[0], sc[1], H]) + d * (STUMP_R + 2.6) + np.array([0, 0, 0.1])
        gops += bezier_tube_ops(r0, r0 + d * 1.3 - np.array([0, 0, 1.3]), r2, 1.0, rh(0.45), n=6, k=0.5)
    gf_ops_cut = []
    top_c = np.array([STUMP_C[0], STUMP_C[1], H + STUMP_TOP])
    # fresh claw scores down the stump's front, below the gripping paw
    for k in range(3):
        x0 = STUMP_C[0] + 0.5 + (k - 1.0) * 1.0
        y0 = STUMP_C[1] - math.sqrt(max(STUMP_R ** 2 - (x0 - STUMP_C[0]) ** 2, 0.0)) - 0.05
        gf_ops_cut.append(Cone((x0, y0, H + STUMP_TOP - 0.6), (x0 + 0.15, y0 + 0.1, H + 2.6), 0.3))
    # honeycomb slab, broken, lying tilted against the stump's foot: hexagonal cells pitted into its face
    hc = np.array([-1.6, -17.0, T + 0.8])
    Rc = rot_matrix(-25, 0, 18)
    gops.append(("add", Ellipsoid(hc, (2.6, 0.95, 1.9), Rc), 0.0))
    comb_cut = []
    nrm = Rc @ np.array([0, -1.0, 0])
    pitch = config.fdm_pick(0.95, 1.2)
    for i in range(-2, 3):
        for j in range(-1, 2):
            q = np.array([i * pitch + (pitch / 2 if j % 2 else 0.0), 0.0, j * pitch * 0.86])
            if (q[0] / 2.3) ** 2 + (q[2] / 1.6) ** 2 > 1.0:
                continue
            p = hc + Rc @ q + nrm * 0.85
            comb_cut.append(Cone(p + nrm * 0.4, p - nrm * config.fdm_pick(0.2, 0.12), config.fdm_pick(0.3, 0.28)))
    # bramble sprig with a few berries (drupelet clusters)
    b0 = np.array([7.6, -10.0, T])
    bm = np.array([6.0, -12.6, T + 1.4])
    b1 = np.array([4.2, -14.2, T + 0.6])
    gops += bezier_tube_ops(b0, bm, b1, rh(0.32), rh(0.3), n=8, k=0.05)
    for t, sx in ((0.35, 1), (0.6, -1), (0.85, 1)):
        c = (1 - t) ** 2 * b0 + 2 * (1 - t) * t * bm + t * t * b1
        lc = c + np.array([sx * 0.9, -0.3, 0.1])
        ft = config.fdm_pick(0.72, 1.1) / SCALE
        gops.append(("add", Ellipsoid(lc, (1.0, 0.55, ft / 2), rot_matrix(0, 10, 30 * sx)), 0.08))  # leaf
    for bc in (b1 + np.array([0.2, -0.6, 0.0]), b0 + np.array([-0.6, -1.0, 0.2]), np.array([5.0, -11.6, T + 0.4])):
        gops.append(("add", Sphere(bc, 0.6), 0.1))
        for k in range(6):
            a = 2 * math.pi * k / 6
            gops.append(("add", Sphere(bc + np.array([0.45 * math.cos(a), 0.45 * math.sin(a), 0.2]), 0.32), 0.06))
    # fern arching from the back of the base
    for fx, fy, fa, fl in ((7.5, 10.5, 140, 5.0), (-8.5, 9.0, 60, 4.6)):
        base_p = np.array([fx, fy, H + 0.1])
        dirn = np.array([math.cos(math.radians(fa)), math.sin(math.radians(fa)), 0.0])
        mid = base_p + dirn * fl * 0.5 + np.array([0, 0, 1.8])
        tip = base_p + dirn * fl + np.array([0, 0, 0.6])
        gops += bezier_tube_ops(base_p, mid, tip, rh(0.4), rf(0.26), n=10, k=0.05)
        side = np.cross(dirn, (0, 0, 1))
        ft = config.fdm_pick(0.72, 1.1) / SCALE
        for j in range(1, 8):
            t = j / 8.5
            c = (1 - t) ** 2 * base_p + 2 * (1 - t) * t * mid + t * t * tip
            ln = 1.9 * (1 - t) + 0.5
            for s in (-1, 1):
                lc2 = c + side * s * ln * 0.55
                a = math.degrees(math.atan2(side[1] * s + dirn[1] * 0.5, side[0] * s + dirn[0] * 0.5))
                gops.append(("add", Ellipsoid(lc2, (ln * 0.5, 0.42, ft / 2), rot_matrix(0, 0, a)), 0.05))
    # mushrooms at the stump's root
    for mx, my, mh_, mr in ((-10.6, -10.6, 1.7, 0.95), (-9.6, -9.4, 1.1, 0.7), (-3.0, -12.0, 1.3, 0.75)):
        p0 = np.array([mx, my, H])
        gops.append(("add", Cone(p0, p0 + np.array([0, 0, mh_]), rh(0.38), rh(0.34)), 0.1))
        gops.append(("add", Ellipsoid(p0 + np.array([0, 0, mh_ + 0.15]), (mr, mr, mr * 0.55)), 0.15))
    for (x, y, r) in [(9.0, 2.0, 0.8), (-9.4, 1.0, 0.7), (2.0, 15.6, 0.6), (9.6, -4.2, 0.6)]:
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    gf = field_from_ops(gops, config.vox(config.fdm_pick(0.15, 0.16)), pad=0.6)
    for r in (0.9, 1.75):
        gf.sub(_ring(top_c, r, 0.24), k=0.03)  # growth rings on the cut top
    gf.sub(Cone(top_c + np.array([0.2, 0.3, 0.2]), top_c + np.array([2.0, -1.1, 0.25]), 0.26), k=0.05)  # radial check
    for cut in gf_ops_cut:
        gf.sub(cut, k=0.04)
    for c in comb_cut:
        gf.sub(c, k=0.02)
    Zg = gf.grid()[2]
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(Zg, gf.d.shape)).astype(np.float32)
    # keep everything inside the base top at final scale
    for fl in (f, gf):
        X, Y, Z = fl.grid()
        fl.d = np.maximum(fl.d, np.sqrt(X ** 2 + (Y + OY) ** 2) - R_lim).astype(np.float32)
    fig = (gf.to_manifold() + f.to_manifold()).translate((0.0, OY, 0.0)).scale((SCALE, SCALE, SCALE))
    fig = fig.translate((0.0, 0.0, H25))
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + fig


def _ring(c, r, t):
    """Torus round the vertical axis through c (ring radius r, tube radius t): a growth-ring groove."""
    c = np.asarray(c, float)

    def fn(X, Y, Z):
        q = np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2) - r
        return np.sqrt(q * q + (Z - c[2]) ** 2) - t
    m = np.array([r + t, r + t, t])
    return Func(fn, c - m, c + m)


def measure_height(m):
    """Top of the rump above the base top."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/black_bear.py",
#  "items": [
#   {"id": "detail:black_bear", "name": "Black Bear", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 11.0, "preview": "dnd-minis/previews/detail/black_bear.jpg", "hp": 19, "armor_class": 11, "challenge": 0.5, "stat_block": "Black Bear (SRD 5.1)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["forest", "mountain"],
#     "features": ["climbing claws", "glossy fur", "straight muzzle", "upright ears"],
#     "gear": ["honeycomb", "tree stump"],
#     "pose": ["clambering onto a stump, nose raised sniffing"],
#     "race": ["black bear"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
