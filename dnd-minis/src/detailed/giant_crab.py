"""Giant Crab, Medium, 25 mm base: a shore crab straddling a tide pool, its crusher claw raised and open and the
cutter claw reaching low across the front.

Detail pass:
- Shell: one modelled carapace (`_Shell`) with toothed margins, raised regions that meet in grooves, and granules
  that thin out towards the back; closed mouthparts, stalked eyes in notched orbits, curled antennae.
- Claws: swollen palms with a wrist collar, granule rows, hinge pins, hooked fingers and peg teeth.
- Legs: arched, with the knees above the shell; spined upper edges, grooved faces, curved points planted on the sand.
- Base: rippled wet sand, a tide pool, a starfish, kelp, and a barnacled rock under the right hind leg.

`_chela`, `_seg` and `_walking_leg` are the earlier limb helpers, still used by the Chuul, the Glabrezu and the
Bake-kani.

Engraved with the name and hit points. Conventions: millimetres, Z up, faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, rot_matrix
from detailed.imp import _Limb
from detailed.undead import HardUnion, Tube, spline

META = {"name": "Giant Crab", "diam": 25.0, "size": "M", "height": 14.4, "color": (176, 104, 74)}
TAGS = {"category": "monster", "race": "giant crab", "creature_type": "beast", "role": "animal", "weapons": [],
        "gear": ["rock", "tide pool", "starfish", "kelp", "barnacles", "pebbles"], "armor": "none", "features": ["shell", "pincers",
        "many legs"], "pose": "rearing"}


def _rf(r):
    return config.r_feature(r)


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _seg(ops, a, b, w, dep, up, k=0.12, waist=0.82, swell=0.5, rmin=None):
    """Podomere from a to b: laterally compressed (half-depth dep along up, half-width w across it), swelling
    to its widest at `swell` and narrowing to a waist at each articulation, so consecutive segments meet in a
    pinched joint rather than a ball."""
    prof = [(0.0, w * waist, dep * waist, 0.0), (swell, w, dep, 0.0), (1.0, w * waist * 0.92, dep * waist * 0.92, 0.0)]
    ops.add(_Limb(a, b, up, prof, rmin=rmin), k)


def _finger(ops, root, dd, nn, length, r0, curl, flat=None, k=0.2):
    """Claw finger from root along dd: one swept section (no joint rings), compressed across nn x dd and deep
    along nn, thick for most of its length and then drawn to a point (the minimum feature on FDM); curl (mm)
    bends the tip toward nn. Returns points along the cutting edge's centre line."""
    tip = config.fdm_pick(0.17, 0.5)
    flat = config.fdm_pick(0.62, 0.9) if flat is None else flat
    ts = np.linspace(0.0, 1.0, 8)
    rs = tip + (r0 - tip) * (1 - ts) ** 0.55
    off = curl * ts ** 2.2
    prof = [(t, r * flat, r, o) for t, r, o in zip(ts, rs, off)]
    ops.add(_Limb(root, root + dd * length, nn, prof, rmin=config.fdm_pick(0.16, 0.5)), k)
    return np.array([root + dd * length * t + nn * o for t, o in zip(ts, off)])


