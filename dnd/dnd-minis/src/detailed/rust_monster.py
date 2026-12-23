"""Rust Monster, Medium, 25 mm base: an armoured insectoid sniffing out an abandoned sword on a flagstone floor.

A low, arched body under nine shingled dorsal plates (arched shells tilted so each hind edge overlaps the plate
behind, flaring at the lower edges, with a low median keel and a pitted, corroded surface) over a soft belly of
transverse ventral lobes. Four insectoid legs of swept, laterally compressed podomeres pinched at each joint:
coxa, trochanter, deep keeled femur, narrow knee with a condyle, slim tibia, two-jointed tarsus and a planted
foot of two curved claws and a rear spur. A head lowered and
turned to its right under a flat armoured head shield with a brow ridge over small eyes, a split lip, hooked
mandibles and jointed palps, and two long, seamless tapering antennae with paired pinnate barbs on their distal
halves: the right one reaches down so that its tip touches the sword, the left one sweeps back over the left
shoulder. A telescoping, keeled tail rises over the left flank and ends in a twisted, two-bladed bony fin. On the floor, an arming sword whose blade has been bitten through in crescent bites
and is pitted with rust, flakes of rust around it, a corroded iron ring and two bent nails.

Conventions: millimetres, Z up, the monster faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, frame, rot_matrix
from detailed.imp import _Limb
from detailed.kobold import catmull
from detailed.parts import sword_ops
from detailed.undead import notch_and_rust_ops, sword_fdm_ops

META = {"name": "Rust Monster", "diam": 25.0, "size": "M", "height": 15.5, "color": (176, 104, 60)}
TAGS = {"category": "monster", "race": "rust monster", "creature_type": "monstrosity", "role": "monster",
        "weapons": [], "gear": ["arming sword", "iron ring", "nails"], "armor": "none", "features": ["plates",
        "antennae", "mandibles", "claws", "tail"], "pose": "sniffing"}

N_BANDS = 9


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _rf(r):
    return config.r_feature(r)


def _tube(ops, pts, r0, r1, k=0.08):
    n = len(pts)
    for i in range(n - 1):
        ra = r0 + (r1 - r0) * i / (n - 1)
        rb = r0 + (r1 - r0) * (i + 1) / (n - 1)
        ops.add(Cone(pts[i], pts[i + 1], ra, rb), k)


def _resample(path, n):
    d = np.linalg.norm(np.diff(path, axis=0), axis=1)
    s = np.concatenate([[0], np.cumsum(d)])
    t = np.linspace(0, s[-1], n + 1)
    return np.stack([np.interp(t, s, path[:, i]) for i in range(3)], 1)


def _clamp_r(p, rmax):
    p = np.array(p, float)
    r = np.linalg.norm(p[:2])
    if r > rmax:
        p[:2] *= rmax / r
    return p


class _Swept(Func):
    """Section swept along the polyline P with per-station frames: an ellipse of half-width W[i] along S[i]
    and half-height Hh[i] along U[i]. The hard union of the segment pieces (each closed by a cap), so a
    tapering shaft or tail is one seamless surface, without the bead a chain of smoothly blended round cones
    leaves at every sample."""

    def __init__(self, P, U, S, W, Hh):
        self.P, self.U, self.S = np.asarray(P, float), np.asarray(U, float), np.asarray(S, float)
        self.W, self.Hh = np.asarray(W, float), np.asarray(Hh, float)
        m = float(max(self.W.max(), self.Hh.max())) + 0.15
        super().__init__(self._d, self.P.min(0) - m, self.P.max(0) + m)

    def _d(self, X, Y, Z):
        d = None
        for i in range(len(self.P) - 1):
            a, b = self.P[i], self.P[i + 1]
            ba = b - a
            L2 = float(ba @ ba) + 1e-12
            px, py, pz = X - a[0], Y - a[1], Z - a[2]
            t0 = (px * ba[0] + py * ba[1] + pz * ba[2]) / L2
            t = np.clip(t0, 0.0, 1.0)
            ao = (t0 - t) * math.sqrt(L2)
            qx, qy, qz = px - ba[0] * t, py - ba[1] * t, pz - ba[2] * t
            u_ = _n(self.U[i] + self.U[i + 1])
            s_ = _n(self.S[i] + self.S[i + 1])
            w = self.W[i] + (self.W[i + 1] - self.W[i]) * t
            hh = self.Hh[i] + (self.Hh[i + 1] - self.Hh[i]) * t
            uu = qx * s_[0] + qy * s_[1] + qz * s_[2]
            vv = qx * u_[0] + qy * u_[1] + qz * u_[2]
            r = np.minimum(w, hh)
            de = (np.sqrt((uu / w) ** 2 + (vv / hh) ** 2 + (ao / r) ** 2) - 1.0) * r
            d = de if d is None else np.minimum(d, de)
        return d


def _frames(P, up_hint):
    """Tangent-continuous frames along P: U as close to up_hint as the tangent allows, S = T x U."""
    P = np.asarray(P, float)
    T = np.gradient(P, axis=0)
    T = T / np.linalg.norm(T, axis=1, keepdims=True)
    U, S = [], []
    prev = np.asarray(up_hint, float)
    for t in T:
        u = prev - np.dot(prev, t) * t
        if np.linalg.norm(u) < 1e-3:
            u = np.cross(t, [1.0, 0, 0])
        u = _n(u)
        U.append(u)
        S.append(np.cross(t, u))
        prev = u
    return T, np.array(U), np.array(S)


def _seg(ops, a, b, w, dep, up, k=0.1, waist=0.8, swell=0.5, end=0.92, rmin=None):
    """Podomere from a to b: laterally compressed (half-depth dep along up, half-width w across it), swelling
    to its widest at `swell` and pinched to a waist at each articulation, so consecutive segments meet in a
    narrow joint instead of a ball."""
    prof = [(0.0, w * waist, dep * waist, 0.0), (swell, w, dep, 0.0), (1.0, w * waist * end, dep * waist * end, 0.0)]
    ops.add(_Limb(a, b, up, prof, rmin=rmin), k)


class _Arch:
    """Shingled dorsal plate: a thick elliptic arch (half-width a, height b above its centre, half-thickness
    th) running along local z for +-L, cut off below ly = cut. Local frame R = [side, up, forward]. The arch
    widens toward its hind edge (flare_back) and its lower lateral edges flare outward (flare_side); a low
    median keel of height keel rises along the top."""

    def __init__(self, c, a, b, th, L, R, cut=-1.3, flare_back=0.08, flare_side=0.22, keel=0.18, lip=0.0):
        self.c, self.R = np.asarray(c, float), np.asarray(R, float)
        self.lip = lip
        self.a, self.b, self.th, self.L, self.cut = a, b, th, L, cut
        self.fb, self.fs, self.keel = flare_back, flare_side, keel

    def prim(self):
        ext = np.abs(self.R) @ np.array([self.a * (1 + self.fs + self.fb) + self.th, self.b + self.keel + self.th,
                                         self.L + self.th]) + 0.3
        return Func(self, self.c - ext, self.c + ext)

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        R = self.R
        lx = R[0, 0] * dx + R[1, 0] * dy + R[2, 0] * dz
        ly = R[0, 1] * dx + R[1, 1] * dy + R[2, 1] * dz
        lz = R[0, 2] * dx + R[1, 2] * dy + R[2, 2] * dz
        back = np.clip(-lz / self.L, -1.0, 1.0)                    # +1 at the hind edge
        low = np.clip(-ly / max(-self.cut, 1e-3), 0.0, 1.2)        # 0 at the centre line, 1 at the cut
        a = self.a * (1.0 + self.fb * back + self.fs * low * low)
        b = self.b * (1.0 + 0.5 * self.fb * back) + self.keel * np.exp(-(lx / 0.55) ** 2)
        k0 = np.sqrt((lx / a) ** 2 + (ly / b) ** 2)
        k1 = np.sqrt((lx / a ** 2) ** 2 + (ly / b ** 2) ** 2) + 1e-9
        d_ell = k0 * (k0 - 1.0) / k1
        # solid plate (no undercut cavities), thickening over its hind third into a rounded lip that overhangs
        # the plate behind; the hind edge is rounded off rather than cut square
        sl = np.clip((back - 0.45) / 0.55, 0.0, 1.0)
        th = self.th * (1.0 + self.lip * sl * sl * (3 - 2 * sl))
        d_shell = d_ell - th
        d_len = np.abs(lz) - self.L
        d_cut = self.cut - ly
        rr = 0.8 * th                                              # rounded plate edges (fore and hind)
        qa, qb = d_shell + rr, d_len + rr
        d_pl = np.sqrt(np.maximum(qa, 0.0) ** 2 + np.maximum(qb, 0.0) ** 2) + np.minimum(np.maximum(qa, qb), 0.0) - rr
        return np.maximum(d_pl, d_cut)


class _Plate:
    """Flat sclerite: superellipse outline (half-width a, half-length b, exponent n), half-thickness th, top
    bowed by dome at the midline, rounded edges rr. Local frame R = [side, up, forward]; taper narrows the
    front end."""

    def __init__(self, c, a, b, th, R, n=3.0, dome=0.0, rr=0.12, taper=0.0):
        self.c, self.a, self.b, self.th, self.R = np.asarray(c, float), a, b, th, np.asarray(R, float)
        self.n, self.dome, self.rr, self.taper = n, dome, rr, taper

    def prim(self):
        ext = np.abs(self.R) @ np.array([self.a, self.th + self.dome, self.b]) + 0.3
        return Func(self, self.c - ext, self.c + ext)

    def __call__(self, X, Y, Z):
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        R = self.R
        lx = R[0, 0] * dx + R[1, 0] * dy + R[2, 0] * dz
        ly = R[0, 1] * dx + R[1, 1] * dy + R[2, 1] * dz
        lz = R[0, 2] * dx + R[1, 2] * dy + R[2, 2] * dz
        a = self.a * (1.0 - self.taper * np.clip(lz / self.b, 0.0, 1.0))
        q = ((np.abs(lx) / a) ** self.n + (np.abs(lz) / self.b) ** self.n) ** (1.0 / self.n)
        d2 = (q - 1.0) * min(self.a, self.b) + self.rr
        u = np.clip(np.abs(lx) / a, 0.0, 1.0)
        dv = np.abs(ly - self.dome * (1.0 - u * u)) - self.th + self.rr
        out = np.sqrt(np.maximum(d2, 0.0) ** 2 + np.maximum(dv, 0.0) ** 2)
        return out + np.minimum(np.maximum(d2, dv), 0.0) - self.rr


def _leg(ops, det, hip, knee, ankle, foot, fwd, r0, g):
    """Insectoid leg of swept, laterally compressed podomeres, each swelling mid-segment and pinched at its
    articulation: a short coxa socketed into the body, a small trochanter, a thick, keeled femur rising to a
    high, narrow knee with a dorsal condyle, a long tibia narrowing to the ankle, a two-jointed tarsus lying
    low, and a planted foot of two curved claws and a rear spur. No ball spheres at the joints."""
    rh = config.r_haft
    rmin = config.fdm_pick(0.3, 0.5)
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    s = np.array([-f[1], f[0], 0.0])
    out = _n(np.array([hip[0], 0.0, 0.0]))                       # the leg's outward side
    def plane_up(a, b):
        # the compressed axis lies in the leg's vertical plane: perpendicular to the segment, toward +z/outward
        ax = _n(b - a)
        u = np.cross(ax, np.cross(np.array([0, 0, 1.0]) + out * 0.2, ax))
        return _n(u) if np.linalg.norm(u) > 1e-3 else np.array([0, 0, 1.0])
    # coxa: a short, broad, flattened socket emerging from the body wall
    cx = hip + (knee - hip) * 0.22
    hip_in = hip - out * 0.7
    _seg(ops, hip_in, cx, r0 * 1.25, r0 * 1.05, plane_up(hip_in, cx), k=0.35, waist=0.95, swell=0.35, end=0.78)
    tro = hip + (knee - hip) * 0.34 + np.array([0, 0, 0.12])
    _seg(ops, cx, tro, r0 * 0.86, r0 * 0.8, plane_up(cx, tro), k=0.12, waist=0.95, swell=0.5, end=0.95)
    # femur: deep in the vertical plane (keeled above), swelling to its widest at the proximal third
    _seg(ops, tro, knee, r0 * 0.92, r0 * 1.28, plane_up(tro, knee), k=0.1, waist=0.72, swell=0.4, end=0.85,
         rmin=rmin)
    kd = _n(knee - tro)
    up_k = plane_up(tro, knee)
    ops.add(Cone(knee - kd * 0.5 + up_k * r0 * 0.55, knee + kd * 0.15 + up_k * 0.55, _rf(0.34), _rf(0.28)), 0.12)  # condyle
    # tibia: long, slim, slightly bowed spindle
    _seg(ops, knee, ankle, r0 * 0.66, r0 * 0.78, plane_up(knee, ankle), k=0.08, waist=0.78, swell=0.3,
         end=rh(r0 * 0.5) / (r0 * 0.78 * 0.78), rmin=rmin)
    # tarsus: ankle -> mid joint -> foot, the distal segment running low and forward
    tm = 0.5 * (ankle + foot) + f * 0.35 + np.array([0, 0, 0.1])
    ra = rh(r0 * 0.52)
    _seg(ops, ankle, tm, ra, ra * 1.08, plane_up(ankle, tm), k=0.06, waist=0.85, swell=0.45, end=0.98, rmin=rmin)
    _seg(ops, tm, foot, ra * 0.95, ra, plane_up(tm, foot), k=0.06, waist=0.85, swell=0.4, end=1.05, rmin=rmin)
    ops.add(_Limb(foot - f * 0.35 - np.array([0, 0, 0.05]), foot + f * 0.35 - np.array([0, 0, 0.12]),
                  np.array([0, 0, 1.0]), [(0.0, 0.5, 0.36, 0.0), (0.6, 0.55, 0.4, 0.0), (1.0, 0.42, 0.32, 0.0)],
                  rmin=rmin), 0.1)                                                         # tarsal pad
    cr0, cr1 = config.fdm_pick(0.34, 0.52), config.fdm_pick(0.29, 0.5)
    for sx in (-1, 1):                                                                     # two curved claws
        a = foot + s * sx * 0.26 + f * 0.25
        m = np.array([*(foot[:2] + s[:2] * sx * 0.48 + f[:2] * 0.95), g + 0.45])
        b = np.array([*(foot[:2] + s[:2] * sx * 0.6 + f[:2] * 1.6), g - 0.05])
        det.append(("add", Cone(a, m, cr0, cr1), 0.06))
        det.append(("add", Cone(m, b, cr1, _rf(0.15)), 0.04))
    det.append(("add", Cone(foot - f * 0.2, np.array([*(foot[:2] - f[:2] * 0.95), g + 0.05]),
                            config.fdm_pick(0.3, 0.5), _rf(0.15)), 0.05))                 # rear spur
    if not config.FDM:
        # low arthrodial rims just proximal to each articulation (a lip, not a ring of beads)
        for a, b, t, r in ((tro, knee, 0.9, r0 * 0.66), (knee, ankle, 0.95, rh(r0 * 0.5) * 0.98)):
            c = a + (b - a) * t
            ax = _n(b - a)
            det.append(("add", Cone(c - ax * 0.12, c + ax * 0.05, r + 0.07, r), 0.06))


def _antenna(ops, pts, seed, side_hint):
    """Feathery antenna: one seamless tapering flagellum (`_Swept`) through pts with faint annuli, and fine
    pinnate barbs in pairs on the distal half, longest just past the middle and shortening
    toward the tip, each a single tapering spine curving forward along the shaft."""
    path = catmull(pts, 12)
    path = _resample(path, 60)
    n = len(path)
    side_hint = np.asarray(side_hint, float)
    T, U, S = _frames(path, side_hint)
    r_a, r_b = config.fdm_pick(0.6, 0.66), config.fdm_pick(0.3, 0.5)
    u = np.linspace(0.0, 1.0, n)
    rs = r_b + (r_a - r_b) * (1.0 - u) ** 1.3
    ops.add(_Swept(path, U, S, rs, rs), 0.05)
    rng = np.random.default_rng(seed)
    i0 = int(n * 0.42)
    step = 3 if not config.FDM else 4
    rbarb = config.fdm_pick(0.31, 0.5)
    for i in range(i0, n - (2 if not config.FDM else 6), step):
        t = T[i]
        side = np.cross(t, side_hint)               # barbs spread sideways, across the plane of the curve
        side = _n(side if np.linalg.norm(side) > 0.2 else S[i])
        uu = (i - i0) / max(1, n - 1 - i0)            # 0 at the first barb, 1 at the tip
        L = (0.5 + 1.05 * math.sin(math.pi * min(1.0, 0.2 + uu * 0.85))) * config.fdm_pick(1.0, 0.8)
        L = max(L, 0.45)
        for sgn in (1, -1):
            d = _n(side * sgn + t * 0.6 + rng.normal(0, 0.04, 3))
            base = path[i] + side * sgn * rs[i] * 0.5
            m = base + d * L * 0.55
            e = m + _n(d + t * 0.7) * L * 0.5
            ops.add(Cone(base, m, rbarb, rbarb * 0.92), 0.03)
            ops.add(Cone(m, e, rbarb * 0.92, _rf(0.2)), 0.015)
    return path


def build(seed=53):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.085)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 15.0), h)
    shell = Noise3(1.1, seed + 1)
    fine = Noise3(0.4, seed + 2)
    pits = Noise3(0.55, seed + 3)
    g = H + 0.1  # ground level for feet

    def corroded(X, Y, Z):
        return 0.05 * shell(X, Y, Z) + 0.025 * fine(X, Y, Z) + 0.05 * np.maximum(pits(X, Y, Z) - 0.25, 0)

    # --------------------------------------------------------------- body: spine, belly, dorsal bands
    spine = catmull([(0, 7.6, H + 6.4), (0, 5.2, H + 8.3), (0, 2.0, H + 9.2), (0, -1.2, H + 9.0),
                     (0, -3.8, H + 7.9)], 10)
    B = _resample(spine, N_BANDS)             # band boundaries, rump -> shoulders
    BC = 0.5 * (B[:-1] + B[1:])
    blen = np.linalg.norm(B[1] - B[0])

    def band_w(i):  # half-width of band i (0 = rump)
        t = i / (N_BANDS - 1)
        return 2.7 + 1.0 * math.sin(math.pi * (0.15 + 0.75 * t))

    ops = OpList()
    ops.add(Ellipsoid((0, 1.6, H + 6.6), (3.0, 5.6, 2.3)), 0.0)                       # belly
    ops.add(Ellipsoid((0, -3.0, H + 6.6), (2.6, 2.4, 2.2)), 1.0)                      # chest
    ops.add(Ellipsoid((0, 6.4, H + 6.6), (2.5, 2.2, 2.1)), 1.0)                       # rump
    for i in range(N_BANDS):                   # solid core under the plates
        t = _n(B[i + 1] - B[i])
        up = _n(np.array([0, 0, 1.0]) - t * t[2])
        s = np.cross(up, t)
        Rm = np.stack([s, up, t], 1)
        ops.add(Ellipsoid(BC[i] - up * 0.9, (band_w(i) * 0.86, 1.95, blen * 0.9), Rm), 0.3)
    # soft, segmented belly: a row of transverse ventral lobes
    for y in np.linspace(-2.2, 6.0, 7):
        ops.add(Ellipsoid((0, y, H + 4.75), (2.1, 0.75, 0.68)), 0.25)
    f.apply_ops(ops.ops)

    # shingled dorsal plates: each an arched shell tilted so its hind edge stands over the next plate behind,
    # flaring at the lower edges, with a low median keel and a pitted, corroded surface
    th = config.fdm_pick(0.34, 0.55)
    tilt = math.radians(config.fdm_pick(10, 7))
    ops = OpList()
    for i in range(N_BANDS):
        t = _n(B[i + 1] - B[i])
        up = _n(np.array([0, 0, 1.0]) - t * t[2])
        s = np.cross(up, t)
        tp = t * math.cos(tilt) - up * math.sin(tilt)
        upp = up * math.cos(tilt) + t * math.sin(tilt)
        Rm = np.stack([s, upp, tp], 1)
        w = band_w(i)
        c = BC[i] + t * 0.25 - up * 0.9
        pl = _Arch(c, w * 0.92, 2.05, th, blen * 0.74, Rm, cut=-1.7, flare_back=0.12, flare_side=0.08,
                   keel=0.22 if 0 < i < N_BANDS - 1 else 0.12, lip=config.fdm_pick(0.9, 0.4))
        # each plate sinks into the body along its lower margin (broad blend) so the armour reads as one
        # shingled shell over the animal rather than separate hoops
        ops.add(Displace(pl.prim(), corroded, 0.08), 0.14)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- head, mouth, eyes
    ops = OpList()
    det = []
    neck0 = np.array([0.0, -4.4, H + 7.3])
    hc = np.array([-1.5, -6.6, H + 5.5])
    hdir = _n(np.array([-0.35, -0.75, -0.62]))         # snout direction: forward, down, to its right
    hu = _n(np.array([0, 0, 1.0]) - hdir * hdir[2])
    hs = np.cross(hu, hdir)                            # head's left
    Rh = np.stack([hs, hu, hdir], 1)
    ops.add(Ellipsoid(0.5 * (neck0 + hc), (2.1, 1.9, 1.8), Rh), 0.8)                   # neck
    ops.add(Ellipsoid(hc, (2.2, 2.0, 2.3), Rh), 0.6)                                 # skull
    ops.add(Ellipsoid(hc + hu * 0.55 - hdir * 0.3, (2.1, 0.9, 2.0), Rh), 0.3)          # crown under the shield
    # armoured head shield: a broad flat plate, widest behind, tapering forward, overhanging the eyes
    ops.add(Displace(_Plate(hc + hu * 1.2 - hdir * 0.15, 2.35, 2.25, config.fdm_pick(0.34, 0.55), Rh, n=2.6,
                            dome=0.3, rr=0.14, taper=0.35).prim(), corroded, 0.08), 0.06)
    snout = hc + hdir * 2.0 - hu * 0.3
    ops.add(Ellipsoid(snout, (1.45, 1.2, 1.1), Rh), 0.4)                              # muzzle
    mouth = snout + hdir * 0.85 - hu * 0.35
    for sx in (-1, 1):                                                                  # split upper lip lobes
        ops.add(Ellipsoid(mouth + hs * sx * 0.5 + hu * 0.15, (0.55, 0.45, 0.5), Rh), 0.15)
    ops.sub(Ellipsoid(mouth - hu * 0.2 + hdir * 0.2, (0.75, 0.22, 0.6), Rh), 0.08)       # mouth slit
    mand_tips = []
    for sx in (-1, 1):                                                                  # hooked mandibles
        a = mouth + hs * sx * 0.75 - hu * 0.35 - hdir * 0.25
        pts = catmull([a, a + hdir * 0.7 + hs * sx * 0.35 - hu * 0.2, a + hdir * 1.15 - hs * sx * 0.15 - hu * 0.45], 4)
        _tube(ops, pts, config.fdm_pick(0.38, 0.5), _rf(0.22), 0.08)
        mand_tips.append(pts[-1])
        # jointed maxillary palp beside each mandible
        p0 = mouth + hs * sx * 1.05 - hu * 0.05 - hdir * 0.5
        p1 = p0 + hs * sx * 0.45 + hdir * 0.55 - hu * 0.55
        p2 = p1 + hdir * 0.55 - hu * 0.45 - hs * sx * 0.1
        rp = config.fdm_pick(0.33, 0.5)
        ops.add(Cone(p0, p1, rp + 0.04, rp), 0.06)
        ops.add(Sphere(p1, rp + 0.03), 0.03)
        ops.add(Cone(p1, p2, rp, _rf(0.3)), 0.03)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- legs
    ops = OpList()
    r0 = config.fdm_pick(0.92, 0.95)
    legs = {  # hip, knee, ankle, foot centre, toe direction
        "rf": ((-2.4, -2.6, H + 6.1), (-5.2, -3.6, H + 8.2), (-6.4, -5.0, H + 2.6), (-6.6, -5.6, g + 0.45), (-0.3, -1, 0)),
        "lf": ((2.4, -2.8, H + 6.1), (5.0, -4.4, H + 8.4), (5.6, -7.4, H + 3.0), (5.5, -8.0, g + 0.45), (0.15, -1, 0)),
        "rh": ((-2.5, 4.4, H + 6.0), (-5.6, 4.0, H + 8.0), (-7.0, 6.2, H + 2.6), (-7.2, 6.8, g + 0.45), (-0.4, -1, 0)),
        "lh": ((2.5, 4.4, H + 6.0), (5.6, 4.6, H + 7.9), (6.8, 6.8, H + 2.6), (7.0, 7.3, g + 0.45), (0.4, -1, 0)),
    }
    for hip, knee, ankle, foot, fwd in legs.values():
        _leg(ops, det, np.array(hip), np.array(knee), np.array(ankle), np.array(foot), fwd, r0, g)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- tail with a two-bladed paddle
    # one swept, tapering tail: seven telescoping armour segments, each broad at its root and narrowing toward
    # the next, so the step at each joint reads as the hind lip of one plate over the root of the next
    ops = OpList()
    tail = catmull([(0, 6.9, H + 6.4), (0.6, 9.0, H + 7.0), (2.4, 9.6, H + 8.6), (4.4, 8.6, H + 10.2),
                    (5.4, 6.8, H + 11.4)], 10)
    T = _resample(tail, 56)
    nT = len(T)
    Tt, Tu, Ts = _frames(T, (0, 0, 1.0))
    ut = np.linspace(0.0, 1.0, nT)
    nseg = 7
    seg = np.minimum((ut * nseg).astype(int), nseg - 1)
    v = ut * nseg - seg                                    # 0 at a segment root, 1 at its end
    base_r = 1.32 - 0.72 * ut
    tr = base_r * (1.0 - 0.13 * v ** 1.5)
    tr[:4] = np.maximum(tr[:4], np.linspace(1.75, 1.32, 4))  # root flares into the rump
    ops.add(Displace(_Swept(T, Tu, Ts, tr * 1.04, tr * 0.9), corroded, 0.05), 0.35)
    # low dorsal keel, one ridge per segment fading toward its end
    for k in range(nseg):
        idx = np.where(seg == k)[0]
        a, b = idx[0], idx[-1]
        ops.add(Cone(T[a] + Tu[a] * tr[a] * 0.78, T[b] + Tu[b] * tr[b] * 0.72, config.fdm_pick(0.3, 0.5),
                     config.fdm_pick(0.22, 0.5)), 0.1)
    tip, tt = T[-1], _n(T[-1] - T[-3])
    pu, pv, _w = frame(tt)
    hub = tip + tt * 0.25
    ops.add(_Limb(tip - tt * 0.4, hub + tt * 0.35, pv, [(0.0, 0.62, 0.6, 0.0), (0.5, 0.75, 0.7, 0.0),
                                                       (1.0, 0.5, 0.48, 0.0)]), 0.15)          # bony hub
    blade_t = config.fdm_pick(0.31, 0.5)
    for sx in (-1, 1):
        # two thin bony blades like a propeller: leaf-shaped, each twisted along its span (pitch 10 -> 75 deg,
        # opposite senses), tips swept back, one seamless swept section with a rib along the leading edge,
        # a rolled trailing margin and radiating veins standing proud on both faces
        d = _n(pu * sx + pv * 0.25)
        nsp = 16
        C, E, N, CH = [], [], [], []
        for j in range(nsp + 1):
            u = j / nsp
            ang = math.radians(10 + 65 * u) * sx
            n_ = _n(np.cross(d, tt) * math.cos(ang) + tt * math.sin(ang))
            e_ = _n(np.cross(n_, d))
            chord = 0.42 + 0.95 * math.sin(math.pi * min(1.0, 0.08 + u * 0.97)) * (1 - 0.45 * u)
            C.append(hub + d * (0.3 + 2.7 * u) - tt * (0.9 * u * u) + e_ * 0.15 * chord)
            E.append(e_)
            N.append(n_)
            CH.append(max(chord, 0.42))
        C, E, N, CH = map(np.array, (C, E, N, CH))
        th = np.full(len(C), blade_t)
        th[-3:] = np.maximum(th[-3:] * np.array([0.95, 0.9, 0.85]), config.fdm_pick(0.3, 0.5))
        ops.add(_Swept(C, N, E, CH, th), 0.1)
        le = C + E * CH[:, None] * 0.88
        tr_e = C - E * CH[:, None] * 0.88
        _tube(ops, le[1:-1], blade_t + 0.1, blade_t + 0.02, 0.06)                          # leading-edge rib
        _tube(ops, tr_e[2:-1], config.fdm_pick(0.31, 0.5), config.fdm_pick(0.3, 0.5), 0.05)  # trailing margin
        if not config.FDM:
            for fr in (-0.5, -0.05, 0.4):                                                  # radiating veins
                vp = [C[j] + E[j] * CH[j] * fr * (0.4 + 0.6 * j / nsp) for j in range(1, nsp - 1)]
                _tube(ops, vp, blade_t + 0.09, blade_t + 0.04, 0.04)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- antennae (right one touches the sword)
    ops = OpList()
    sw_tip = np.array([-8.2, -3.4, H + 0.78])
    sw_dir = _n(np.array([1.0, -0.46, 0.0]))
    blade_len = 8.0
    touch = sw_tip + sw_dir * 2.4 + np.array([0, 0, 0.55])
    ra0 = hc + hu * 1.35 + hdir * 0.8 + hs * -0.75
    la0 = hc + hu * 1.35 + hdir * 0.8 + hs * 0.75
    mid = 0.5 * (ra0 + touch)
    ant_r = _antenna(ops, [ra0, ra0 + np.array([-1.2, -0.9, 1.4]), mid + np.array([-1.4, -0.4, 1.6]),
                           touch + np.array([-0.4, -0.2, 1.6]), touch], seed + 4, (0, 0, 1))
    # the left antenna rises and sweeps back over the left shoulder, staying inside the base footprint
    ant_l = _antenna(ops, [la0, la0 + np.array([0.9, -0.9, 2.3]), la0 + np.array([2.4, -0.4, 4.1]),
                           la0 + np.array([4.0, 1.2, 4.6]), la0 + np.array([5.4, 2.8, 3.8])], seed + 5, (0, 0, 1))
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- sword (bitten, rusted), flakes, ring, nails
    ops = OpList()
    for op, p, k in sword_ops(sw_tip, sw_dir, blade_len=blade_len):
        (ops.add if op == "add" else ops.sub)(p, k)
    for op, p, k in sword_fdm_ops(sw_tip, sw_dir, blade_len):
        ops.add(p, k)
    for op, p, k in notch_and_rust_ops(sw_tip, sw_dir, blade_len, seed, n_notch=3, n_pit=10 if not config.FDM else 0):
        if config.FDM and op == "sub" and p.r < 0.3:
            continue
        ops.sub(p, k)
    # crescent bites through the blade edges (the monster has been feeding)
    bu, bv, bw = frame(sw_dir)
    for z, sx, r in ((3.6, 1, 0.95), (4.9, 1, 0.8), (5.6, -1, 0.85)):
        c = sw_tip + bw * z + bu * sx * 1.25
        ops.sub(Cone(c - bv * 1.0, c + bv * 1.0, r), 0.05)
    f.apply_ops(ops.ops)

    ops = OpList()
    for j in range(16):                                                         # rust flakes on the floor
        a = rng.uniform(0, 2 * math.pi)
        rr = rng.uniform(1.4, 2.8)
        c = sw_tip + sw_dir * rng.uniform(2.5, 6.5) + np.array([math.cos(a) * rr, math.sin(a) * rr * 0.7, 0])
        c = _clamp_r(c, R_top - 1.0)
        c[2] = H + 0.12
        s = rng.uniform(0.35, 0.6)
        ops.add(Displace(Ellipsoid(c, (s * 1.3, s, config.fdm_pick(0.32, 0.5)), rot_matrix(rng.uniform(-15, 15), 0, rng.uniform(0, 180))),
                         lambda X, Y, Z: 0.06 * fine(X, Y, Z), 0.08), 0.12)
    # corroded iron ring, lying flat, half sunk into a joint of the flagstones
    rc = np.array([3.6, -2.6, H + 0.25])
    nseg = 18
    rp = [rc + 1.25 * np.array([math.cos(2 * math.pi * i / nseg), math.sin(2 * math.pi * i / nseg), 0]) for i in range(nseg + 1)]
    for a, b in zip(rp[:-1], rp[1:]):
        ops.add(Displace(Cone(a, b, config.fdm_pick(0.36, 0.5)), lambda X, Y, Z: 0.05 * pits(X, Y, Z), 0.05), 0.1)
    # two bent nails
    for p0, p1, p2 in (((-3.4, 6.0, H + 0.35), (-2.0, 6.6, H + 0.4), (-1.3, 7.6, H + 0.7)),
                       ((8.6, -1.6, H + 0.35), (7.2, -1.0, H + 0.35), (6.6, -0.1, H + 0.6))):
        _tube(ops, [np.array(p0), np.array(p1), np.array(p2)], config.r_haft(0.32), config.r_haft(0.3), 0.06)
        ops.add(Cone(np.array(p0) - _n(np.subtract(p1, p0)) * 0.15, np.array(p0) + _n(np.subtract(p1, p0)) * 0.1,
                     config.fdm_pick(0.6, 0.7)), 0.05)       # nail head
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- surface details
    ops = OpList()
    for op, p, k in det:
        (ops.add if op == "add" else ops.sub)(p, k)
    # brow ridges across the front of the head shield
    brow = [hc + hu * 0.95 + hdir * (1.75 - 0.55 * a * a) + hs * a * 1.75 for a in np.linspace(-1, 1, 9)]
    for a, b in zip(brow[:-1], brow[1:]):
        ops.add(Cone(a, b, config.fdm_pick(0.3, 0.5)), 0.08)
    # beady eyes on the sides of the head, under the brow shield
    for sx in (-1, 1):
        p = f.surface_point(hc, _n(hs * sx * 1.0 + hdir * 0.75 + hu * 0.15), 4.0)
        if p is not None:
            d = _n(p - hc)
            ops.add(Sphere(p - d * 0.1, config.fdm_pick(0.42, 0.55)), 0.04)
            if not config.FDM:
                ops.add(Cone(p - d * 0.6 + hu * 0.38, p + d * 0.2 + hu * 0.38, 0.2), 0.05)   # lid ridge
    # nostrils
    if not config.FDM:
        for sx in (-1, 1):
            p = f.surface_point(snout, _n(hdir + hu * 0.6 + hs * sx * 0.35), 3.0)
            if p is not None:
                ops.sub(Sphere(p, 0.2), 0.05)
    f.apply_ops(ops.ops)

    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    fig = f.to_manifold()

    global FIG_TOP
    base, _ = textured_base(D, "flagstone", seed=seed)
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
