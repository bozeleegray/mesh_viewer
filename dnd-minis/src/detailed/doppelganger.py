"""Doppelganger, Medium, 25 mm base: a shapeshifter caught mid-change beside a cracked standing mirror,
its right half still a cloaked traveller (hair, a jerkin with buttons, a boot, a dagger and a
wind-blown half-cape), its left half already shed back into its true form: a gaunt, hairless, wrinkled
grey body with over-long limbs, long-fingered claws and a blank, bulging-eyed half-face. The seam
between the two halves melts and drips.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`), the two halves
built differently. The right side is clothed: a jerkin with a hem band, a buttoned front edge and a
rolled collar (`human.surface_ring`, `add_strap`), a folded sleeve, trousers and a boot (`human.boot_ops`),
a cap of hair with a side-swept fringe, a hood thrown back into a cowl behind the neck, and a dagger
(`human.dagger_ops`) in the fist. The half-cape (`HalfCape`) is a sheet of even thickness that wraps from
the right shoulder past the middle of the back. It flares to a rounded, rolled hem and has irregular folds
(its thickness is held even where they tilt it), with its lower part blown back by a wind. The left side
is thinned and wrinkled: fine creases and pitting on its hide, a narrow waist, ribs showing, a long
three-jointed claw (`ghoul._hand`) and a long bare foot. Face: the right half is a normal face with a brow
and lip. The left half is smooth and noseless, with a huge, glossy, bulging eye in a rimmed socket and a
lipless slit mouth. Seam: overlapping, sagging lips of grey flesh down the midline, with drips beading
below.

Base (flagstone): an inn cellar floor. A cracked standing mirror on claw feet has turned posts, finials and
an arched crest. Cracks radiate from an impact pit across its glass, and the true form's one-eyed head and
shoulders show there in low relief as its reflection. There is also a coopered barrel with hoops
(`barrel_ops`), a cask on its side with a chock, a braced plank crate, cobwebs strung between the barrel
and the crate, and a dropped coin purse.

Engraved HP 52 (SRD 5.1 Doppelganger).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Noise3, OpList, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import add_strap, arm_ops, boot_ops, dagger_ops, fist_ops, head_ops, leg_ops, sleeve_folds, solve_pose, surface_ring, torso_ops

META = {"name": "Doppelganger", "diam": 25.0, "size": "M", "height": 25.0, "color": (150, 150, 156)}
TAGS = {"category": "monster", "race": "doppelganger", "creature_type": "monstrosity", "role": "infiltrator",
        "weapons": ["dagger", "claws"], "gear": ["dagger", "cape", "mirror"], "armor": "leather",
        "features": ["shapeshifting", "half-transformed", "blank face", "long claws"], "pose": "mid-transformation, by a mirror"}
HEAD_TOP = None


class HalfCape(Func):
    """A half-cape: a sheet of even thickness wrapped round a vertical axis from the right side to just past
    the middle of the back, flaring toward an uneven hem, with irregular folds deepening downward, and its
    lower part blown back and out to the right by a wind."""

    def __init__(self, c, rx, ry, zt, zb, a0, a1, t, wind, seed):
        self.c, self.rx, self.ry, self.zt, self.zb = np.asarray(c, float), rx, ry, zt, zb
        self.a0, self.a1, self.t, self.wind = a0, a1, t, np.asarray(wind, float)
        self.ph = np.random.default_rng(seed).uniform(0, 2 * math.pi, 3)
        e = max(rx, ry) + 0.32 * (zt - zb) + 1.5 + float(np.abs(self.wind).max())  # flare and wind both widen the hem
        super().__init__(self._d, self.c + np.array([-e, -e, 0]) * 1.0 + np.array([0, 0, zb - 1.0]),
                         self.c + np.array([e, e, 0]) + np.array([0, 0, zt + 1.0]))
        self.lo[2], self.hi[2] = zb - 1.0, zt + 1.0

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        depth = np.clip(self.zt - Z, 0.0, None)
        frac = np.clip(depth / (self.zt - self.zb), 0.0, 1.0)
        cx = self.c[0] + self.wind[0] * frac ** 1.6
        cy = self.c[1] + self.wind[1] * frac ** 1.6
        x, y = X - cx, Y - cy
        th = np.arctan2(x, -y) % (2 * np.pi)
        p0, p1, p2 = self.ph
        rip = (np.sin(7 * th + p0) + 0.55 * np.sin(11 * th + p1 + 1.5 * frac) + 0.3 * np.sin(17 * th + p2)) / 1.4
        r0 = 1.0 / np.sqrt((np.sin(th) / self.rx) ** 2 + (np.cos(th) / self.ry) ** 2)
        rc = r0 + 0.32 * depth + 0.45 * rip * frac ** 0.8
        r = np.sqrt(x * x + y * y)
        drip = (7 * np.cos(7 * th + p0) + 6.05 * np.cos(11 * th + p1 + 1.5 * frac) + 5.1 * np.cos(17 * th + p2)) / 1.4
        slope = 0.45 * drip * frac ** 0.8 / np.maximum(r, 0.5)  # the folds tilt the sheet: keep its true thickness even
        zb = self.zb + 0.5 * np.sin(5 * th + p1) + 0.25 * np.sin(13 * th + p2)
        bead = 1.0 + 0.45 * np.clip(1.0 - (Z - zb) / 0.7, 0.0, 1.0)  # a rolled hem
        rb = 0.45 * self.t  # bullnose: every edge rounded to nearly half the sheet thickness
        d_shell = np.abs(r - rc) - (0.5 * self.t * bead * np.sqrt(1.0 + slope * slope + 0.32 ** 2) - rb)
        d_z = np.maximum(Z - self.zt, zb + 0.45 * (r - rc) - Z) + rb  # the hem cut square to the leaning sheet, not level
        d_a = np.maximum(self.a0 - th, th - self.a1) * rc + rb
        q = np.stack([d_shell, d_z, d_a])
        return np.sqrt((np.maximum(q, 0.0) ** 2).sum(0)) + np.minimum(q.max(0), 0.0) - rb


def barrel_ops(c, axis, R0, hh, bulge, rng):
    """A coopered barrel: a bulging body between flat heads, iron hoops and sunken heads."""
    c, ax = np.asarray(c, float), _n(axis)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = np.stack([X - c[0], Y - c[1], Z - c[2]], -1)
        zl = d @ ax
        rr = np.sqrt(np.maximum((d * d).sum(-1) - zl * zl, 0.0))
        rad = R0 + bulge * (1 - np.clip(zl / hh, -1, 1) ** 2)
        return np.maximum(rr - rad, np.abs(zl) - hh)
    e = R0 + bulge + hh + 0.5
    ops = [("add", Func(fn, c - e, c + e), 0.0)]
    for u in (-0.82, -0.5, 0.5, 0.82):
        ops.append(("add", Torus(c + ax * hh * u, ax, R0 + bulge * (1 - u * u) + 0.02, config.fdm_pick(0.16, 0.3)), 0.03))  # hoops
    for sg in (-1, 1):
        ops.append(("sub", Ellipsoid(c + ax * sg * (hh + 0.05), (R0 - 0.5, R0 - 0.5, 0.18), _frame(ax)), 0.05))  # sunken head
    return ops


def _frame(z):
    z = _n(z)
    x = _n(np.cross(z, (0.0, 0.0, 1.0)) if abs(z[2]) < 0.9 else np.cross(z, (1.0, 0.0, 0.0)))
    return np.stack([x, np.cross(z, x), z], 1)


def build(seed=1152):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.102)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 0.95, "pelvis": (0.0, 0.6, Z(13.8)), "pelvis_rot": (4, 0, -10), "chest_rot": (6, 0, -14),
            "head_rot": (-4, 0, 16), "span_mul": 0.9, "head_scale": 1.0,
            "ankle": {-1: (-2.2, -2.6, Z(1.6)), 1: (2.6, 3.4, Z(1.6))},
            "toe": {-1: (-0.2, -1.0, 0.0), 1: (0.3, -1.0, 0.0)},
            "hand": {-1: (-5.0, -4.6, Z(15.0)), 1: (6.6, -4.0, Z(17.4))},
            "elbow_pole": {-1: (-0.8, 0.4, -0.6), 1: (1.0, 0.3, -0.5)}}
    J = solve_pose(pose)
    s = J["s"]
    Rc, Rp = J["Rc"], J["Rp"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    ops = torso_ops(J, belly=-0.3, chest_mul=0.95)
    det = []
    # right side (sx = -1): clothed traveller; left side (sx = +1): gaunt true form
    ops += arm_ops(J, -1, sleeve=1.12, bare_forearm=False)
    ops += leg_ops(J, -1, trouser=1.05)
    bb, bd = boot_ops(J, -1, cuff=True, top=0.45, ground=H)
    ops += bb
    det += bd
    ops += arm_ops(J, 1, sleeve=0.7, bare_forearm=True)
    ops += leg_ops(J, 1, trouser=0.7)
    an, tf = J[("ankle", 1)], J[("toe", 1)]
    ops.append(("add", Ellipsoid(an + tf * 1.4 + np.array([0, 0, -0.9]), np.array([0.55, 2.0, 0.45]),
                                 np.stack([np.cross(tf, (0, 0, 1)), tf, np.array([0, 0, 1.0])], 1)), 0.4))  # long bare foot
    for a in (-1, 0, 1):
        sd = np.cross(tf, (0, 0, 1))
        q = an + tf * 3.0 + sd * a * 0.35 + np.array([0, 0, -1.1])
        ops.append(("add", Cone(q, q + tf * 0.9, config.fdm_pick(0.3, 0.5), rf(0.27)), 0.06))
    hb, hd, P = head_ops(J, ears=True, hair="short", jaw=0.92)
    _frame_y = lambda y, z: np.stack([_n(np.cross(_n(y), _n(z))), _n(y), _n(np.cross(_n(np.cross(_n(y), _n(z))), _n(y)))], 1)  # noqa: E731
    ops += hb
    det += hd
    # dagger in the right fist
    gh = J[("hand", -1)]
    dax = _n(np.array([-0.2, -0.8, 0.5]))
    fb, fd = fist_ops(gh, dax, _n(np.array([-1.0, 0.2, 0.2])), s=0.95, rh=0.42)
    ops += fb
    det += fd
    ops += dagger_ops(gh, dax, _n(np.array([0.0, 0.3, 1.0])), blade=4.2, s=0.95)
    # long three-jointed claw on the left
    hops = OpList()
    _hand(hops, J[("wrist", 1)], _n(J[("hand", 1)] - J[("elbow", 1)]), np.array([0, -0.6, -1.0]), s=1.25, spread=26.0, curl=30.0, talon=1.0)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(28.0)), h)
    f.apply_ops(ops)
    X, Y, Zg = f.grid()
    # thin the left half: carve its waist and ribs
    for j in range(4):
        tp = f.surface_point(Pc((0.8, 0, 0.8 - 0.8 * j)), _n(Rc @ np.array([1.0, -0.3, 0])), t_max=6.0)
        if tp is not None:
            f.sub(Ellipsoid(tp, (0.25, 1.6, 0.25), Rc @ rot_matrix(0, 0, 70)), k=0.1)
    f.sub(Ellipsoid(J["pelvis"] + Rp @ np.array([2.6, -0.2, 2.0]) * s, np.array([1.0, 1.6, 1.6]) * s, Rp), k=0.6)  # narrow waist
    for op, p, k in det + hops.ops:
        f.apply(p, op, k)
    # wrinkled grey hide on the true-form half: fine creases across the limbs and body, faint pitting
    band = np.nonzero(np.abs(f.d) < 0.3)
    Pk = f.lo + f.h * np.stack(band, 1).astype(np.float64)
    loc = (Pk - J["chest"]) @ Rc
    mask = np.clip((loc[:, 0] - 0.2) / 0.7, 0.0, 1.0) * (Pk[:, 2] > H + 0.6)
    nw = Noise3(1.2, seed + 3)
    w = nw(Pk[:, 0], Pk[:, 1], Pk[:, 2])
    amp = config.fdm_pick(0.03, 0.03)
    f.d[band] = (f.d[band] + mask * (amp * np.sin(6.5 * Pk[:, 2] + 2.0 * Pk[:, 0] + 5.0 * w) + 0.025 * w)).astype(np.float32)
    hs, Rh = J["hs"], J["Rh"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)  # noqa: E731
    # ---- the blank left half-face: smooth over the nose and ear, a huge round eye, a slit mouth
    f.add(E((1.05, -1.4, -0.4), (0.85, 0.9, 1.1)), k=0.45)  # smooth the cheek over, leaving the nose to the human half
    f.add(E((1.9, 0.2, -0.3), (0.35, 0.8, 0.9)), k=0.4)  # ear smoothed away
    f.sub(Sphere(P((0.8, -2.05, 0.15)), 0.7 * hs), k=0.14)
    f.add(Sphere(P((0.8, -1.82, 0.15)), 0.66 * hs), k=0.03)  # huge, smooth, glossy round eye bulging from its socket
    f.add(Torus(P((0.8, -2.0, 0.15)), _n(Rh @ np.array([0.25, -1.0, 0.0])), 0.66 * hs, config.fdm_pick(0.14, 0.45)), k=0.12)  # lid rim
    f.sub(E((0.6, -2.1, -1.45), (0.5, 0.25, 0.08)), k=0.04)  # slit mouth
    f.add(E((0.9, 0.3, 1.0), (1.1, 2.0, 1.4)), k=0.4)  # hairless dome on the left
    # hair on the human (right) half: a cap of hair over the right of the crown with a side-swept fringe
    f.add(E((-0.75, 0.2, 0.95), (1.2, 1.95, 1.4)), k=0.3)
    f.add(E((-0.85, -1.55, 1.15), (0.95, 0.55, 0.42)), k=0.25)  # fringe
    f.add(E((-0.25, -2.1, 0.62), (0.4, 0.14, 0.12)), k=0.08)  # human eyebrow
    f.add(E((-0.35, -2.25, -1.35), (0.38, 0.12, 0.1)), k=0.06)  # lip
    # ---- clothes on the right half: jerkin, belt, half-cape and half-hood
    f.add(Ellipsoid(Pc((-1.3, -0.1, 0.0)), np.array([1.9, 2.25, 3.1]) * s, Rc), k=0.4)
    pel = J["pelvis"]
    up = Rp @ np.array([0, 0, 1.0])
    for j in range(5):
        a = -math.pi * 0.95 + j * math.pi * 0.95 / 4
        q = pel + up * 0.8 + Rp @ np.array([2.5 * math.sin(a), -2.4 * math.cos(a), 0]) * s
        f.add(Sphere(q, 0.42), k=0.15)  # belt over the right half
    sh = J[("sh", -1)]
    # jerkin edges: a hem band round the right half, a front opening edge with buttons, a rolled collar
    hem = surface_ring(f, pel + up * 1.1, up, Rp @ np.array([-1.0, 0, 0]), 0.0, n=14, out=0.05, arc=(-1.6, 1.6))
    add_strap(f, hem, pel + up * 1.1, 0.55, config.fdm_pick(0.3, 0.5), closed=False, k=0.1)
    fwdc = Rc @ np.array([0, -1.0, 0])
    edge = []
    for j in range(7):
        o = Pc((-0.55, 0, 2.2 - 0.85 * j))
        tp = f.surface_point(o, fwdc, t_max=6.0)
        if tp is None:
            tp = f.surface_point(o - fwdc * 4.0, fwdc, t_max=6.0)
        if tp is not None:
            edge.append(tp)
    for a_, b_ in zip(edge[:-1], edge[1:]):
        f.add(Cone(a_ + fwdc * 0.05, b_ + fwdc * 0.05, config.fdm_pick(0.22, 0.5), config.fdm_pick(0.22, 0.5)), k=0.08)  # opening edge
    for q in edge[1:-1:1]:
        f.add(Sphere(q + fwdc * 0.18 + Rc @ np.array([-0.45, 0, 0]), config.fdm_pick(0.24, 0.4)), k=0.04)  # buttons
    col = surface_ring(f, J["neck"] - Rc @ np.array([0, 0, 0.35]), Rc @ np.array([0, 0, 1.0]), Rc @ np.array([-1.0, 0, 0]), 0.0, n=10, out=0.0,
                       arc=(-1.5, 1.4))
    for a_, b_ in zip(col[:-1], col[1:]):
        f.add(Cone(a_, b_, config.fdm_pick(0.34, 0.55), config.fdm_pick(0.34, 0.55)), k=0.12)  # rolled collar
    if not config.FDM:
        sleeve_folds(f, J[("elbow", -1)], J[("wrist", -1)], 0.95 * s, n=3, s=s)
    # the hood, thrown back: a soft cowl bunched behind the right of the neck, its hollow facing up
    hq = J["neck"] + Rc @ np.array([-0.9, 1.5, 0.1]) * s
    f.add(Ellipsoid(hq, np.array([1.55, 1.15, 1.0]) * s, Rc @ rot_matrix(-20, 0, 0)), k=0.35)
    f.sub(Ellipsoid(hq + Rc @ np.array([0, 0.1, 0.75]) * s, np.array([0.95, 0.55, 0.6]) * s, Rc @ rot_matrix(-20, 0, 0)), k=0.1)
    # half-cape from the right shoulder, flaring, folded, the hem blown back and out
    cc_ = np.array([J["chest"][0] - 0.2, J["chest"][1] + 0.3, 0.0])
    yaw = math.atan2(fwdc[0], -fwdc[1])
    cape = HalfCape(cc_, 3.3 * s, 2.65 * s, sh[2] + 0.4, Z(2.6), (math.pi - 0.25 + yaw) % (2 * math.pi), (1.5 * math.pi + 0.2 + yaw) % (2 * math.pi),
                    config.fdm_pick(1.0, 1.9), (-0.7, 1.0), seed)
    f.add(cape, k=0.3)
    f.add(Ellipsoid(sh + np.array([0.2, 0.5, 0.25]), np.array([1.5, 1.6, 0.9]) * s, Rc), k=0.4)  # cape over the shoulder
    # ---- the rippling, dripping seam down the midline
    # a melting boundary: the grey flesh rolls over the human skin in overlapping, sagging folds along the
    # midline, with long drips running down from it
    lat = Rc @ np.array([1.0, 0, 0])
    for j in range(26):
        t = j / 25
        o = J["head"] + (J["pelvis"] - J["head"]) * t
        for sg, d in ((-1, _n(Rc @ np.array([0.05, -1.0, 0]))), (1, _n(Rc @ np.array([0.05, 1.0, 0])))):
            tp = f.surface_point(o + lat * 0.25 * math.sin(j * 1.3), d, t_max=6.0)
            if tp is None:
                continue
            down = _n(np.array([0, 0, -1.0]) - d * (-d[2]))
            ln = 0.4 + 0.15 * math.sin(j * 2.1 + sg)
            f.add(Ellipsoid(tp + lat * 0.15 - d * 0.12, (0.42, ln, config.fdm_pick(0.3, 0.52)), _frame_y(down, d)), k=0.22)  # a sagging lip of flesh
            if (j + (sg > 0)) % 6 == 1 and 0.15 < t < 0.95:
                L_ = 0.9 + 0.9 * ((j * 7) % 5) / 4
                q1 = tp + lat * 0.25 + down * L_
                q1 = q1 + d * 0.15
                f.add(Cone(tp + lat * 0.2 + down * 0.3, q1, config.fdm_pick(0.36, 0.6), config.fdm_pick(0.33, 0.58)), k=0.08)  # drip
                f.add(Sphere(q1 + down * 0.1, config.fdm_pick(0.42, 0.6)), k=0.06)  # its bead
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else float(J["crown"][2] - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    # ---- cellar floor: a cracked standing mirror, a dropped coin purse
    mc = np.array([6.5, 4.5, Z(6.0)])
    Rm = rot_matrix(0, 0, -40)
    M = lambda q: mc + Rm @ np.asarray(q, float)  # noqa: E731
    gops = [("add", Box(M((0, 0.15, 0)), np.array([2.6, 0.65, 5.6]), 0.3, Rm), 0.0),  # frame
            ("sub", Box(M((0, -0.55, 0.2)), np.array([2.0, 0.35, 4.9]), 0.2, Rm), 0.05),  # glass recess
            ("add", Box(M((0, 0.0, -5.6)), np.array([3.2, 1.4, 0.4]), 0.2, Rm), 0.2)]  # foot
    for sx in (-1, 1):
        gops += [("add", Cone(M((sx * 2.6, -0.1, -5.2)), M((sx * 2.6, -0.1, 5.6)), 0.55, 0.55), 0.1),  # turned side posts
                 ("add", Sphere(M((sx * 2.6, -0.1, 6.1)), 0.65), 0.1),  # finials
                 ("add", Sphere(M((sx * 2.9, -0.5, -5.8)), 0.5), 0.1)]  # claw feet
    gops.append(("add", Ellipsoid(M((0, -0.05, 5.6)), (2.2, 0.55, 1.1)), 0.25))  # arched crest
    if not config.FDM:
        gops.append(("sub", Sphere(M((0, -0.75, 5.9)), 0.4), 0.08))  # a carved rosette in the crest
    # the reflection: the true form's head and shoulders in low relief on the glass, with its one great eye
    gz = -0.2 - 0.02  # glass plane (local y)
    gops += [("add", Ellipsoid(M((0.3, gz, 2.1)), (0.95, 0.22, 1.2), Rm), 0.1),
             ("add", Ellipsoid(M((0.3, gz, 0.0)), (1.65, 0.2, 0.95), Rm), 0.3),
             ("add", Cone(M((0.3, gz + 0.1, 0.8)), M((0.3, gz + 0.1, 1.4)), 0.42, 0.42), 0.15),
             ("sub", Sphere(M((0.55, gz - 0.3, 2.3)), 0.36), 0.04)]
    ip = np.array([-0.9, 3.4])  # impact point the cracks radiate from
    cr = config.fdm_pick(0.12, 0.22)
    for ang, ln in ((-0.3, 3.0), (0.6, 2.2), (1.4, 1.8), (2.3, 2.6), (3.3, 1.5), (4.2, 3.6), (5.2, 2.0)):
        a = np.array([ip[0], ip[1]])
        mid = a + np.array([math.cos(ang), math.sin(ang)]) * ln * 0.5 + np.array([0.2, -0.1])
        b = a + np.array([math.cos(ang + 0.15), math.sin(ang + 0.15)]) * ln
        b = np.clip(b, (-1.9, -4.7), (1.9, 5.0))
        mid = np.clip(mid, (-1.9, -4.7), (1.9, 5.0))
        for u, v in ((a, mid), (mid, b)):
            gops.append(("sub", Cone(M((u[0], gz - 0.05, u[1])), M((v[0], gz - 0.05, v[1])), cr, cr), 0.02))
    gops.append(("sub", Sphere(M((ip[0], gz - 0.3, ip[1])), 0.36), 0.04))  # the impact pit
    # cellar: an upright barrel, a crate, a cask on its side and cobwebs between them
    brng = np.random.default_rng(seed + 7)
    gops += barrel_ops((-7.6, 3.0, Z(2.2)), (0, 0, 1.0), 1.55, 2.2, 0.3, brng)
    gops += barrel_ops((7.6, -3.6, Z(1.05)), (0.35, 1.0, 0.0), 0.8, 1.35, 0.22, brng)
    gops += [("add", Box(np.array([7.0, -6.0, Z(0.5)]), np.array([0.5, 0.35, 0.5]), 0.12, rot_matrix(0, 0, 25)), 0.05)]  # chock
    Rk = rot_matrix(0, 0, 22)
    kc = np.array([-4.0, 7.0, Z(1.4)])
    K = lambda q: kc + Rk @ np.asarray(q, float)  # noqa: E731
    gops.append(("add", Box(kc, np.array([1.55, 1.55, 1.4]), 0.08, Rk), 0.0))  # crate
    for sx in (-1, 1):
        for sy in (-1, 1):
            gops.append(("add", Box(K((sx * 1.45, sy * 1.45, 0)), np.array([0.25, 0.25, 1.42]), 0.06, Rk), 0.02))  # corner posts
        for sz in (-1, 1):
            gops.append(("add", Box(K((0, sx * 1.47, sz * 1.25)), np.array([1.5, 0.22, 0.22]), 0.06, Rk), 0.02))  # rails
            gops.append(("add", Box(K((sx * 1.47, 0, sz * 1.25)), np.array([0.22, 1.5, 0.22]), 0.06, Rk), 0.02))
    gops.append(("add", Box(K((0, -1.5, 0)), np.array([0.2, 0.2, 1.75]), 0.06, Rk @ rot_matrix(0, 42, 0)), 0.02))  # diagonal brace
    for zz in (-0.45, 0.45):
        if config.FDM:
            break
            gops.append(("add", Box(K((0, -1.6, zz)), np.array([1.2, 0.12, 0.1]), 0.05, Rk), 0.01))  # raised plank seams
    # cobweb in the corner between the barrel and the crate: radial threads and two spiral rounds
    wc_ = np.array([-6.6, 5.6, Z(2.0)])
    anchors = [np.array([-7.0, 4.3, Z(4.2)]), np.array([-5.3, 5.6, Z(2.8)]), np.array([-5.2, 6.4, Z(0.3)]),
               np.array([-7.6, 6.6, Z(0.1)]), np.array([-8.6, 4.4, Z(1.8)])]
    wr = config.fdm_pick(0.34, 0.55)
    for a in anchors:
        gops.append(("add", Cone(wc_, a, wr, wr), 0.02))
    for u in (0.4, 0.75):
        ring = [wc_ + (a - wc_) * u for a in anchors]
        for a, b in zip(ring, ring[1:] + ring[:1]):
            mid = (a + b) / 2 + np.array([0, 0, -0.15]) + (wc_ - (a + b) / 2) * 0.12
            gops += [("add", Cone(a, mid, wr, wr), 0.02), ("add", Cone(mid, b, wr, wr), 0.02)]
    pc = np.array([-6.0, -5.4, Z(0.5)])
    gops += [("add", Ellipsoid(pc, (1.0, 0.8, 0.7)), 0.1), ("add", Cone(pc + np.array([0, 0, 0.5]), pc + np.array([0.2, 0.1, 1.2]), 0.4, config.fdm_pick(0.3, 0.5)), 0.1)]
    for j in range(4):
        gops.append(("add", Cone(pc + np.array([1.2 + 0.7 * j, -0.6 + 0.3 * j, -0.45]), pc + np.array([1.2 + 0.7 * j, -0.6 + 0.3 * j, -0.25]), config.fdm_pick(0.42, 0.55), config.fdm_pick(0.42, 0.55)), 0.02))  # coins
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/doppelganger.py",
#  "items": [
#   {"id": "detail:doppelganger", "name": "Doppelganger", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/doppelganger.jpg", "hp": 52, "armor_class": 14, "challenge": 3.0, "stat_block": "Doppelganger (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["monstrosity"],
#     "damage": ["bludgeoning"],
#     "environment": ["caves", "forest", "grassland", "hills", "laboratory", "ruins", "sewer", "shadowfell", "underdark", "urban"],
#     "features": ["blank face", "half-transformed", "long claws", "shapeshifting"],
#     "gear": ["cape", "dagger", "mirror"],
#     "origin": ["germanic"],
#     "pose": ["mid-transformation, by a mirror"],
#     "race": ["doppelganger"],
#     "role": ["infiltrator"],
#     "weapons": ["claws", "dagger"]}}
#  ]}
# ///