def _chela(ops, det, wrist, d, up, palm_len, palm_r, finger_len, open_deg, rng):
    """Claw: palm along d from wrist, fixed finger on the -up side, dactyl hinged on the +up side and opened
    by open_deg. Teeth go into det (so they sit on the finished fingers)."""
    d = _n(d)
    up = _n(up - np.dot(up, d) * d)
    s = np.cross(d, up)
    Rm = np.stack([s, up, d], 1)
    # palm (propodus): tall, laterally compressed and box-like, its upper and lower margins keeled, swelling
    # from the wrist to its deepest just before the fingers
    end = wrist + d * palm_len
    # (_Limb closes in a cap of radius min(w, d) beyond its end: stop short so the cap does not swallow the fingers)
    ops.add(_Limb(wrist - d * 0.15, end - d * palm_r * 0.5, up, [(0.0, palm_r * 0.5, palm_r * 0.72, 0.0),
                                             (0.55, palm_r * 0.66, palm_r * 1.12, 0.0),
                                             (1.0, palm_r * 0.6, palm_r * 1.05, -palm_r * 0.08)]), 0.3)
    for sg in (-1, 1):  # keels along the upper and lower margins
        ops.add(Cone(wrist + d * palm_len * 0.15 + up * sg * palm_r * 0.68, end - d * 0.2 + up * sg * palm_r * 0.95,
                     _rf(0.22), _rf(0.26)), 0.25)

    def finger(root, ang, sign, rr):
        a = math.radians(ang)
        dd = d * math.cos(a) + up * math.sin(a)
        nn = -d * math.sin(a) + up * math.cos(a)  # normal toward the dactyl side
        pts = _finger(ops, root, dd, nn, finger_len * 1.15, rr, -sign * 0.26 * finger_len)   # tips hook together
        return pts[1:-1], nn
    fixed, n_fix = finger(end - up * palm_r * 0.5 - d * 0.35, -6, -1, palm_r * 0.52)
    dact, n_dac = finger(end + up * palm_r * 0.46 - d * 0.35, open_deg, 1, palm_r * 0.48)
    # hinge knuckle (the dactyl's articulation, a low boss rather than a ball)
    ops.add(Ellipsoid(end + up * palm_r * 0.42 - d * 0.35, (palm_r * 0.45, palm_r * 0.36, palm_r * 0.4), Rm), 0.2)
    # teeth on the cutting edges (fixed finger edge faces +n_fix, dactyl edge faces -n_dac)
    rt = config.fdm_pick(0.3, 0.5)
    for pts, nn, sgn in ((fixed, n_fix, 1), (dact, n_dac, -1)):
        for i in range(0, len(pts) - 1):
            t = (i + 1) / 7.0
            r_here = 0.17 + (palm_r * 0.5 - 0.17) * (1 - t) ** 0.55
            c = pts[i] + nn * sgn * (r_here * 0.75)
            # low, blunt molariform tubercles, largest near the base of the finger
            det.append(("add", Ellipsoid(c, (rt * 0.8, rt * (1.2 if i in (0, 1) else 0.95), rt * 1.1),
                                         np.stack([np.cross(nn, _n(pts[i + 1] - pts[i])), nn, _n(pts[i + 1] - pts[i])], 1)), 0.06))
    return fixed, dact


def _walking_leg(ops, det, root, tip, knee_h, up_axis, r0, H):
    """Four-segment walking leg from body root to a pointed dactyl planted at tip."""
    root, tip = np.asarray(root, float), np.asarray(tip, float)
    out = _n((tip - root) * np.array([1, 1, 0]))
    L = np.linalg.norm((tip - root)[:2])
    knee = root + out * 0.46 * L
    knee[2] = knee_h
    carp = root + out * 0.6 * L
    carp[2] = knee_h - 0.35
    ankle = root + out * 0.8 * L
    ankle[2] = 0.45 * knee_h + 0.55 * tip[2] + 0.6
    # each podomere is compressed front-to-back (deep in the vertical plane of the leg, thin across it), as in
    # a shore crab: the leg reads slim from above and broad from the side; joints pinch in
    fl = config.fdm_pick(0.62, 0.95)
    pl = _n(np.cross(out, [0, 0, 1.0]))           # across the leg (its thin direction)

    def vup(a, b):
        e = _n(b - a)
        return _n(np.cross(e, pl))                # in the leg plane, square to the segment
    _seg(ops, root, knee, r0 * 1.0 * fl, r0 * 1.0, vup(root, knee), 0.3, waist=0.72, swell=0.45)   # merus: long and deep
    _seg(ops, knee, carp, r0 * 0.7 * fl, r0 * 0.72, vup(knee, carp), 0.08, waist=0.8)              # carpus: short
    _seg(ops, carp, ankle, r0 * 0.66 * fl, r0 * 0.7, vup(carp, ankle), 0.08, waist=0.82, swell=0.4)  # propodus
    # dactyl: a smooth, slightly curved, pointed claw to the ground
    mid = 0.5 * (ankle + tip) + out * 0.12 + np.array([0, 0, 0.2])
    rm = max(r0 * 0.4, config.r_haft(0.45))
    _seg(ops, ankle, mid, max(r0 * 0.5, rm) * fl, max(r0 * 0.5, rm), vup(ankle, mid), 0.08, waist=0.9, swell=0.2,
         rmin=config.r_haft(0.45) * fl)
    ops.add(Cone(mid, tip + np.array([0, 0, 0.15]), rm * 0.9, config.r_haft(0.45)), 0.1)
    # a row of small spines along the top of the merus
    if not config.FDM:
        for t in (0.35, 0.55, 0.75):
            p = root + (knee - root) * t + np.array([0, 0, r0 * 0.6])
            det.append(("add", Cone(p - np.array([0, 0, 0.1]), p + out * 0.25 + np.array([0, 0, 0.35]),
                                    0.3, 0.3), 0.05))
    return knee


