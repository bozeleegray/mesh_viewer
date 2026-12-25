"""Beholder, Large, 50 mm base: the floating eye tyrant hovering over its hoard in an Underdark cavern,
leaning forward and glaring down with its great central eye, its fanged maw split in a wide grin,
ten eyestalks writhing off its crown in every direction, one of them loosing a disintegration ray
that is punching a hole through the shield of the last adventurer to come looking for its treasure.

Body: a slightly flattened sphere armoured in overlapping chitin plates (`ChitinBody`: a spherical
Voronoi of plates with sunk seams, a slight dome on each plate and a per-plate tilt so the trailing
edge of each stands proud of the next, shingle-fashion), fading into wrinkled, leathery flesh round
the eye and the mouth. A heavy bony ridge arches over the central eye; two healed gouges with
puckered edges scar the back.

Central eye: a large eyeball in a deep socket between a heavy upper lid and a lower lid (each a
shell hugging the eyeball, `LidCap`), both with rolled rims meeting at fleshy corners; the gaze turned
a little down and to its left, independent of the lids; a raised iris with radial striations and a
sunk limbus ring, a deep round pupil, and swollen veins running over the white from the corners.

Mouth: a wide, grinning maw across the lower front, its corners turned up, cut as a curved slot that
follows the body; rolled lips bunched into cheeks at the corners; an upper and a lower row of irregular, curved teeth with
longer fangs that overlap the lips; a grooved tongue lolling to one side over the lower lip, and
strings of drool between the jaws.

Eyestalks: ten ribbed stalks rising from fleshy collars on the crown, each a cubic curve that rises
off the body and then bends away in its own direction (forward over the brow, to the sides, behind,
and up), tapering to a flared neck and a small eye with its own lids, iris and pupil, each looking a
different way. One stalk on the left is bent down at the floor: its eye fires the ray.

Disintegration ray: a straight core beam wrapped by three helical strands, with four energy rings
along it, striking a round shield lying on the floor. Where it strikes, the shield has a ragged hole
with a scorched crater beneath, shards flung up round it and a ring of dust.

Base (rocky): an Underdark cavern floor. The beholder rests its underside on the snapped tip of a
fluted stalagmite (lopsided, broken flowstone bands, drip knobs, a lobed flowstone skirt and two
smaller sister stalagmites at its foot); a small iron-bound chest with a lock plate lies open at the
back left, heaped with coins, more coins spilling across the floor; the bones of an adventurer
(skull, ribs, long bones) and a dropped sword lie at the front right; a cluster of crystals, a clump of Underdark mushrooms,
low stalagmites and rubble round the edge.

The Beholder has no SRD stat block, so the base carries the name only.

Resolution: the body, eye and maw on a 0.13 mm voxel; the eyestalks on their own 0.16 mm field (the
collars at their roots hide the seam); the ray 0.14 mm; the floor dressing 0.18 mm (FDM: stalks
0.17 mm, floor 0.19 mm), to stay under the 900k triangle limit for Large figures. FDM also thickens
the chest walls and lid, the shield, the flowstone lobes and the stalagmite tips, and drops the
crumbling edge of the shield hole.

Conventions: millimetres, Z up, the beholder faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Prim, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.parts import bezier_tube_ops, bone_ops, rib_ops, sword_ops
from detailed.undead import skull_ops

META = {"name": "Beholder", "diam": 50.0, "size": "L", "height": 46.0, "color": (150, 116, 124)}
TAGS = {"category": "monster", "race": "beholder", "creature_type": "aberration", "role": "tyrant",
        "weapons": ["eye rays", "bite"], "gear": ["treasure chest", "coins", "shield", "sword", "bones"],
        "armor": "none",
        "features": ["central eye", "ten eyestalks", "fanged maw", "chitin plates", "floating", "eye ray"],
        "pose": "hovering over its hoard, firing a disintegration ray"}
HEAD_TOP = None

RAD = np.array([11.4, 11.0, 10.4])  # body semi-axes (local x side, y front-back, z up)


def _dir(az, el):
    """Local unit direction: az from the front (-Y) toward its left (+X), el up from the equator."""
    return np.array([math.sin(az) * math.cos(el), -math.cos(az) * math.cos(el), math.sin(el)])


def _surf(u):
    """Point of the body ellipsoid along local direction u, and the outward normal there."""
    u = _n(u)
    t = 1.0 / math.sqrt(float(np.sum((u / RAD) ** 2)))
    p = u * t
    return p, _n(p / RAD ** 2)


def _cubic(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def _cubic_d(c, t):
    return 3 * (1 - t) ** 2 * (c[1] - c[0]) + 6 * (1 - t) * t * (c[2] - c[1]) + 3 * t * t * (c[3] - c[2])


class ChitinBody(Prim):
    """The body ellipsoid with overlapping chitin plates displaced into its surface: seams sunk between
    the cells of a spherical Voronoi, each plate domed and tilted (trailing edge proud), fading into
    wrinkled flesh within the given cones round the eye and the mouth."""

    def __init__(self, c, R, rad, n_plates, seed, bare):
        self.c, self.R, self.rad = np.asarray(c, float), np.asarray(R, float), np.asarray(rad, float)
        self.ell = Ellipsoid(c, rad, R)
        rng = np.random.default_rng(seed)
        i = np.arange(n_plates) + 0.5
        phi = np.arccos(1 - 2 * i / n_plates)
        th = math.pi * (1 + 5 ** 0.5) * i
        s = np.stack([np.cos(th) * np.sin(phi), np.sin(th) * np.sin(phi), np.cos(phi)], 1)
        s += rng.normal(0, 0.09, s.shape)
        self.seeds = s / np.linalg.norm(s, axis=1, keepdims=True)
        self.tree = cKDTree(self.seeds)
        # each plate's tilt: the edge toward the back and bottom stands proud (scales lie back off the face)
        back = np.array([0.0, 1.0, -0.5])
        t = back - self.seeds * (self.seeds @ back)[:, None]
        self.tilt = t / (np.linalg.norm(t, axis=1, keepdims=True) + 1e-9)
        self.cell = math.sqrt(4 * math.pi / n_plates)
        self.bare = [(_n(d), math.cos(a0), math.cos(a1)) for d, a0, a1 in bare]  # (dir, cos inner, cos outer)
        self.noise_a, self.noise_b = Noise3(0.55, seed + 1), Noise3(1.6, seed + 2)

    def bbox(self):
        e = self.rad.max() + 0.8
        return self.c - e, self.c + e

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = self.ell(X, Y, Z).astype(np.float32)
        m = np.abs(d) < 1.3
        if not m.any():
            return d
        p = np.stack([X[m] - self.c[0], Y[m] - self.c[1], Z[m] - self.c[2]], 1) @ self.R  # to local
        q = p / self.rad
        q /= np.linalg.norm(q, axis=1, keepdims=True) + 1e-9
        dist, idx = self.tree.query(q, k=2)
        gap = dist[:, 1] - dist[:, 0]
        i0 = idx[:, 0]
        rel = q - self.seeds[i0]
        seam = 0.34 * np.clip(1.0 - gap / 0.05, 0.0, 1.0) ** 1.5
        dome = -0.14 * np.clip(1.0 - (dist[:, 0] / (0.62 * self.cell)) ** 2, 0.0, 1.0)
        tilt = -0.11 * np.clip(np.sum(rel * self.tilt[i0], 1) / (0.5 * self.cell), -1.0, 1.0)
        plate = seam + dome + tilt
        w = np.ones(len(q))
        for dn, ci, co in self.bare:  # plates give way to bare flesh round the eye and the mouth
            cs = q @ dn
            w = np.minimum(w, np.clip((ci - cs) / (ci - co), 0.0, 1.0))
        px, py, pz = X[m], Y[m], Z[m]
        flesh = 0.07 * self.noise_a(px, py, pz) + 0.1 * np.abs(self.noise_b(px, py, pz)) - 0.04
        disp = w * plate + (1 - w) * flesh
        disp *= np.clip((1.3 - np.abs(d[m])) / 0.4, 0.0, 1.0)
        d[m] = d[m] + disp.astype(np.float32)
        return d


class LidCap(Prim):
    """Eyelid: a shell of radius rl round the eyeball at c, kept only beyond the almond opening line
    (upper lid: sgn 1, local y above op * (1 - (x / w)^2); lower lid: sgn -1, below its mirror)."""

    def __init__(self, c, rl, Rl, sgn, op, w):
        self.c, self.rl, self.Rl, self.sgn, self.op, self.w = np.asarray(c, float), rl, Rl, sgn, op, w

    def bbox(self):
        return self.c - self.rl, self.c + self.rl

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        R = self.Rl
        lx = R[0, 0] * dx + R[1, 0] * dy + R[2, 0] * dz
        ly = R[0, 1] * dx + R[1, 1] * dy + R[2, 1] * dz
        ds = np.sqrt(dx * dx + dy * dy + dz * dz) - self.rl
        cut = self.op * np.clip(1.0 - (lx / self.w) ** 2, 0.0, 1.0) - self.sgn * ly
        return np.maximum(ds, cut)


def _eye(f, c, re, look, up_hint, rng, lid_up=0.5, lid_lo=0.45, pupil=True, rim=None, gaze=None):
    """Eyeball of radius re centred at c, looking along `look`, between rolled upper and lower lids
    opening `lid_up` / `lid_lo` (fractions of re above and below the centre), with a raised iris,
    a sunk limbus ring, radial striations and a round pupil."""
    rf = config.r_feature
    look = _n(look)  # axis of the lid opening
    up = _n(up_hint - look * (up_hint @ look))
    side = np.cross(up, look)
    Rl = np.stack([side, up, look], 1)
    f.add(Sphere(c, re), k=0.1)
    rim = rf(max(0.38, 0.16 * re)) if rim is None else rim
    for sgn, op in ((1, lid_up), (-1, lid_lo)):  # lid skin: a shell hugging the eyeball past the opening
        f.add(LidCap(c, re + (0.65 if re > 3 else config.fdm_pick(0.15, 0.35)), Rl, sgn, op * re, re * 0.97), k=0.12)
        pts = []
        for s in np.linspace(-1, 1, 11):  # rolled lid rim, an almond arc from corner to corner
            y = sgn * op * (1 - s * s) ** 0.8
            x = 0.96 * s * math.sqrt(max(0.0, 1 - y * y))
            z = math.sqrt(max(0.0, 1 - x * x - y * y))
            pts.append(c + re * 1.08 * (side * x + up * y + look * z))
        for a, b in zip(pts[:-1], pts[1:]):
            f.add(Cone(a, b, rim), k=0.12)
    for sx in (-1, 1):  # fleshy corners where the lids meet
        f.add(Sphere(c + side * sx * re * 0.98 + look * re * 0.12, rim * 1.25), k=0.2)
    # iris, limbus, striations, pupil: on the actual gaze, which may wander from the lid opening
    if gaze is not None:
        look = _n(gaze)
        up = _n(up - look * (up @ look))
        side = np.cross(up, look)
        Rl = np.stack([side, up, look], 1)
    ri = re * 0.5
    ic = c + look * re * 0.985
    f.add(Ellipsoid(ic, (ri, ri, max(0.16, re * 0.05)), Rl), k=0.05)
    f.sub(Torus(c + look * re * math.cos(math.asin(min(0.95, ri / re))), look, ri, max(0.09, re * 0.03)), k=0.03)
    if re > 2.5:
        for j in range(16):
            a = 2 * math.pi * j / 16 + rng.uniform(-0.08, 0.08)
            dv = side * math.cos(a) + up * math.sin(a)
            f.sub(Cone(ic + dv * ri * 0.42 + look * 0.16, ic + dv * ri * 0.92 + look * 0.1, 0.1, 0.07), k=0.02)
    if pupil:
        f.sub(Sphere(c + look * re * 1.08, re * 0.24), k=0.06)


def _stalk(f, root, n0, out, L, rng, r0=1.25, r1=0.72):
    """A ribbed eyestalk from `root` (on the body, normal n0) rising and bending toward `out`.
    Returns the tip point and the tangent there."""
    rf = config.r_feature
    side = _n(np.cross(n0, out) + 1e-6)
    wig = rng.uniform(0.18, 0.32) * (1 if rng.uniform() < 0.5 else -1)
    ctrl = [root - n0 * 0.6, root + n0 * L * 0.42, root + n0 * L * 0.5 + out * L * 0.32 + side * wig * L,
            root + n0 * L * 0.38 + out * L * 0.78 - side * wig * L * 0.5]
    n = max(12, int(L / 0.32))
    ts = np.linspace(0, 1, n + 1)
    pts = [_cubic(ctrl, t) for t in ts]
    arc = np.concatenate([[0], np.cumsum([np.linalg.norm(b - a) for a, b in zip(pts[:-1], pts[1:])])])
    for i in range(n):
        t0, t1 = ts[i], ts[i + 1]
        ra = r0 + (r1 - r0) * t0 ** 0.8
        rb = r0 + (r1 - r0) * t1 ** 0.8
        ra *= 1 + 0.09 * math.cos(2 * math.pi * arc[i] / 0.85)  # annular ribs
        rb *= 1 + 0.09 * math.cos(2 * math.pi * arc[i + 1] / 0.85)
        f.add(Cone(pts[i], pts[i + 1], rf(ra), rf(rb)), k=0.9 if i < 2 else 0.12)
    f.add(Torus(root + n0 * 0.15, n0, r0 * 1.15, 0.5), k=0.5)  # fleshy collar where it leaves the body
    f.add(Torus(root + n0 * 0.75, n0, r0 * 0.95, 0.32), k=0.3)
    tan = _n(_cubic_d(ctrl, 1.0))
    return pts[-1], tan


def build(seed=1717):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.13)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    C = np.array([0.0, 1.8, H + 24.0])
    Rb = rot_matrix(2.0, 0.0, -14.0)  # face pitched down toward the floor, turned to its right
    P = lambda q: C + Rb @ np.asarray(q, float)  # noqa: E731
    V = lambda q: Rb @ np.asarray(q, float)  # noqa: E731
    up_w = np.array([0, 0, 1.0])

    # ---- eyestalk layout (local): root az, root el, length, out az, out el (degrees)
    stalks = [(-28, 52, 13.0, -40, 28), (64, 26, 12.0, 80, -58), (-78, 44, 13.5, -100, 22),
              (100, 50, 13.0, 118, 22), (-128, 48, 12.5, -146, 30), (124, 50, 12.5, 144, 34),
              (178, 46, 12.0, 182, 36), (-6, 76, 14.0, -12, 30), (62, 74, 13.5, 50, 58),
              (-150, 78, 12.5, -168, 62)]
    ray_idx = 1
    target = np.array([9.0, -11.0, H + 1.2])  # on the shield
    # field extent from the stalk tips
    tips = []
    for az, el, L, oa, oe in stalks:
        r0, n0 = _surf(_dir(math.radians(az), math.radians(el)))
        tips.append(P(r0 + n0 * L * 0.5 + _dir(math.radians(oa), math.radians(oe)) * L * 0.8))
    tips = np.array(tips)
    lo = np.minimum(C - RAD.max() - 1.5, tips.min(0) - 3.0)
    hi = np.maximum(C + RAD.max() + 1.5, tips.max(0) + 3.0)
    lo[:2] = np.maximum(lo[:2], -R_top)
    hi[:2] = np.minimum(hi[:2], R_top)
    fs = Field(lo, hi, config.vox(config.fdm_pick(0.16, 0.17)))  # the eyestalks: smooth ribbed tubes, a coarser voxel than the face
    f = Field(C - RAD.max() - 2.5, C + RAD.max() + 2.5, h)

    # ---- body: chitin plates, bare flesh round the eye and the mouth
    eye_dir = _dir(0.0, math.radians(21))
    mouth_dir = _dir(0.0, math.radians(-24))
    f.add(ChitinBody(C, Rb, RAD, 96, seed, bare=[(eye_dir, math.radians(30), math.radians(40)),
                                                   (mouth_dir, math.radians(36), math.radians(48))]), k=0.0)

    # ---- central eye
    S, ne = _surf(eye_dir)
    Re = 4.7
    ec = S - ne * 1.7
    f.sub(Sphere(P(ec + ne * 0.9), Re * 1.15), k=0.6)  # socket
    up_l = _n(np.array([0, 0, 1.0]) - ne * ne[2])
    side_l = np.cross(up_l, ne)
    # heavy brow: a bony ridge arching over the eye
    brow = []
    for s in np.linspace(-1, 1, 13):
        u = _n(ne + side_l * 1.05 * s + up_l * (0.95 - 0.35 * s * s))
        p, nn = _surf(u)
        brow.append(p + nn * (0.2 + 0.3 * (1 - s * s)))
    for a, b in zip(brow[:-1], brow[1:]):
        f.add(Cone(P(a), P(b), 0.9), k=0.5)
    look = V(ne)
    _eye(f, P(ec), Re, look, V(up_l), rng, lid_up=0.6, lid_lo=0.62, rim=0.62, gaze=V(_n(ne - up_l * 0.12 + side_l * 0.1)))
    # swollen veins over the white, from the corners toward the iris
    for sx in (-1, 1):
        for j in range(3):
            a0 = sx * 0.95
            pts = []
            y0 = rng.uniform(-0.25, 0.2)
            for t in np.linspace(0, 1, 7):
                x = a0 * (1 - 0.48 * t)
                y = y0 * (1 - t) + (j - 1) * 0.12 * t + 0.05 * math.sin(9 * t + j)
                z = math.sqrt(max(0.0, 1 - x * x - y * y))
                pts.append(P(ec) + Re * 0.97 * (V(side_l) * x + V(up_l) * y + look * z))
            for a, b in zip(pts[:-1], pts[1:]):
                f.add(Cone(a, b, rf(0.3), rf(0.28)), k=0.08)

    # ---- the maw
    A = math.radians(70)
    e0 = math.radians(-24)

    def lip_el(a, sgn):
        x = a / A
        mid = e0 + math.radians(11) * x * x  # corners turn up: a grin
        hop = math.radians(12.5) * (1 - x * x) ** 0.55
        return mid + (hop if sgn > 0 else -hop * 1.2)
    az_s = np.linspace(-A, A, 33)
    for a in az_s:  # cavity: a slot following the body, deepest at the centre
        eu, el_ = lip_el(a, 1), lip_el(a, -1)
        p, nn = _surf(_dir(a, 0.5 * (eu + el_)))
        gap = max(0.25, (eu - el_) * 10.6 * 0.5)
        tg = _n(_dir(a + 0.01, 0.5 * (eu + el_)) - _dir(a, 0.5 * (eu + el_)))
        vt = np.cross(nn, tg)
        Rm = Rb @ np.stack([tg, vt, nn], 1)
        depth = 3.0 + 3.6 * (1 - (a / A) ** 2)
        f.sub(Ellipsoid(P(p - nn * (depth * 0.5 - 0.6)), (0.75, gap, depth * 0.5 + 0.6), Rm), k=0.25)
    lips = {}
    for sgn in (1, -1):
        pts = []
        for a in np.linspace(-A * 1.02, A * 1.02, 29):
            p, nn = _surf(_dir(a, lip_el(max(-A, min(A, a)), sgn)))
            pts.append((p + nn * 0.1, nn, a))
        lips[sgn] = pts
        for (pa, _na, aa), (pb, _nb, _ab) in zip(pts[:-1], pts[1:]):
            r = 0.6 - 0.2 * (aa / A) ** 2
            f.add(Cone(P(pa), P(pb), r, r), k=0.45)
    for sx in (-1, 1):  # bunched cheeks at the corners of the grin
        p, nn = _surf(_dir(sx * A * 1.04, lip_el(sx * A, 1) - math.radians(2)))
        f.add(Sphere(P(p + nn * 0.1), 1.25), k=0.5)
    # teeth: irregular, curved, with longer fangs that overlap the lips
    fangs = {1: (-0.72, -0.3, 0.32, 0.74), -1: (-0.55, 0.55)}
    for sgn in (1, -1):
        for a in np.linspace(-A * 0.86, A * 0.86, 17 if sgn > 0 else 15):
            a += rng.uniform(-0.02, 0.02)
            eu, el_ = lip_el(a, 1), lip_el(a, -1)
            gap = (eu - el_) * 10.6
            erim = (eu if sgn > 0 else el_) - sgn * math.radians(1.6)
            p, nn = _surf(_dir(a, erim))
            vt = _n(_dir(a, erim - sgn * 0.05) - _dir(a, erim))  # toward the other jaw
            fang = any(abs(a / A - fx) < 0.07 for fx in fangs[sgn])
            ln = gap * (rng.uniform(0.72, 0.9) if fang else rng.uniform(0.32, 0.5))
            rb = (0.6 if fang else rng.uniform(0.46, 0.54))
            root = p - nn * (0.6 if not fang else 0.2)
            mid = root + vt * ln * 0.55 + nn * (0.35 if fang else 0.12)
            tip = root + vt * ln - nn * 0.15 + nn * (0.35 if fang else 0.0)
            f.add(Cone(P(root), P(mid), rf(rb), rf(rb * 0.62)), k=0.06)
            f.add(Cone(P(mid), P(tip), rf(rb * 0.62), _tip(0.12)), k=0.02)
    # tongue lolling to its left over the lower lip, with a midline groove; drool between the jaws
    pt, nt = _surf(_dir(0.18, e0 - math.radians(6)))
    tt = _n(_dir(0.24, 0) - _dir(0.18, 0))
    Rt = Rb @ np.stack([tt, np.cross(nt, tt), nt], 1)
    f.add(Ellipsoid(P(pt - nt * 1.6), (3.2, 1.7, 1.6), Rt), k=0.3)
    pl, nl = _surf(_dir(0.42, lip_el(0.42, -1)))
    tip_t = pl + nl * 1.2 - np.array([0, 0, 1.3])
    f.apply_ops(bezier_tube_ops(P(pt - nt * 0.4), P(pl + nl * 1.0 + np.array([0, 0, 0.2])), P(tip_t), 1.05, 0.75, n=8, k=0.3))
    f.sub(Cone(P(pt + nt * 0.25 - tt * 1.8), P(pl + nl * 1.6), 0.16), k=0.05)
    for a in (-0.28, 0.05):
        pu, nu = _surf(_dir(a, lip_el(a, 1) - math.radians(2.5)))
        pd, nd = _surf(_dir(a + 0.03, lip_el(a + 0.03, -1) + math.radians(2.5)))
        f.add(Cone(P(pu - nu * 0.5), P(pd - nd * 0.5), rf(0.32), rf(0.3)), k=0.08)
    pdr, ndr = _surf(_dir(-0.12, lip_el(-0.12, -1)))  # a drool string from the lower lip ending in a drop
    d0 = pdr + ndr * 0.5
    d1 = d0 + ndr * 0.35 - np.array([0, 0, 2.2])
    f.apply_ops(bezier_tube_ops(P(d0), P(d0 + ndr * 0.5 - np.array([0, 0, 1.0])), P(d1), rf(0.34), rf(0.3), n=6, k=0.08))
    f.add(Sphere(P(d1) - np.array([0, 0, 0.15]), rf(0.48)), k=0.1)
    # jowl folds under the jaw
    for j, a in enumerate((-0.6, -0.2, 0.2, 0.6)):
        p0, n0 = _surf(_dir(a, lip_el(a, -1) - math.radians(9)))
        p1, n1 = _surf(_dir(a * 1.25, lip_el(a, -1) - math.radians(22)))
        f.add(Cone(P(p0 + n0 * 0.05), P(p1 + n1 * 0.05), 0.55, 0.35), k=0.35)

    # ---- healed scars across the back plates: a gouge with puckered raised edges
    for az, e_a, e_b, sw in ((150, 18, -12, 0.25), (-160, 36, 8, -0.2)):
        pts = [_surf(_dir(math.radians(az) + sw * t, math.radians(e_a + (e_b - e_a) * t))) for t in np.linspace(0, 1, 9)]
        for (pa, na), (pb, nb) in zip(pts[:-1], pts[1:]):
            tg = _n(pb - pa)
            sd = _n(np.cross(na, tg))
            f.sub(Cone(P(pa + na * 0.2), P(pb + nb * 0.2), 0.34), k=0.1)
            for s in (-1, 1):
                f.add(Cone(P(pa + na * 0.05 + sd * s * 0.62), P(pb + nb * 0.05 + sd * s * 0.62), rf(0.3)), k=0.15)

    # ---- eyestalks
    ray_eye = None
    for i, (az, el, L, oa, oe) in enumerate(stalks):
        root, n0 = _surf(_dir(math.radians(az), math.radians(el)))
        out = _dir(math.radians(oa), math.radians(oe))
        tip, tan = _stalk(fs, P(root), V(n0), V(out), L, rng)
        re = rng.uniform(1.35, 1.6)
        c = tip + tan * re * 0.7
        fs.add(Cone(tip - tan * 0.7, c, rf(0.78), rf(re * 0.78)), k=0.35)  # flared neck
        fs.add(Torus(tip + tan * 0.15, tan, 0.92, rf(0.3)), k=0.15)
        if i == ray_idx:
            lk = _n(target - c)
            _eye(fs, c, re, lk, up_w if abs(lk[2]) < 0.9 else V(_n(np.array([0, -1.0, 0]))), rng,
                 lid_up=0.62, lid_lo=0.6, pupil=False)
            ray_eye = (c, re, lk)
        else:
            lk = _n(tan + rng.normal(0, 0.3, 3))
            hint = up_w if abs(lk[2]) < 0.85 else _n(tan - lk * (tan @ lk) + np.array([0, 0.0, 0.01]))
            if np.linalg.norm(hint - lk * (hint @ lk)) < 1e-3:
                hint = np.array([1.0, 0, 0])
            _eye(fs, c, re, lk, hint, rng, lid_up=rng.uniform(0.3, 0.6), lid_lo=rng.uniform(0.35, 0.6))
    # body top above the base, stalks excluded
    tp = f.surface_point(C, (0, 0, 1), t_max=RAD.max() + 2.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    Xf, Yf, Zf = fs.grid()
    fs.d = np.maximum(fs.d, np.sqrt(Xf ** 2 + Yf ** 2) - (R_top - 0.3)).astype(np.float32)
    m_fig = f.to_manifold() + fs.to_manifold()

    # ---- the ray: core, three helical strands, energy rings
    c, re, lk = ray_eye
    s0 = c + lk * (re * 0.75)
    s1 = target
    rops = []
    rops.append(("add", Cone(s0, s1, rf(0.5), rf(0.62)), 0.0))
    u, v, _w = frame(lk)
    Lr = np.linalg.norm(s1 - s0)
    nseg = int(Lr / 0.45)
    for k3 in range(3):
        pts = []
        for t in np.linspace(0.04, 0.97, nseg):
            a = 2 * math.pi * (k3 / 3 + 2.6 * t)
            rr = 0.62 + 0.4 * t
            pts.append(s0 + (s1 - s0) * t + (u * math.cos(a) + v * math.sin(a)) * rr)
        for a, b in zip(pts[:-1], pts[1:]):
            rops.append(("add", Cone(a, b, rf(0.3)), 0.12))
    for t in (0.22, 0.45, 0.66, 0.84):
        rops.append(("add", Torus(s0 + (s1 - s0) * t, lk, 1.25 + 0.5 * t, rf(0.3)), 0.12))
    for a in np.linspace(0, 2 * math.pi, 6, endpoint=False):  # flare where the ray leaves the pupil
        d = u * math.cos(a) + v * math.sin(a)
        rops.append(("add", Cone(s0 - lk * 0.1, s0 + lk * 0.9 + d * 0.8, rf(0.32), rf(0.3)), 0.15))
    ray = field_from_ops(rops, config.vox(0.14), pad=0.6)

    # ---- the cavern floor
    gops = []
    # the snapped stalagmite the beholder rests on
    pc, nc = _surf(_n(np.array([0.08, 0.32, -1.0])))
    top = P(pc - nc * 0.9)
    foot = np.array([top[0] + 1.6, top[1] + 2.4, H - 0.3])
    nst = 22
    for j in range(nst):
        t0, t1 = j / nst, (j + 1) / nst
        q0 = foot + (top - foot) * t0 + np.array([0.6 * math.sin(3 * t0), 0.0, 0.0])
        q1 = foot + (top - foot) * t1 + np.array([0.6 * math.sin(3 * t1), 0.0, 0.0])
        r0 = (4.6 * (1 - t0) ** 1.2 + 1.9 * t0) * (1 + 0.07 * math.sin(14 * t0))
        r1 = (4.6 * (1 - t1) ** 1.2 + 1.9 * t1) * (1 + 0.07 * math.sin(14 * t1))
        gops.append(("add", Cone(q0, q1, r0, r1), 0.4))
    ax = _n(top - foot)
    for j, t in enumerate((0.2, 0.41, 0.6, 0.77)):  # flowstone bands: lopsided, tilted, broken lobes
        q = foot + (top - foot) * t + np.array([0.6 * math.sin(3 * t), 0, 0])
        r = 4.6 * (1 - t) ** 1.2 + 1.9 * t
        tilt = rot_matrix(rng.uniform(-14, 14), rng.uniform(-14, 14), 0) @ ax
        a0 = rng.uniform(0, 2 * math.pi)
        for k in range(5):
            a = a0 + 2 * math.pi * k / 5 + rng.uniform(-0.3, 0.3)
            u_, v_, _ = frame(tilt)
            d = u_ * math.cos(a) + v_ * math.sin(a)
            gops.append(("add", Ellipsoid(q + d * r * 0.92 - tilt * 0.3, (r * 0.62, config.fdm_pick(0.62, 0.78), config.fdm_pick(0.5, 0.68)), np.stack([np.cross(tilt, d), d, tilt], 1)), config.fdm_pick(0.35, 0.6)))
    for j in range(18):  # drip bulges and knobs all over the column
        t = rng.uniform(0.05, 0.85)
        q = foot + (top - foot) * t + np.array([0.6 * math.sin(3 * t), 0, 0])
        r = 4.6 * (1 - t) ** 1.2 + 1.9 * t
        a = rng.uniform(0, 2 * math.pi)
        d = np.array([math.cos(a), math.sin(a), 0.0])
        sz = rng.uniform(0.5, 0.9) * min(1.6, r * 0.45)
        gops.append(("add", Ellipsoid(q + d * r * 0.9, (sz, sz, sz * 1.8)), 0.4))
    for j in range(7):  # flutes down the sides
        a = 2 * math.pi * j / 7 + 0.3
        d = np.array([math.cos(a), math.sin(a), 0.0])
        gops.append(("sub", Cone(foot + d * 4.9 + np.array([0, 0, 1.2]), top + d * 2.1 - np.array([0, 0, 1.4]), 0.36, 0.2), 0.2))
    for j in range(5):  # jagged snapped rim round the top
        a = 2 * math.pi * j / 5 + 0.5
        d = np.array([math.cos(a), math.sin(a), 0.0])
        q = top - np.array([0, 0, 1.0]) + d * 1.7
        gops.append(("add", Cone(q, q + d * 0.4 + np.array([0, 0, 0.8]), 0.75, config.fdm_pick(0.45, 0.58)), 0.2))
    sis = foot + np.array([-4.2, 2.6, 0.0])  # a smaller sister stalagmite at its foot
    gops.append(("add", Cone(sis, sis + np.array([0.4, 0.3, 7.5]), 2.2, config.fdm_pick(rf(0.4), 0.65)), 0.6))
    gops.append(("add", Cone(foot + np.array([3.4, -1.6, 0]), foot + np.array([3.9, -2.0, 4.2]), 1.6, config.fdm_pick(rf(0.38), 0.65)), 0.5))
    for k in range(6):  # flowstone skirt spreading over the floor in lobes
        a = 2 * math.pi * k / 6 + rng.uniform(-0.3, 0.3)
        gops.append(("add", Ellipsoid(foot + np.array([math.cos(a) * 3.8, math.sin(a) * 3.4, 0.1]), (rng.uniform(2.2, 3.2), 2.0, 0.9), rot_matrix(0, 0, math.degrees(a))), 0.8))
    # low stalagmites and rubble round the rim
    for x, y, hh, rr in ((-19.0, -6.0, 4.5, 1.9), (-16.5, 11.0, 6.0, 2.2), (18.0, -2.5, 3.6, 1.6), (4.0, 20.5, 3.0, 1.5)):
        b = np.array([x, y, H - 0.2])
        mid = b + np.array([0.3, -0.2, hh * 0.5])
        gops.append(("add", Cone(b, mid, rr, rr * 0.55), 0.4))
        gops.append(("add", Cone(mid, mid + np.array([0.5 * rng.uniform(-1, 1), 0.5 * rng.uniform(-1, 1), hh * 0.5]), rr * 0.55, rf(0.35)), 0.3))
        for k in range(3):
            a = rng.uniform(0, 2 * math.pi)
            gops.append(("add", Sphere(b + np.array([math.cos(a) * rr * 0.6, math.sin(a) * rr * 0.6, hh * rng.uniform(0.15, 0.45)]), rr * 0.38), 0.3))
        gops.append(("add", Ellipsoid(b + np.array([0, 0, 0.2]), (rr * 1.5, rr * 1.4, 0.6)), 0.4))
    for _ in range(16):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(8.0, 21.5)
        q = np.array([r * math.cos(a), r * math.sin(a), H + 0.25])
        if np.hypot(q[0] - 9.0, q[1] + 11.0) < 5.0 or np.hypot(q[0] + 8.0, q[1] + 11.0) < 6.0:
            continue
        s = rng.uniform(0.5, 1.2)
        gops.append(("add", Ellipsoid(q, (s, s * rng.uniform(0.6, 0.9), s * 0.6), rot_matrix(0, 0, rng.uniform(0, 180))), 0.2))
    # the shield the ray is striking: rim, boss, planks; a ragged hole, a crater, shards and dust
    sc = np.array([9.0, -11.0, H + 0.75])
    sR = rot_matrix(-8, 6, 20)
    sn = sR @ np.array([0, 0, 1.0])
    gops.append(("add", Ellipsoid(sc, (3.6, 3.6, config.fdm_pick(0.42, 0.58)), sR), 0.0))
    gops.append(("add", Torus(sc + sn * 0.1, sn, 3.45, config.fdm_pick(0.42, 0.56)), 0.1))
    for j in (-1, 1):
        gops.append(("sub", Box(sc + sR @ np.array([j * 1.2, 0, 0.45]), (0.06, 3.2, 0.12), 0.0, sR), 0.02))
    for j in range(8):  # rim rivets
        a = 2 * math.pi * j / 8 + 0.2
        gops.append(("add", Sphere(sc + sR @ np.array([3.0 * math.cos(a), 3.0 * math.sin(a), 0.42]), rf(0.32)), 0.05))
    hole = target + np.array([0, 0, -0.5])
    gops.append(("sub", Sphere(hole, 1.6), 0.2))  # the hole and crater beneath it
    for j in range(config.fdm_pick(9, 0)):  # ragged, crumbling edge (resin only: it leaves knife edges at FDM thickness)
        a = 2 * math.pi * j / 9 + rng.uniform(-0.2, 0.2)
        d = np.array([math.cos(a), math.sin(a), 0])
        gops.append(("sub", Sphere(hole + d * rng.uniform(1.4, 1.9), rng.uniform(0.45, 0.7)), 0.15))
    for j in range(7):  # shards flung up and out round the strike
        a = 2 * math.pi * j / 7 + 0.4
        d = np.array([math.cos(a), math.sin(a), 0])
        q0 = target + d * 2.2 + np.array([0, 0, -0.5])
        q1 = q0 + d * rng.uniform(1.0, 1.7) + np.array([0, 0, rng.uniform(1.0, 2.0)])
        gops.append(("add", Cone(q0, q1, 0.5, rf(0.3)), 0.1))
    gops.append(("add", Torus(np.array([target[0], target[1], H + 0.3]), (0, 0, 1), 4.3, config.fdm_pick(0.42, 0.56)), 0.3))  # dust ring
    # the dead adventurer: skull, ribs, long bones, sword
    sk, _info = skull_ops(np.array([-8.5, -13.0, H + 1.85]), rot_matrix(12, 25, -40), s=0.9, jaw_open=0.0)
    gops += sk
    rb_c = np.array([-12.5, -7.5, H + 0.6])
    for j in range(5):
        Rr = rot_matrix(80, 0, 30) @ rot_matrix(0, 0, 0)
        gops += rib_ops(rb_c + np.array([0.9 * j * 0.5, -0.9 * j * 0.86, 0.0]), Rr, 2.6 - 0.15 * j, 0.2, 2.6, r=0.36, n=8)
    gops += bone_ops((-14.5, -5.5, H + 0.55), (-10.0, -2.5, H + 0.55), r=0.42, knob=0.72)  # spine
    gops += bone_ops((-5.5, -7.0, H + 0.5), (-1.0, -9.6, H + 0.5), r=0.42, knob=0.75)
    gops += bone_ops((-16.0, -12.0, H + 0.5), (-12.0, -15.5, H + 0.5), r=0.38, knob=0.7)
    gops += sword_ops(np.array([3.5, -19.0, H + 0.55]), _n(np.array([-1.0, 0.35, 0.0])), blade_len=10.0, spin=90.0)
    # the hoard: an open iron-bound chest, lid thrown back, and a spill of coins
    cc = np.array([14.5, 9.5, H + 1.9])
    cR = rot_matrix(0, 0, -35)
    X_ = lambda q: cc + cR @ np.asarray(q, float)  # noqa: E731
    gops.append(("add", Box(cc, (3.2, 2.2, 1.9), 0.2, cR), 0.0))
    w_ = config.fdm_pick(0.0, 0.3)
    gops.append(("sub", Box(X_((0, 0, 1.4)), (2.4 - w_, 1.4 - w_, 1.5), 0.15, cR), 0.05))
    gops.append(("add", Box(X_((0, 0, 1.0)), (2.5, 1.5, 0.5), 0.1, cR), 0.05))  # heap of coins inside
    for j in range(16):
        q = X_((rng.uniform(-1.9, 1.9) * (1 - w_), rng.uniform(-1.0, 1.0) * (1 - w_), 1.45 + rng.uniform(0, 0.4)))
        gops.append(("add", Ellipsoid(q, (0.75, 0.75, config.fdm_pick(0.34, 0.55)), rot_matrix(rng.uniform(-25, 25), rng.uniform(-25, 25), 0)), 0.04))
    lidR = cR @ rot_matrix(-105, 0, 0)
    hinge = X_((0, 2.2, 1.9))
    gops.append(("add", Box(hinge + lidR @ np.array([0, -2.2, 0.35]), (3.25, 2.2, config.fdm_pick(0.38, 0.56)), 0.15, lidR), 0.05))
    gops.append(("add", Cone(hinge + cR @ np.array([-3.25, 0, 0.3]), hinge + cR @ np.array([3.25, 0, 0.3]), 0.55), 0.1))
    for xb in (-2.2, 2.2):  # iron bands over body and lid, with rivets
        gops.append(("add", Box(X_((xb, 0, 0)), (0.32, 2.3, 2.0), 0.08, cR), 0.03))
        gops.append(("add", Box(hinge + lidR @ np.array([xb, -2.2, 0.45]), (0.32, 2.25, 0.4), 0.08, lidR), 0.03))
        for yb in (-1.4, 0.0, 1.4):
            gops.append(("add", Sphere(X_((xb, -2.3, yb * 0.9)), rf(0.3)), 0.03))
    gops.append(("add", Box(X_((0, -2.3, 1.0)), (0.6, 0.25, 0.7), 0.1, cR), 0.05))  # lock plate
    gops.append(("sub", Cone(X_((0, -2.6, 1.15)), X_((0, -2.6, 0.7)), 0.14), 0.02))
    for j in range(26):  # coins spilling out of the front of the chest across the floor
        t = rng.uniform(0, 1)
        q = X_((rng.uniform(-3.0, 3.0) * (1 - 0.3 * t), -2.6 - 5.5 * t, 0.0))
        q[2] = H + 0.35 + (1.4 * (1 - t) ** 2 if t < 0.35 else 0.0) + rng.uniform(0, 0.2)
        gops.append(("add", Ellipsoid(q, (0.78, 0.78, config.fdm_pick(0.34, 0.55)), rot_matrix(rng.uniform(-30, 30), rng.uniform(-30, 30), 0)), 0.03))
    for j in range(4):  # a few coins standing on edge
        q = X_((rng.uniform(-2.5, 2.5), -4.0 - 1.5 * j, 0.0))
        q[2] = H + 0.75
        gops.append(("add", Ellipsoid(q, (0.78, config.fdm_pick(0.34, 0.55), 0.78), rot_matrix(0, 0, rng.uniform(0, 180))), 0.03))
    # a cluster of crystals at the back
    cb = np.array([-4.0, 18.0, H])
    for j, (dx, dy, ln, tl) in enumerate(((0, 0, 6.5, 0), (1.4, 0.6, 4.6, 22), (-1.3, 0.8, 4.0, -24), (0.4, -1.2, 3.2, 30), (-0.6, 1.6, 3.6, -12))):
        axis = rot_matrix(tl * 0.8, tl, j * 40) @ np.array([0, 0, 1.0])
        b = cb + np.array([dx, dy, -0.3])
        Rc = np.stack(frame(axis), 1)
        r = 0.85 if j else 1.1
        gops.append(("add", Box(b + axis * ln * 0.4, (r, r * 0.87, ln * 0.4), 0.05, Rc @ rot_matrix(0, 0, 30 * j)), 0.1))
        gops.append(("add", Cone(b + axis * ln * 0.78, b + axis * ln, r * 1.05, rf(0.3)), 0.02))
    # Underdark mushrooms
    for x, y, hh, rr in ((-15.0, 3.0, 3.2, 1.6), (-13.6, 4.8, 2.2, 1.1), (-16.4, 5.4, 1.6, 0.85), (-12.6, 2.2, 1.2, 0.7)):
        b = np.array([x, y, H])
        gops.append(("add", Cone(b, b + np.array([0.15, 0.1, hh]), rf(0.45 * rr), rf(0.32 * rr)), 0.2))
        gops.append(("add", Ellipsoid(b + np.array([0.15, 0.1, hh]), (rr, rr, rr * 0.55)), 0.15))
        gops.append(("sub", Ellipsoid(b + np.array([0.15, 0.1, hh - rr * 0.38]), (rr * 0.82, rr * 0.82, rr * 0.3)), 0.1))
        gops.append(("add", Cone(b + np.array([0.15, 0.1, hh - rr * 0.5]), b + np.array([0.15, 0.1, hh]), rf(0.35 * rr)), 0.1))
        for j in range(5):  # spots on the cap
            a = 2 * math.pi * j / 5 + x
            gops.append(("add", Sphere(b + np.array([0.15 + rr * 0.55 * math.cos(a), 0.1 + rr * 0.55 * math.sin(a), hh + rr * 0.42]), rf(0.3) * min(1, rr)), 0.05))
    ground = field_from_ops(gops, config.vox(config.fdm_pick(0.18, 0.19)), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    mg, mr = ground.to_manifold(), ray.to_manifold()
    out = base + mg + mr + m_fig
    parts = out.decompose()
    return max(parts, key=lambda q: q.volume()) if len(parts) > 1 else out


def measure_height(m):
    """Top of the body above the base top (eyestalks excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/beholder.py",
#  "items": [
#   {"id": "detail:beholder", "name": "Beholder", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 46.0, "preview": "dnd-minis/previews/detail/beholder.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark"],
#     "features": ["central eye", "chitin plates", "eye ray", "fanged maw", "floating", "ten eyestalks"],
#     "gear": ["bones", "coins", "shield", "sword", "treasure chest"],
#     "pose": ["hovering over its hoard, firing a disintegration ray"],
#     "race": ["beholder"],
#     "role": ["tyrant"],
#     "weapons": ["bite", "eye rays"]}}
#  ]}
# ///
