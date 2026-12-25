"""Kraken, Large, 50 mm base: the giant sea monster of Norse (Scandinavian) folklore, told of off the coasts of
Norway and Greenland, whose surfaced back looks like a cluster of skerries covered with swaying, seaweed-like
growths and whose shining arms rise as high as a ship's mast to drag ships down. Here a vast octopus-like kraken
surfaces, its weed-hung back breaking the water like rocks, two arms rearing high and crushing the hull of a
small longship between them while the other arms thrash the sea.

Built here:
- Mantle, head, eyes and sucker cups after the Giant Octopus (`giant_octopus.py`, whose spline is reused), half
  submerged; the back roughened into rock-like lumps draped with seaweed fronds.
- Two raised arms that each coil more than once round the longship; five more arms arching through the sea, tips curled.
- Longship: double-ended hull with keel and strakes, curled prow knob, tall stern post, shields, one mast with
  yard and furled sail, tilted, sagging and cracked across.
- Sea from `jormungandr.py` (after the Bakunawa), with foam rings and splashes where the arms enter it.

Base (rocky): the swapped-in 50 mm ground, under the sea.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed.canine import FlatCone, _n
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.giant_octopus import catmull
from detailed.jormungandr import sea_field
from detailed.undead import Tube

META = {"name": "Kraken", "diam": 50.0, "size": "L", "height": 32.0, "color": (122, 84, 92)}
TAGS = {"category": "monster", "race": "kraken", "creature_type": "monstrosity", "role": "ship-sinker of the deep",
        "weapons": ["tentacles", "beak"], "gear": [], "armor": "hide",
        "features": ["giant octopus", "skerry-like back", "seaweed growths", "tentacles raised high",
                     "crushed longship", "waves", "suckers"],
        "pose": "surfacing and crushing a longship in two raised arms"}
HEAD_TOP = None
ZV = np.array([0.0, 0.0, 1.0])
HALF = 10.0  # half length of the hull
CRACK = -2.17  # where the hull is broken (ship-local x)


# ------------------------------------------------------------------ longship
def gunwale(x):
    return 0.6 + 1.7 * np.clip(np.abs(x) / HALF, 0, 1) ** 4


def keel(x):
    return -3.4 + 3.4 * np.clip(np.abs(x) / HALF, 0, 1) ** 2.6


def beam(x):
    return 2.9 * np.clip(1.0 - (x / HALF) ** 2, 0.04, 1.0) ** 0.6


def sag(x):
    """Each half droops as a straight piece (about 10 degrees) toward the break."""
    run = np.where(x > CRACK, HALF - CRACK, HALF + CRACK)
    return 1.6 * np.clip(1.0 - np.abs(x - CRACK) / run, 0, 1)


class Ship:
    def __init__(self, c, R):
        self.c, self.R = np.asarray(c, float), R

    def w(self, x, y, z):
        """Ship-local point (on the unbroken hull) to world, with the broken middle sagging."""
        return self.c + self.R @ np.array([x, y, z - sag(x)], float)

    def func(self, fn, r=11.0):
        c, R = self.c, self.R

        def world(X, Y, Z):
            px, py, pz = X - c[0], Y - c[1], Z - c[2]
            x = px * R[0, 0] + py * R[1, 0] + pz * R[2, 0]
            y = px * R[0, 1] + py * R[1, 1] + pz * R[2, 1]
            z = px * R[0, 2] + py * R[1, 2] + pz * R[2, 2]
            return fn(x, y, z + sag(x))
        return Func(world, c - r, c + r)


def hull_fn(x, y, z):
    g, k, b = gunwale(x), keel(x), beam(x)
    dep = g - k
    e = (np.sqrt((y / b) ** 2 + (np.minimum(z - g, 0) / dep) ** 2) - 1.0) * np.minimum(b, dep)
    d = np.maximum(np.maximum(e, z - g), np.abs(x) - HALF)
    hold = np.maximum(np.maximum(np.abs(y) - (b - 0.85), (g - 0.55) - z), np.abs(x) - (HALF - 1.6))
    d = np.maximum(d, -hold)
    for q in (0.27, 0.52, 0.76):  # strake seams
        zz = g - q * dep
        yy = b * np.sqrt(1 - q * q)
        groove = np.sqrt((np.abs(y) - yy) ** 2 + (z - zz) ** 2) - config.fdm_pick(0.2, 0.26)
        d = np.maximum(d, -groove)
    return d


def ship_parts(f, S):
    rf = config.r_feature
    f.add(S.func(hull_fn), k=0.0)
    # curved keel and gunwale rails
    xs = np.linspace(-HALF + 0.3, HALF - 0.3, 31)
    for y_of, z_of, rad in ((lambda x: 0.0, keel, 0.45), (beam, gunwale, 0.34), (lambda x: -beam(x), gunwale, 0.34)):
        pts = [S.w(x, y_of(x) * 0.95, z_of(x)) for x in xs]
        f.add(Tube(pts, [rf(rad)] * len(pts), exact=True), k=0.1)
    # tall stem and stern posts, the prow (+x) ending in a curled dragon-head knob
    g = float(gunwale(HALF))
    prow = [(HALF - 1.5, 0, g - 1.4), (HALF - 0.1, 0, g + 0.3), (HALF + 0.5, 0, g + 2.0)]
    cc = np.array([HALF - 0.55, g + 2.3])
    for th in np.linspace(0.3, 3.9, 9):
        rr = 1.15 * (1 - th / 14.0)
        prow.append((cc[0] + rr * math.cos(th), 0, cc[1] + rr * math.sin(th)))
    stern = [(-HALF + 1.5, 0, g - 1.4), (-HALF + 0.1, 0, g + 0.3), (-HALF - 0.5, 0, g + 2.0), (-HALF - 0.1, 0, g + 3.4)]
    for path in (prow, stern):
        pts = catmull([S.w(*q) for q in path], per=6)
        f.add(Tube(pts, list(np.linspace(rf(0.75), rf(0.45), len(pts))), exact=True), k=0.2)
    f.add(Sphere(S.w(*prow[-1]), 0.65), k=0.15)
    # seven round shields a side, hung over the outside of the gunwale
    for x in 1.45 * np.arange(-3, 4):
        for sd in (-1, 1):
            c = S.w(x, sd * (beam(x) + 0.28), gunwale(x) - 0.3)
            n = S.R @ np.array([0, sd, 0.0])
            f.add(_FlatEllipse(c, S.R[:, 0], S.R[:, 2], n, 0.7, 0.7, config.fdm_pick(0.32, 0.5)), k=0.03)
            f.add(Sphere(c + n * 0.3, config.fdm_pick(0.3, 0.42)), k=0.03)
    # one straight mast, a yard across it and the furled sail bundled along the yard
    f.add(Cone(S.w(0.5, 0, -1.2), S.w(0.5, 0, 8.3), config.r_haft(0.55), config.r_haft(0.5)), k=0.2)
    ya = np.array([math.cos(math.radians(22)), -math.sin(math.radians(22)), 0])
    yc = np.array([0.5, -0.3, 7.0])
    f.add(Cone(S.w(*(yc - ya * 4.6)), S.w(*(yc + ya * 4.6)), config.r_haft(0.45), config.r_haft(0.45)), k=0.15)
    for t in np.linspace(-3.6, 3.6, 10):
        f.add(Ellipsoid(S.w(*(yc + ya * t + np.array([0, 0, -0.85 - 0.2 * math.cos(t * 5.2)]))), (0.62, 0.9, 1.15), S.R), k=0.15)


def crack_ship(f, S):
    """Jagged break across the hull, with splintered planks left in it."""
    def wedge(x, y, z):
        zig = 0.55 * (2 * np.abs((z * 0.75 + y * 0.35) % 1.0 - 0.5) - 0.5) + 0.25 * np.sin(2.9 * y + 1.0)
        half = 0.48 + 0.16 * np.clip(-z, 0, 2.5)
        return np.maximum(np.abs(x - CRACK - zig * 1.3) - half, np.maximum(z - 3.0, -3.6 - z))
    f.sub(S.func(wedge), k=0.04)
    for y, z, side, ln in ((-1.7, -0.3, -1, 1.2), (1.5, 0.2, 1, 1.0), (-0.9, -1.7, 1, 0.9), (0.6, -1.9, -1, 1.1),
                           (-2.0, 0.6, 1, 0.9)):
        a = S.w(CRACK + side * 1.3, y, z)
        b = S.w(CRACK + side * (1.3 - ln), y * 1.12, z + 0.25 * side)
        f.add(Cone(a, b, config.r_feature(0.36), config.r_feature(0.15)), k=0.05)


# ------------------------------------------------------------------ arms
def curl_tip(p, d, rad, turns=8):
    """Spiral from p heading d (horizontal), rising and rolling over."""
    d = _n(np.array([d[0], d[1], 0.0]))
    cc = p + ZV * rad
    out = []
    for k in range(1, turns):
        th = -math.pi / 2 + 0.95 * k
        r = rad * (1 - k / 10.0)
        out.append(cc + d * r * math.cos(th) + ZV * r * math.sin(th))
    return out


def raised_arm(sx, S, H, W):
    """One tapering arm from the sea up to the ship, coiled 1.25 turns round the hull (from under the keel near
    the end, inward), leaving over the deck side to end in a curled tip."""
    ctrl = [np.array([sx * 7.0, 1.0, W - 3.0]), np.array([sx * 13.5, -1.0, W + 0.5]),
            np.array([sx * 15.5, -3.0, H + 8.0]), np.array([sx * 12.5, -3.2, H + (15.5 if sx > 0 else 10.5)])]
    n_lead = len(ctrl)
    for k in range(15):  # 1.2 turns: in from behind, under the keel, up across the front, over the deck to the back
        u = k / 14.0
        th = math.radians(-200 + 430 * u)
        x = sx * (8.6 - 3.4 * u)
        g, kl = float(gunwale(x)), float(keel(x))
        q = (x, -math.cos(th) * (float(beam(x)) + 0.75), (g + kl) / 2 + math.sin(th) * ((g - kl) / 2 + 0.75))
        ctrl.append(S.w(*q))
    n_hel = len(ctrl)
    end = ctrl[-1]
    top = np.array([sx * (13.5 if sx > 0 else 13.5), -5.4, H + (30.4 if sx > 0 else 26.5)])
    ctrl += [np.array([sx * (9.5 if sx > 0 else 10.0), end[1] + 1.0, end[2] + 2.6]), top]
    d = np.array([sx, 0, 0.0])
    for k, (dx, dz) in enumerate(((1.7, 0.5), (3.0, -0.5), (3.0, -1.9), (2.0, -2.5), (1.3, -1.8), (1.8, -1.3))):
        ctrl.append(top + d * dx + ZV * dz + np.array([0, -0.2 * k, 0]))
    per = 9
    pts = catmull(ctrl, per=per)
    return pts, (n_lead - 1) * per, (n_hel - 1) * per


def arch_arm(path, tip_dir, rad, W):
    ctrl = [np.array([x, y, W + z]) for x, y, z in path]
    ctrl += curl_tip(ctrl[-1], tip_dir, rad)
    return catmull(ctrl, per=9)


def radii(pts, r0, r1):
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    u = s / s[-1]
    return r1 + (r0 - r1) * (1 - u) ** 0.9, s


def add_arm(f, pts, r):
    for i in range(len(pts) - 1):
        f.add(Cone(pts[i], pts[i + 1], r[i], r[i + 1]), k=0.25)


def suckers(f, pts, r, s, W, inward_of):
    """Two staggered rows of cups along the underside of an arm."""
    pitch = config.fdm_pick(1.15, 1.8)
    n, last, row = len(pts), 0.0, 0
    for i in range(2, n - 3):
        if s[i] - last < max(0.75, pitch * r[i] / 1.6):
            continue
        last = s[i]
        row += 1
        if pts[i][2] < W + 0.8:
            continue
        v = inward_of(i)
        if v is None:
            continue
        tg = _n(pts[i + 1] - pts[i - 1])
        v = v - tg * (v @ tg)
        if np.linalg.norm(v) < 0.2:
            continue
        v = _n(v)
        side = np.cross(tg, v)
        off = -0.38 if row % 2 else 0.38
        cr = max(config.fdm_pick(0.36, 0.55), 0.4 * r[i])
        c = pts[i] + _n(v + side * off) * r[i] * 0.93
        nn = _n(v + side * off)
        f.add(Sphere(c, cr), k=0.1)
        f.sub(Sphere(c + nn * cr * 0.8, cr * config.fdm_pick(0.62, 0.45)), k=0.04)


# ------------------------------------------------------------------ model
def build(seed=2089):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    W = H + 1.4
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 33.0), config.vox(config.fdm_pick(0.128, 0.135)))
    # ---- mantle (the skerry back), head and eye turrets
    mc = np.array([0.0, 7.5, W + 0.5])
    nr1, nr2 = Noise3(2.4, seed), Noise3(1.0, seed + 1)
    rock = lambda X, Y, Z: (0.75 * nr1(X, Y, Z) + 0.25 * nr2(X, Y, Z)) * np.clip((Z - W - 3.0) / 3.0, 0.15, 1.0)  # noqa: E731
    f.add(Displace(Ellipsoid(mc, (8.2, 8.4, 8.6), rot_matrix(-12, 0, 0)), rock, 1.0), k=0.0)
    for x, y, z, a, b, c, yaw in ((-3.6, 6.0, 7.4, 2.6, 2.2, 2.2, 20), (3.2, 9.4, 7.8, 2.3, 2.6, 2.4, -30),
                                  (0.6, 4.4, 8.6, 1.9, 1.7, 1.7, 45), (-4.4, 11.4, 4.8, 2.4, 2.0, 2.0, 60),
                                  (6.0, 5.2, 4.6, 2.0, 2.3, 2.0, 10)):
        f.add(Displace(Ellipsoid((x, y, W + z), (a, b, c), rot_matrix(8, -6, yaw)), rock, 1.0), k=0.5)  # skerries
    f.add(Ellipsoid((0, 0.6, W + 1.2), (6.6, 5.2, 4.6)), k=2.0)  # head
    eyes = []
    for sx in (-1, 1):
        ec = np.array([sx * 3.9, -2.9, W + 3.1])
        f.add(Ellipsoid(ec, (2.3, 2.1, 2.3)), k=0.8)
        eyes.append(ec)
    # ---- seaweed fronds draped from the lumps down to the water
    t_weed = config.fdm_pick(0.65, 1.05)
    core = np.array([0.0, 7.0, W + 1.0])
    weeds = []
    for j, az in enumerate((12, 48, 82, 112, 142, 172, 205, 232, 308, 338, 68, 258)):
        a = math.radians(az + rng.uniform(-6, 6))
        ph0 = rng.uniform(0.85, 1.25) if j < 10 else 1.45
        phase = rng.uniform(0, 6.3)
        line = []
        for u in np.linspace(0, 1, 22):
            ph = ph0 * (1 - u) + 0.02 * u
            aa = a + 0.13 * math.sin(u * 11 + phase)
            dv = np.array([math.cos(aa) * math.cos(ph), math.sin(aa) * math.cos(ph), math.sin(ph)])
            p = f.surface_point(core, dv, t_max=16.0)
            if p is not None:
                line.append((p + dv * 0.2, dv))
        weeds.append(line)
    for line in weeds:
        for i, ((p, n), (q, _)) in enumerate(zip(line[:-1], line[1:])):
            if np.linalg.norm(q - p) > 3.5:
                continue
            side = _n(np.cross(q - p, n))
            f.add(FlatCone(p, q, 0.46, 0.46, t_weed, side=side, rr=0.3 * t_weed), k=0.08)
            if i % 4 == 2:  # leaf bladder off the strand
                sg = 1 if i % 8 == 2 else -1
                tip = p + side * sg * 1.2 + _n(q - p) * 0.9 + n * 0.1
                f.add(FlatCone(p, tip, 0.35, rf(0.25), t_weed, side=_n(np.cross(tip - p, n)), rr=0.3 * t_weed), k=0.08)
    # ---- eyes: a bulging eyeball under a heavy lid, with a horizontal slit pupil
    for sx, ec in zip((-1, 1), eyes):
        o = _n(np.array([sx * 0.45, -0.88, 0.1]))
        uo = _n(np.cross(ZV, o))
        vo = np.cross(o, uo)
        Re = np.stack([uo, o, vo], 1)
        p = f.surface_point(ec, o, t_max=5.0)
        if p is None:
            continue
        c = p - o * 0.45
        f.add(Sphere(c, 1.75), k=0.15)
        tilt = math.radians(16 * sx)  # lid slants down toward the middle
        lv = _n(vo * math.cos(tilt) - uo * math.sin(tilt) - o * 0.55)  # lid drawn back off the front

        def lid(X, Y, Z, c=c, lv=lv):
            px, py, pz = X - c[0], Y - c[1], Z - c[2]
            r = np.sqrt(px * px + py * py + pz * pz)
            return np.maximum(r - 2.15, 0.6 - (px * lv[0] + py * lv[1] + pz * lv[2]))
        f.add(Func(lid, c - 2.4, c + 2.4), k=0.15)
        f.sub(Box(c + o * 1.75 - vo * 0.15, (1.15, 0.6, config.fdm_pick(0.34, 0.45)), 0.12, Re), k=0.08)
    # ---- the longship and the two arms that crush it
    S = Ship((0.0, -8.0, H + 20.0), rot_matrix(5, -26, 13))
    ship_parts(f, S)
    crack_ship(f, S)
    tubes = []
    for sx in (-1, 1):
        pts, i0, i1 = raised_arm(sx, S, H, W)
        r, s = radii(pts, 2.5, config.r_haft(0.55))
        r = np.interp(s, [0, s[i0] * 0.6, s[i0], s[i1], s[-1]], [2.4, 1.85, 1.3, 1.0, config.r_haft(0.5)])
        add_arm(f, pts, r)

        def inward(i, sx=sx, pts=pts, i0=i0, i1=i1):
            if i0 - 4 <= i <= i1 + 4:
                return None  # wound against the hull
            return np.array([-sx * 0.6, -0.8, 0.0])
        suckers(f, pts, r, s, W, inward)
        tubes.append((pts, r))
    # ---- the thrashing arms
    specs = [([(6.0, 1.0, -3), (10.5, 0.0, 4.0), (14.5, -1.0, 6.4), (18.0, -3.0, 1.0), (18.4, -6.5, -2.4), (16.4, -10.5, 0.2)], (-1, -0.5), 1.7, 1.9),
             ([(-6.0, 3.0, -3), (-10.5, 4.0, 4.5), (-15.0, 4.0, 7.2), (-19.2, 2.0, 1.0), (-19.0, -3.0, -2.4), (-16.0, -7.5, 0.5)], (0.6, -1), 1.8, 1.9),
             ([(5.0, 9.0, -3), (10.0, 11.5, 3.6), (13.0, 13.5, 4.6), (13.0, 17.0, -1.5), (9.0, 19.0, -2.4), (5.0, 19.0, 0.2)], (-1, 0.0), 1.5, 1.7),
             ([(-5.0, 10.0, -3), (-9.0, 13.5, 4.0), (-9.5, 17.0, 3.6), (-5.0, 19.4, -2.4), (0.0, 20.0, -2.0), (1.6, 18.5, -1.6)], (-0.2, -1), 0.1, 1.6),
             ([(-3.0, -1.0, -3), (-7.0, -8.0, 1.6), (-8.0, -12.5, 2.8), (-5.0, -16.5, -1.5), (0.0, -17.8, -2.2), (4.6, -16.8, 0.0)], (1, 0.25), 1.5, 1.7)]
    for k, (path, td, crad, r0) in enumerate(specs):
        if k == 3:  # the back arm only arches
            pts = catmull([np.array([x, y, W + z]) for x, y, z in path[:5]], per=9)
        else:
            pts = arch_arm(path, td, crad, W)
        r, s = radii(pts, r0, config.r_haft(0.5))
        add_arm(f, pts, r)

        def inward(i, pts=pts):
            acc = pts[i + 1] - 2 * pts[i] + pts[i - 1]
            if np.linalg.norm(acc) < 1e-5:
                return None
            return _n(acc) + np.array([0, -0.5, 0.0])
        suckers(f, pts, r, s, W, inward)
        tubes.append((pts, r))
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2)
                     - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:  # drop stray specks left by the sucker hollows and the break
        big = [p for p in parts if p.volume() > 0.5]
        dropped = [p.volume() for p in parts if p.volume() <= 0.5]
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in big), round(sum(dropped), 2))
        m = big[0]
        for p in big[1:]:
            m = m + p
    HEAD_TOP = float(m.bounding_box()[5] - H)
    # ---- the sea, with foam rings and splashes
    sea = sea_field(H, R_top, W, seed, rng, tubes, crests=18)
    nf = Noise3(0.5, seed + 4)
    splash = lambda X, Y, Z: 0.15 * nf(X, Y, Z)  # noqa: E731
    for pts, r in tubes:
        for i in range(1, len(pts)):
            a, b = pts[i - 1], pts[i]
            if (a[2] - W) * (b[2] - W) >= 0 or r[i] < 0.9:
                continue
            q = a + (b - a) * (W - a[2]) / (b[2] - a[2])
            for th in rng.uniform(0, 2 * math.pi) + np.arange(5) * 1.26:
                d = np.array([math.cos(th), math.sin(th), 0])
                c = q + d * (r[i] + 0.8)
                if np.hypot(c[0], c[1]) > R_top - 2.0:
                    continue
                tip = c + d * 0.7 + ZV * rng.uniform(0.6, 1.3)
                sea.add(Displace(Cone(c - ZV * 0.3, tip, 0.75, rf(0.32)), splash, 0.15), k=0.3)
                sea.add(Sphere(tip, rf(0.42)), k=0.2)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + sea.to_manifold() + m


def measure_height(m):
    """Top of the highest raised arm above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kraken.py",
#  "items": [
#   {"id": "detail:kraken", "name": "Kraken", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/kraken.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["monstrosity"],
#     "environment": ["coast", "water"],
#     "features": ["crushed longship", "giant octopus", "seaweed growths", "skerry-like back", "suckers", "tentacles raised high", "waves"],
#     "origin": ["norse"],
#     "pose": ["surfacing and crushing a longship in two raised arms"],
#     "race": ["kraken"],
#     "role": ["ship-sinker of the deep"],
#     "weapons": ["beak", "tentacles"]}}
#  ]}
# ///