def _barnacle(ops, p, nrm, r):
    """Volcano-shaped barnacle with an opening at the top."""
    nrm = _n(nrm)
    h = r * 0.55
    ops.append(("add", Cone(p - nrm * 0.2, p + nrm * h, r * 1.15, r * 0.72), 0.15))
    if not config.FDM:
        ops.append(("sub", Ellipsoid(p + nrm * (h + r * 0.75), (r * 0.42, r * 0.42, r * 0.42)), 0.08))


# ------------------------------------------------------------------ carapace
class _Shell(Func):
    """Carapace: a lens whose outline R(angle) carries the frontal lobes and the anterolateral teeth, its top
    raised into the regions of a real crab shell (gastric, cardiac, intestinal, branchial, hepatic), which meet
    in grooves. Local x is lateral, y runs back; pitch tilts the front down."""

    # outline: angle from the front (degrees) -> radius
    OUT = [(0, 4.0), (7, 4.4), (13, 4.0), (19, 4.6), (24, 4.05), (30, 4.2), (36, 5.0), (39, 4.35), (47, 5.5),
           (50, 4.7), (58, 6.0), (61, 5.1), (69, 6.5), (72, 5.5), (81, 7.2), (86, 5.95), (100, 5.7), (120, 5.1),
           (140, 4.55), (160, 4.2), (180, 4.1)]
    # regions: x, y, half-width, half-length, height
    REG = [(0.0, -1.5, 2.3, 2.0, 0.55), (0.0, 1.55, 1.45, 1.45, 0.55), (0.0, 3.3, 1.9, 0.8, 0.35), (2.5, -2.9, 1.3, 1.0, 0.36),
           (3.9, -1.25, 1.7, 1.2, 0.42), (3.3, 1.0, 2.35, 1.75, 0.55), (2.7, 2.9, 1.6, 1.0, 0.4)]

    def __init__(self, c, M, seed, s=1.0):
        self.c, self.M, self.s = np.asarray(c, float), np.asarray(M, float), float(s)
        self.nz = Noise3(0.95, seed)
        a, r = zip(*self.OUT)
        self.oa, self.orr = np.radians(a), np.asarray(r)
        rng = np.random.default_rng(seed)
        # granules: densest towards the front margin, one size falling to the back
        g = []
        for _ in range(6000):
            if len(g) == config.fdm_pick(230, 60):
                break
            x, y = rng.uniform(-6, 6), rng.uniform(-4.4, 3.4)
            rho = math.hypot(x, y) / np.interp(math.atan2(abs(x), -y), self.oa, self.orr)
            q = config.fdm_pick(0.17, 0.42) * (1.15 - 0.07 * (y + 4))
            if rho > 0.8 or rng.uniform() > 0.2 + 0.8 * ((3.4 - y) / 7.8) ** 1.5:
                continue
            if all((x - gx) ** 2 + (y - gy) ** 2 > (1.25 * (q + gr)) ** 2 for gx, gy, gr in g):
                g.append((x, y, q))
        self.g = np.array(g)
        self.tree = cKDTree(self.g[:, :2])
        e = 7.8 * s
        super().__init__(self._d, self.c - e, self.c + e)

    def relief(self, x, y):
        ax = np.abs(x)
        h = np.zeros(np.shape(ax))
        for rx, ry, a, b, hh in self.REG:
            q = ((ax - rx) / a) ** 2 + ((y - ry) / b) ** 2
            h = np.maximum(h, hh * np.clip(1 - q * q, 0, None) ** 0.6)
        d, i = self.tree.query(np.stack([np.ravel(x), np.ravel(y)], 1))
        q = self.g[i, 2]
        gr = config.fdm_pick(0.8, 0.45) * q * np.sqrt(np.clip(1 - (d / q) ** 2, 0, None))
        return h + gr.reshape(np.shape(x))

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy, dz = (X - self.c[0]) / self.s, (Y - self.c[1]) / self.s, (Z - self.c[2]) / self.s
        M = self.M
        x, y, z = (M[0, i] * dx + M[1, i] * dy + M[2, i] * dz for i in range(3))
        r = np.sqrt(x * x + y * y)
        R = np.interp(np.arctan2(np.abs(x), -y), self.oa, self.orr)
        q = (r / R) ** 2
        hz = np.where(z > 0, 2.15, 1.5)
        k0 = np.sqrt(q ** 1.9 + (z / hz) ** 2) + 1e-9
        k1 = np.sqrt((r / R ** 2) ** 2 + (z / hz ** 2) ** 2) + 1e-9
        d = k0 * (k0 - 1) / k1
        near = (np.abs(d) < 1.2) & (z > 0)
        if near.any():
            f = np.clip((1 - np.sqrt(q[near])) / 0.12, 0, 1)
            d = d.copy()
            d[near] -= (self.relief(x[near], y[near]) * f + 0.05 * self.nz(x[near], y[near], z[near]))
        return 0.62 * d * self.s


def _rtube(pts, rs, n=6):
    """Seamless tube through pts, its radius interpolated along rs."""
    Q = np.array(spline([np.asarray(p, float) for p in pts], n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def _hook(root, d, up, length, r0, curl, keel=0.16):
    """Claw finger: one curved section, deep at the root, drawn to a hooked point, curling toward up.
    Returns (primitive, [(edge point, along, radius)])."""
    tip = config.fdm_pick(0.29, 0.55)
    ts = np.linspace(0, 1, 10)
    rs = tip + (r0 - tip) * (1 - ts ** 1.5) ** 0.8
    off = curl * length * ts ** 2.3 - 0.10 * length * np.sin(math.pi * ts)
    prof = [(t, max(r * 0.74, tip), r, o) for t, r, o in zip(ts, rs, off)]
    P = np.array([root + d * length * t + up * o for t, o in zip(ts, off)])
    edge = []
    for i in range(1, 8):
        al = _n(P[i + 1] - P[i - 1])
        inw = _n(up - al * (up @ al))
        edge.append((P[i] + inw * rs[i] * 0.86, al, inw, rs[i]))
    prof[-1] = (1.0, tip * 0.6, tip * 0.6, off[-1])
    point = _rtube(P[5:], [rs[5] * 0.7, rs[7] * 0.85, tip * 1.05, tip * 0.8], 3)  # keeps the bent tip full
    return HardUnion([_Limb(root, root + d * length, up, prof, rmin=tip * 0.6), point]), edge


def _claw(ops, det, wrist, d, up, size, finger_len, open_deg, seed):
    """Cheliped hand: a swollen palm (rounded outside, flat inside) with a keeled upper margin and rows of
    granules; an immovable finger below and a hinged finger above with peg teeth that shrink to the tip."""
    d = _n(d)
    up = _n(up - (up @ d) * d)
    s = np.cross(d, up)
    L = 2.5 * size
    prof = [(0.0, 0.62 * size, 0.7 * size, 0.0), (0.3, 0.92 * size, 1.15 * size, 0.02), (0.68, 1.0 * size, 1.36 * size, 0.0),
            (1.0, 0.7 * size, 1.12 * size, -0.05 * size)]
    ops.add(_Limb(wrist, wrist + d * L, up, prof), 0.12)
    ops.add(_Limb(wrist - d * 0.45 * size, wrist + d * 0.3 * size, up, [(0, 0.5 * size, 0.55 * size, 0), (0.5, 0.62 * size, 0.7 * size, 0),
                                                                        (1, 0.5 * size, 0.55 * size, 0)]), 0.1)  # collar at the wrist
    end = wrist + d * L
    a = math.radians(open_deg)
    fd = _n(d * math.cos(0.12) - up * math.sin(0.12))
    fn = _n(up - fd * (up @ fd))
    dd = d * math.cos(a) + up * math.sin(a)
    dn = d * math.sin(a) - up * math.cos(a)
    fix, e1 = _hook(end - up * 0.52 * size - d * 0.75 * size, fd, fn, finger_len + 0.75 * size, 0.72 * size, 0.16)
    mov, e2 = _hook(end + up * 0.62 * size - d * 0.45 * size, dd, dn, finger_len + 0.45 * size, 0.62 * size, 0.2)
    ops.add(fix, 0.25)
    ops.add(mov, 0.06)
    for sg in (-1, 1):  # hinge pins either side of the moving finger
        ops.add(Ellipsoid(end + up * 0.62 * size - d * 0.4 * size + s * sg * 0.42 * size, np.array([0.3, 0.3, 0.3]) * size), 0.06)
    rt = config.fdm_pick(0.2, 0.42)
    for e in (e1, e2):
        for i, (p, al, inw, r) in enumerate(e):
            if config.FDM and i % 2:
                continue
            q = max(rt, 0.34 * size * (1 - 0.11 * i)) * (1.0 if i != 2 else 1.25)
            det.append(("add", Ellipsoid(p, (q * 0.85, q * 1.05, q * 0.95), np.stack([np.cross(inw, al), inw, al], 1)), 0.05))
    # granules in rows along the outer face and the upper keel
    rng = np.random.default_rng(seed)
    q = config.fdm_pick(0.2, 0.45)
    for row, (e, sg) in enumerate(((0.95, 1), (0.95, -1), (0.4, 1), (0.4, -1), (-0.1, 1), (-0.1, -1))):
        for t in np.arange(0.12, 0.95, config.fdm_pick(0.13, 0.3)):
            v = _n(up * e + s * sg * (0.22 if e > 0.9 else 0.95))
            det.append(("spot", (wrist + d * L * (t + rng.uniform(-0.03, 0.03)), v, q * (1.35 if e > 0.9 else 1.0)), 0.05))
    return end


def _leg(ops, det, root, knee, tip, r0, seed):
    """Walking leg: long flat merus with a spined upper edge, short carpus, grooved propodus, curved dactyl."""
    root, knee, tip = (np.asarray(p, float) for p in (root, knee, tip))
    out = _n((tip - root) * np.array([1, 1, 0]))
    zz = np.array([0, 0, 1.0])
    carp = knee + out * 1.15 * r0 * 1.2 + zz * (-0.55 * r0)
    ank = carp + (tip - carp) * 0.55 + out * 0.5 * r0 + zz * 0.35
    fl = config.fdm_pick(0.62, 0.9)
    mid = ank + (tip - ank) * 0.5 + out * 0.22

    def up(a, b):
        e = _n(b - a)
        v = zz * 0.8 + out * 0.6
        return _n(v - e * (v @ e))

    def seg(a, b, ra, rm, rb, tm, k):
        ops.add(_Limb(a, b, up(a, b), [(0, ra * fl, ra, 0), (0.1, ra * 1.12 * fl, ra * 1.12, 0), (tm, rm * fl, rm, 0),
                                       (0.88, rb * fl, rb, 0), (1, rb * 1.1 * fl, rb * 1.1, 0)], rmin=config.fdm_pick(0.3, 0.5)), k)
    seg(root, knee, 0.72 * r0, 1.05 * r0, 0.72 * r0, 0.42, 0.15)
    seg(knee, carp, 0.62 * r0, 0.78 * r0, 0.7 * r0, 0.6, 0.05)
    seg(carp, ank, 0.58 * r0, 0.72 * r0, 0.5 * r0, 0.4, 0.05)
    rt = config.fdm_pick(0.3, 0.5)
    ops.add(_rtube([ank, mid, tip], [max(0.5 * r0, rt), max(0.42 * r0, rt), rt]), 0.05)
    u = up(root, knee)
    for t in (0.3, 0.48, 0.66, 0.84):  # spines along the upper edge of the merus
        if config.FDM and t in (0.3, 0.66):
            continue
        p = root + (knee - root) * t + u * r0 * 0.82
        det.append(("add", _rtube([p, p + u * 0.62 + out * 0.42], [_rf(0.42), config.fdm_pick(0.24, 0.5)], 2), 0.12))
    n = np.cross(_n(ank - carp), up(carp, ank))
    for sg in (-1, 1):  # lengthwise groove on both faces of the propodus and the merus
        for a, b, r in ((carp, ank, 0.62 * r0), (root, knee, 0.95 * r0)):
            o = n * sg * r * fl * 1.12
            det.append(("sub", Cone(a + (b - a) * 0.25 + o, a + (b - a) * 0.8 + o, 0.14), 0.08))
    return carp


def _shore(H, R_top, seed):
    """Wet sand with wind-rippled ridges, a tide pool cut into it, and a beach that thins out at the rim."""
    nz, fine = Noise3(3.4, seed + 5), Noise3(0.55, seed + 6)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        n = nz(X, Y, Z * 0)
        h = 0.55 + 0.25 * n
        ph = 2.5 * (0.3 * X + 0.95 * Y + 1.9 * n)
        rip = 0.5 + 0.5 * np.sin(ph + 0.45 * np.sin(ph))
        pool = np.sqrt(((X - 5.4) / 3.4) ** 2 + ((Y + 6.2) / 2.5) ** 2) + 0.18 * n
        w = np.clip((pool - 1.0) / 0.25, 0, 1)
        rim = 0.22 * np.exp(-((pool - 1.18) / 0.16) ** 2)
        ring = 0.05 * np.sin(9.0 * pool) * (1 - w)  # rings on the water
        h = (h + 0.2 * rip * np.clip(0.75 + 1.2 * n, 0, 1) + rim + 0.03 * fine(X, Y, Z * 0)) * w + (0.34 + ring) * (1 - w)
        h = h * np.clip((R_top - 0.25 - np.sqrt(X * X + Y * Y)) / 1.1, 0, 1) ** 0.6
        return (Z - H - h) * 0.75
    return Func(fn, (-R_top, -R_top, H - 0.5), (R_top, R_top, H + 1.6))


def _starfish(ops, det, c, R, seed):
    """Five tapering arms with a beaded midline, draped over whatever lies under them."""
    rng = np.random.default_rng(seed)
    for i in range(5):
        a = math.radians(72 * i + rng.uniform(-9, 9))
        b = a + rng.uniform(-0.35, 0.35)
        p1 = c + R @ np.array([math.cos(a) * 1.0, math.sin(a) * 1.0, 0.0])
        p2 = p1 + R @ np.array([math.cos(b) * 1.05, math.sin(b) * 1.05, -0.2])
        ops.add(_rtube([c, p1, p2], [0.62, 0.5, config.fdm_pick(0.34, 0.55)]), 0.18)
        for t in np.arange(0.15, 1.0, config.fdm_pick(0.2, 0.45)):
            q = c + (p1 - c) * min(2 * t, 1) + (p2 - p1) * max(2 * t - 1, 0)
            det.append(("spot", (q, R[:, 2], config.fdm_pick(0.16, 0.42)), 0.04))


def _kelp(ops, pts, w, seed):
    """Wavy strap of kelp lying on the sand, with a midrib."""
    Q = np.array(spline([np.asarray(p, float) for p in pts], 7))
    zz = np.array([0, 0, 1.0])
    slabs = []
    for i in range(len(Q) - 1):
        e = _n(Q[i + 1] - Q[i])
        sd = _n(np.cross(e, zz))
        t = i / (len(Q) - 1)
        ww = w * math.sin(math.pi * min(0.12 + 0.95 * t, 1.0)) ** 0.6 + 0.22
        roll = 0.35 * math.sin(i * 1.15 + seed)
        sd2 = sd * math.cos(roll) + zz * math.sin(roll)
        slabs.append(Ellipsoid((Q[i] + Q[i + 1]) / 2, (ww, config.fdm_pick(0.44, 0.62), np.linalg.norm(Q[i + 1] - Q[i]) * 0.95 + 0.2),
                               np.stack([sd2, np.cross(e, sd2), e], 1)))
    ops.add(HardUnion(slabs), 0.08)
    ops.add(_rtube(Q + zz * 0.25, [0.24, 0.3, 0.24], 1), 0.1)


def build(seed=23):
    global FIG_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    f = Field((-R - 0.6, -R - 0.6, H - 0.7), (R + 0.6, R + 0.6, H + 15.5), config.vox(0.094))
    det, ops = [], OpList()
    zz = np.array([0, 0, 1.0])
    cc = np.array([0.0, 1.7, H + 4.5])  # carapace centre
    M = rot_matrix(9, 4, 0)  # rears: the front is lifted, the right side a little higher
    W = lambda x, y, z: cc + M @ np.array([x, y, z], float)  # noqa: E731

    # ---- shell and underside
    s = 0.98
    ops.add(_Shell(cc, M, seed + 1, s), 0.0)
    ops.add(Ellipsoid(W(0, 0.1, -1.5), (4.3, 3.4, 1.35), M), 0.35)  # sternum
    ops.add(Ellipsoid(W(0, 2.6, -1.7), (1.6, 1.5, 1.05), M), 0.3)  # folded abdomen
    for sx in (-1, 1):  # third maxillipeds: two broad plates closed like doors under the front
        ops.add(Ellipsoid(W(sx * 0.68, -3.45, -0.95), (0.62, 0.42, 1.05), M @ rot_matrix(-16, 0, 0)), 0.1)
        ops.add(Ellipsoid(W(sx * 0.62, -3.75, -0.2), (0.42, 0.36, 0.42), M), 0.08)
        ops.add(Ellipsoid(W(sx * 2.4, -2.9, -0.8), (1.5, 0.75, 0.9), M @ rot_matrix(0, 0, sx * 28)), 0.35)  # pterygostome
    f.apply_ops(ops.ops)

    # ---- eyes on stalks standing out of notched orbits, antennae
    ops = OpList()
    for sx in (-1, 1):
        o = W(sx * 1.75, -3.95, 0.35)
        ops.sub(Ellipsoid(o + (0, -0.1, 0.3), (0.72, 0.8, 0.6), M), 0.12)
        e = W(sx * 2.0, -4.35, 1.65)
        ops.add(_rtube([W(sx * 1.6, -3.4, 0.1), W(sx * 1.85, -4.1, 0.75), e], [0.46, 0.38, 0.44]), 0.08)
        ops.add(Ellipsoid(e + zz * 0.15, (0.68, 0.62, 0.78), M @ rot_matrix(0, sx * 14, 0)), 0.04)
        rr = config.fdm_pick(0.35, 0.56)
        ops.add(_rtube([W(sx * 0.55, -3.9, 0.05), W(sx * 0.75, -4.7, 0.5), W(sx * 1.15, -5.2, 1.3), W(sx * 1.0, -5.3, 2.0)], [rr * 1.15, rr, rr, rr]), 0.06)
    f.apply_ops(ops.ops)

    # ---- walking legs: knees above the shell, tips planted round the rim
    ops = OpList()
    KN = [(-24, 7.7, 6.9, 10.8), (3, 8.1, 7.6, 11.0), (29, 7.7, 7.3, 11.0), (58, 6.9, 6.3, 10.8)]  # angle, knee r, knee z, tip r
    rock = np.array([-5.0, 7.2, H + 0.9])
    for sx in (-1, 1):
        for i, (ang, kr, kz, tr) in enumerate(KN):
            a = math.radians(ang)
            dv = np.array([sx * math.cos(a), math.sin(a), 0.0])
            root = W(sx * (3.7 - 0.25 * abs(i - 1)), -1.3 + 1.35 * i, -1.35)
            kn = np.array([dv[0] * kr, 1.2 + dv[1] * kr * 0.9, H + kz - (0.35 if sx > 0 else 0.0)])
            tp = np.array([dv[0] * tr, 0.7 + dv[1] * tr * 0.93, H + 0.45])
            tp[:2] *= min(1.0, 10.7 / np.linalg.norm(tp[:2]))
            if sx < 0 and i == 3:
                tp = rock + np.array([-0.3, 0.6, 1.5])
            _leg(ops, det, root, kn, tp, 1.0 - 0.05 * i, seed + i)
    # ---- claws: the crusher raised and open, the cutter low and forward
    sh, el, wr = W(-3.5, -2.6, -0.8), np.array([-6.9, -4.1, H + 5.6]), np.array([-6.7, -5.4, H + 7.4])
    ops.add(_Limb(sh, el, zz, [(0, 0.8, 0.95, 0), (0.5, 0.95, 1.2, 0), (1, 0.75, 0.85, 0)]), 0.25)
    ops.add(_Limb(el, wr, (-1, 0, 0.3), [(0, 0.75, 0.8, 0), (0.55, 1.05, 1.15, 0.1), (1, 0.75, 0.8, 0)]), 0.08)
    for q in ((-0.95, 0.1, 0.15), (-0.8, -0.55, 0.55)):
        p = (el + wr) / 2 + np.array(q) * 0.9
        det.append(("add", Cone(p, p + _n(q) * 0.75, 0.45, config.fdm_pick(0.3, 0.52)), 0.08))
    _claw(ops, det, wr, np.array([0.52, -0.18, 0.84]), np.array([0.6, -0.55, -0.3]), 1.55, 3.7, 38, seed)
    sh, el, wr = W(3.5, -2.6, -0.9), np.array([6.8, -4.1, H + 3.9]), np.array([6.0, -6.2, H + 3.6])
    ops.add(_Limb(sh, el, zz, [(0, 0.75, 0.85, 0), (0.5, 0.85, 1.05, 0), (1, 0.7, 0.75, 0)]), 0.25)
    ops.add(_Limb(el, wr, (1, 0, 0.5), [(0, 0.68, 0.7, 0), (0.55, 0.95, 1.0, 0.1), (1, 0.68, 0.7, 0)]), 0.08)
    p = (el + wr) / 2 + np.array([0.75, -0.1, 0.35])
    det.append(("add", Cone(p, p + np.array([0.6, -0.2, 0.35]), 0.42, config.fdm_pick(0.3, 0.52)), 0.08))
    _claw(ops, det, wr, np.array([-0.93, -0.32, -0.2]), np.array([-0.15, -0.1, 1.0]), 1.25, 3.2, 26, seed + 1)
    f.apply_ops(ops.ops)

    # ---- shore: sand and tide pool, barnacled rock, starfish, kelp
    ops = OpList()
    ops.add(_shore(H, R_top, seed), 0.12)
    rough, fine = Noise3(1.5, seed + 1), Noise3(0.5, seed + 2)
    face = lambda X, Y, Z: 0.42 * rough(X, Y, Z) + 0.07 * fine(X, Y, Z)  # noqa: E731
    ops.add(Displace(Box(rock, np.array([2.1, 1.5, 1.6]), 0.5, rot_matrix(10, -14, 32)), face, 0.55), 0.12)
    ops.add(Displace(Box(rock + (3.3, 1.2, -0.4), np.array([1.2, 0.9, 0.9]), 0.35, rot_matrix(-8, 12, -20)), face, 0.55), 0.12)
    _starfish(ops, det, np.array([1.0, -8.9, H + 1.1]), rot_matrix(0, 0, 25), seed)
    _kelp(ops, [(9.4, 3.4, H + 0.8), (7.6, 5.6, H + 1.1), (5.2, 6.6, H + 0.95), (3.0, 8.6, H + 1.0), (0.4, 9.6, H + 0.8)], 0.85, 1.0)
    _kelp(ops, [(9.2, 3.0, H + 0.8), (8.0, 4.1, H + 1.3), (6.4, 7.9, H + 0.9)], 0.65, 2.0)
    for x, y, q in ((9.6, -2.2, 0.55), (-9.9, -2.4, 0.6), (-3.2, -9.6, 0.5), (-4.3, -8.9, 0.35), (8.9, -0.9, 0.4)):
        ops.add(Ellipsoid((x, y, H + 0.6), (q * 1.25, q, q * 0.75), rot_matrix(0, 0, x * 23)), 0.06)
    f.apply_ops(ops.ops)

    # ---- fine relief laid on the finished surface
    ops = OpList()
    for kind, p, k in det:
        if kind == "spot":
            c, v, q = p
            hit = f.surface_point(c, v, 3.0)
            if hit is not None:
                ops.add(Ellipsoid(hit - _n(v) * q * 0.35, (q, q, q)), k)
        else:
            (ops.add if kind == "add" else ops.sub)(p, k)
    rng = np.random.default_rng(seed + 9)
    b = []
    for x, y, q in ((2.9, 2.3, 0.62), (3.7, 1.5, 0.45), (2.1, 3.0, 0.42)):  # barnacles on the shell
        hit = f.surface_point(W(x, y, 0), M[:, 2], 4.0)
        if hit is not None:
            _barnacle(b, hit, M[:, 2], config.fdm_pick(q, max(q, 0.65)))
    for _ in range(12):
        v = _n(np.array([rng.uniform(-0.8, 1.0), rng.uniform(-1.0, 0.4), rng.uniform(0.2, 1.2)]))
        hit = f.surface_point(rock, v, 4.0)
        if hit is not None and hit[2] < H + 4:
            _barnacle(b, hit, v, rng.uniform(0.42, 0.68) if not config.FDM else 0.7)
    for kind, p, k in b:
        (ops.add if kind == "add" else ops.sub)(p, k)
    f.apply_ops(ops.ops)
    f.d -= config.fdm_pick(0.035, 0.1)  # grow thin edges over the minimum feature
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    # the shore stops inside the rim; only the figure may overhang it
    f.d = np.where((Z < H + 1.2), np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2)), f.d).astype(np.float32)
    fig = f.to_manifold()
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + fig
    FIG_TOP = out.bounding_box()[5] - H
    return out


FIG_TOP = None


def measure_height(m):
    return FIG_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_crab.py",
#  "items": [
#   {"id": "detail:giant_crab", "name": "Giant Crab", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 14.4, "preview": "dnd-minis/previews/detail/giant_crab.jpg", "hp": 13, "armor_class": 15, "challenge": 0.125, "stat_block": "Giant Crab (SRD 5.1)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast", "desert", "underdark", "water"],
#     "features": ["many legs", "pincers", "shell"],
#     "gear": ["barnacles", "kelp", "pebbles", "rock", "starfish", "tide pool"],
#     "pose": ["rearing"],
#     "race": ["giant crab"],
#     "role": ["animal"]}}
#  ]}
# ///
