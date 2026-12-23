"""Giant Centipede: a cave centipede rearing over an old skull, forcipules spread.

A flattened trunk armoured with 21 broad, flat, overlapping tergites (rounded-rectangular plates wider than
tall, each hind edge lifted over the next, with a lateral flange and paired paramedian sulci) over narrow
sternites, winding in an S across a rocky cave floor; the front third rears up over a half-buried human skull,
two pairs of legs gripping its crown. A flat, rounded shield-shaped cephalic plate with an ocellus cluster on
each side, thin tapering many-segmented antennae curving forward, and a pair of sickle-shaped forcipules
(swollen bases, toothed inner edge) curving in under the head from a toothed coxosternum. One pair of thin,
tapering, jointed legs per segment (coxa, femur, tibia, tarsus; swept sections pinched at the joints) splaying out and down, longer and more raked
back toward the tail, and the elongated ultimate legs trailing behind. Loose pebbles and a shed leg on the base."""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix
from detailed.imp import _Limb
from detailed.kobold import catmull
from detailed.undead import Tube
from detailed.parts import skull_ops

META = {"name": "Giant Centipede", "diam": 25.0, "size": "M", "height": 13.4, "color": (160, 92, 52)}
TAGS = {"category": "monster", "race": "giant centipede", "creature_type": "beast", "role": "animal", "weapons": [],
        "gear": ["skull", "pebbles"], "armor": "none", "features": ["pincers", "many legs"], "pose": "rearing"}

N_SEG = 21


def _rf(r):
    return config.r_feature(r)


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _tube(ops, pts, r0, r1, k=0.08):
    n = len(pts)
    for i in range(n - 1):
        ra = r0 + (r1 - r0) * i / (n - 1)
        rb = r0 + (r1 - r0) * (i + 1) / (n - 1)
        ops.add(Cone(pts[i], pts[i + 1], ra, rb), k)


def _resample(path, n):
    """n+1 points evenly spaced by arc length along a dense polyline."""
    d = np.linalg.norm(np.diff(path, axis=0), axis=1)
    s = np.concatenate([[0], np.cumsum(d)])
    t = np.linspace(0, s[-1], n + 1)
    return np.stack([np.interp(t, s, path[:, i]) for i in range(3)], 1)


def _frames(pts):
    """Parallel-transport frames (tangent, up, side) along a polyline, starting with up = +Z.
    side = up x tangent points to the animal's left when the tangent points forward."""
    T = [_n(pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]) for i in range(len(pts))]
    up = _n(np.array([0, 0, 1.0]) - np.dot([0, 0, 1.0], T[0]) * T[0])
    U = [up]
    for i in range(1, len(pts)):
        u = U[-1] - np.dot(U[-1], T[i]) * T[i]
        U.append(_n(u))
    S = [np.cross(U[i], T[i]) for i in range(len(pts))]
    return np.array(T), np.array(U), np.array(S)


def _lr(r):
    """Leg/antenna radius: tapers to a 0.62 mm tip on resin, never under 1.0 mm diameter in FDM."""
    return max(r, 0.5) if config.FDM else max(r, 0.31)


class _Plate:
    """Flat sclerite: a superellipse outline (half-width a, half-length b, exponent n) extruded to a slab of
    half-thickness th, its top bowed by dome at the midline, edges rounded by rr. Local frame R = [side, up,
    forward]; taper narrows the front (positive forward) end."""

    def __init__(self, c, a, b, th, R, n=4.0, dome=0.0, rr=0.12, taper=0.0):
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


def _jointed(ops, pts, radii, k=0.05, flat=0.8):
    """Chain of podomeres through pts with radii at each joint. Each podomere is a swept section, slightly
    compressed (flat) across the plane of the leg, swelling a little in its proximal half and pinched at the
    articulations, so the joints read as narrow hinges instead of ball knobs; the last one is drawn to a
    tarsal claw."""
    pts = [np.asarray(p, float) for p in pts]
    pl = np.cross(pts[1] - pts[0], pts[-1] - pts[0])
    pl = _n(pl) if np.linalg.norm(pl) > 1e-6 else np.array([0, 0, 1.0])
    rmin = _lr(0.0)
    n = len(pts) - 1
    for i in range(n):
        a, b = pts[i], pts[i + 1]
        e = _n(b - a)
        dv = np.cross(pl, e)
        dv = _n(dv) if np.linalg.norm(dv) > 1e-6 else np.array([0, 0, 1.0])
        ra, rb = _lr(radii[i]), _lr(radii[i + 1])
        if i == n - 1:      # tarsus -> claw
            tip = config.fdm_pick(0.24, 0.5)
            prof = [(0.0, ra * flat, ra, 0.0), (0.6, max(rb * flat, rmin), rb, 0.0), (1.0, tip, tip, 0.0)]
            ops.add(_Limb(a, b, dv, prof, rmin=tip), k)
        else:
            rm = 0.5 * (ra + rb) * 1.12
            prof = [(0.0, max(ra * 0.9 * flat, rmin), ra * 0.9, 0.0), (0.4, max(rm * flat, rmin), rm, 0.0),
                    (1.0, max(rb * 0.9 * flat, rmin), rb * 0.9, 0.0)]
            ops.add(_Limb(a, b, dv, prof, rmin=rmin), k if i else 0.15)


def build(seed=31):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 14.0), h)
    shell = Noise3(1.2, seed + 1)
    fine = Noise3(0.45, seed + 2)

    # --------------------------------------------------------------- body path (tail -> head)
    skull_c = np.array([0.4, -3.4, H + 1.25])
    ctrl = [(-5.6, 7.4, H + 0.95), (-1.4, 8.2, H + 0.95), (3.8, 6.8, H + 0.95), (6.4, 3.2, H + 0.95),
            (5.4, -0.4, H + 1.05), (2.8, -0.6, H + 2.4), (1.0, -1.4, H + 5.6), (0.0, -2.8, H + 8.4),
            (-0.5, -5.0, H + 9.8), (-0.7, -7.0, H + 9.4)]
    dense = catmull(ctrl, 14)
    P = _resample(dense, N_SEG)          # N_SEG+1 boundary points, P[0] = tail, P[-1] = head front
    T, U, S = _frames(P)
    C = 0.5 * (P[:-1] + P[1:])           # segment centres
    TC, UC, SC = _frames(C)
    seg_len = np.linalg.norm(P[1] - P[0])

    def width(i):  # half-width of segment i (0 = tail)
        t = i / (N_SEG - 1)
        return 1.25 + 0.65 * math.sin(min(1.0, t * 1.25) * math.pi * 0.5) - 0.15 * max(0.0, t - 0.85) / 0.15

    def tex(X, Y, Z):
        return 0.03 * shell(X, Y, Z) + 0.015 * fine(X, Y, Z)

    th = config.fdm_pick(0.36, 0.56)     # tergite half-thickness (flange >= 0.72 mm resin, 1.1 mm FDM)
    tilt = math.radians(7)               # each plate's hind edge lifted to overlap the next plate behind
    ops = OpList()
    # continuous flattened trunk under the plates (pleural membrane), so the plates sit on a smooth body
    for i in range(N_SEG - 1):
        w = width(i)
        Rm = np.stack([SC[i], UC[i], TC[i]], 1)
        ops.add(Ellipsoid(C[i] - UC[i] * 0.1, (w * 0.8, 0.62, seg_len * 0.95), Rm), 0.35)
    for i in range(N_SEG - 1):
        w = width(i)
        c, t, u, s = C[i], TC[i], UC[i], SC[i]
        # sternite: narrow flat ventral plate
        Rm = np.stack([s, u, t], 1)
        ops.add(_Plate(c - u * 0.52, w * 0.55, seg_len * 0.42, 0.22, Rm, n=3.0, rr=0.1).prim(), 0.12)
    f.apply_ops(ops.ops)

    ops = OpList()
    for i in range(N_SEG - 1):  # last segment is the head
        w = width(i) * 1.08
        c, t, u, s = C[i], TC[i], UC[i], SC[i]
        tp = t * math.cos(tilt) - u * math.sin(tilt)
        up = u * math.cos(tilt) + t * math.sin(tilt)
        Rm = np.stack([s, up, tp], 1)
        # tergite: broad, flat, rounded-rectangular plate overhanging the trunk as a lateral flange
        pl = _Plate(c + u * 0.38 + t * 0.1, w, seg_len * 0.6, th, Rm, n=3.6, dome=0.16, rr=0.14)
        ops.add(Displace(pl.prim(), tex, 0.05), 0.03)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- head, forcipules, antennae
    ops = OpList()
    hc = C[-1] + TC[-1] * 0.1
    hT, hU, hS = TC[-1], UC[-1], SC[-1]
    Rh = np.stack([hS, hU, hT], 1)
    ops.add(Ellipsoid(hc - hU * 0.05, (1.15, 0.5, 1.0), Rh), 0.3)                       # head capsule
    # cephalic plate: a flat, rounded shield, broadest behind, narrowing to a blunt front
    ops.add(_Plate(hc + hU * 0.28, 1.6, 1.42, config.fdm_pick(0.34, 0.55), Rh, n=2.4, dome=0.14,
                   rr=0.14, taper=0.28).prim(), 0.08)
    # forcipular segment (coxosternum) under the head: a broad plate whose front edge carries the teeth
    cox = hc - hU * 0.55 - hT * 0.2
    ops.add(_Plate(cox, 1.35, 0.9, config.fdm_pick(0.3, 0.52), Rh, n=2.6, rr=0.12, taper=0.2).prim(), 0.15)
    forc_tips = []
    for sx in (-1, 1):
        # trochanteroprefemur (swollen base) -> femur/tibia -> long sickle tarsungulum hooking inward,
        # projecting well beyond the front of the head shield
        b0 = cox + hS * sx * 0.75 + hT * 0.35
        pts = [b0, b0 + hS * sx * 0.75 + hT * 0.85 - hU * 0.12,
               b0 + hS * sx * 0.8 + hT * 1.75 - hU * 0.2,
               b0 + hS * sx * 0.3 + hT * 2.5 - hU * 0.26,
               b0 - hS * sx * 0.35 + hT * 2.75 - hU * 0.3]
        path = catmull(pts, 4)
        n = len(path)
        # one seamless sickle: a swollen prefemur tapering steadily to a needle-sharp, dark-tipped fang
        tipr = config.fdm_pick(0.2, 0.5)
        rr = [max(tipr, 0.66 * (1 - (j / (n - 1)) ** 1.3) + tipr * (j / (n - 1)) ** 1.3
                  + 0.08 * math.exp(-((j - 4) / 2.0) ** 2)) for j in range(n)]
        if config.FDM:
            rr = [max(r, 0.5) for r in rr]
        ops.add(Tube(path, rr), 0.15)
        forc_tips.append(path[-1])
        # tarsungulum tooth on the inner edge at the base of the claw
        tb = path[8] - hS * sx * 0.45 + hT * 0.1
        ops.add(Cone(path[8], tb, config.fdm_pick(0.34, 0.5), _rf(0.3)), 0.05)
    # antennae: thin, tapering, gently curved forward and out
    antennae = []
    for sx in (-1, 1):
        a0 = hc + hT * 1.05 + hS * sx * 0.5 + hU * 0.3
        pts = [a0, a0 + hT * 1.3 + hS * sx * 0.7 + hU * 0.9, a0 + hT * 2.5 + hS * sx * 1.9 + hU * 1.25,
               a0 + hT * 3.3 + hS * sx * 3.2 + hU * 0.75]
        path = catmull(pts, 10)
        n = len(path)
        # one seamless tapering flagellum; the annuli are alternate radii along it (a faint ringing, not beads)
        rr = [_lr(0.38 - 0.1 * j / (n - 1)) + (0.015 if (j % 3 == 0 and not config.FDM) else 0.0) for j in range(n)]
        ops.add(Tube(path, rr), 0.1)
        antennae.append(path)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- legs
    ops = OpList()
    ground = H + 0.3
    leg_tips = []
    zz = np.array([0, 0, 1.0])
    for i in range(1, N_SEG - 1):
        c, t, u, s = C[i], TC[i], UC[i], SC[i]
        w = width(i)
        raised = c[2] > H + 2.0
        tt = i / (N_SEG - 2)
        Ls = 0.82 + 0.42 * (1.0 - tt)          # legs lengthen toward the tail
        for sx in (-1, 1):
            side = s * sx
            root = c + side * w * 0.72 - u * 0.3
            if not raised:
                # planted legs: out and down in a low arch, raked back progressively toward the tail
                out = _n(side * np.array([1, 1, 0]) + 1e-6)
                back = _n(-t * np.array([1, 1, 0]))
                swing = 0.35 + 0.35 * (1.0 - tt) + 0.12 * math.sin(i * 1.7 + sx)    # gait variation
                d = _n(out + back * swing)
                coxa = root + d * 0.5 * Ls - zz * 0.05
                knee = root + d * 1.8 * Ls + zz * 0.7
                ankle = root + d * 3.0 * Ls + back * 0.3 * swing
                ankle[2] = ground + 0.6
                tip = root + d * 3.85 * Ls + back * 0.55 * swing
                tip[2] = ground
            else:
                # raised legs reach toward the ventral side (the prey) and slightly down;
                # the low pairs over the skull grip its crown
                coxa = root + side * 0.45 - u * 0.15
                knee = root + side * 1.5 - u * 0.35 + t * 0.45
                ankle = knee + side * 0.45 - u * 1.0 + t * 0.45
                tip = ankle - u * 0.8 + t * 0.35 - side * 0.25
                if c[2] < H + 6.2 and np.linalg.norm((c - skull_c)[:2]) < 4.5:
                    dd = _n(tip - skull_c + np.array([0, 0, 0.8]))
                    tip = skull_c + dd * 1.85
                    ankle = 0.5 * (knee + tip) + np.array([0, 0, 0.5])
            tip[:2] *= min(1.0, (R_top - 0.8) / max(1e-6, np.linalg.norm(tip[:2])))
            ankle[:2] *= min(1.0, (R_top - 1.1) / max(1e-6, np.linalg.norm(ankle[:2])))
            # coxa / femur / tibia / tarsus with the tarsal claw at the tip
            _jointed(ops, [root, coxa, knee, ankle, tip], [0.46, 0.38, 0.34, 0.32, 0.31])
            leg_tips.append(tip)
    # ultimate legs: much longer, thin, trailing straight back behind the tail, tips resting on the ground
    c0, t0 = C[0], TC[0]
    for sx in (-1, 1):
        side = SC[0] * sx
        root = c0 + side * width(0) * 0.6 - t0 * 0.45
        pts = [root, root - t0 * 1.4 + side * 0.55 + zz * 0.4,
               root - t0 * 3.0 + side * 1.0 + zz * 0.35,
               root - t0 * 4.6 + side * 1.35 + zz * 0.05,
               root - t0 * 6.0 + side * 1.55]
        pts = np.array(pts)
        pts[-1, 2] = ground + 0.02
        pts[-2, 2] = max(pts[-2, 2], ground + 0.3)
        rr = np.linalg.norm(pts[:, :2], axis=1, keepdims=True)
        pts[:, :2] *= np.minimum(1.0, (R_top - 1.0) / np.maximum(rr, 1e-6))
        _jointed(ops, list(pts), [0.46, 0.4, 0.36, 0.33, 0.31])
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- skull, pebbles, shed leg
    ops = OpList()
    for kind, prim, k in skull_ops(skull_c, yaw=-25, pitch=-12, roll=8, scale=0.9, jaw=False, decay_seed=seed):
        (ops.add if kind == "add" else ops.sub)(prim, k)
    for (x, y, r) in ((-8.4, -4.0, 0.9), (-7.4, -5.6, 0.6), (8.6, -6.0, 0.75), (-3.0, 4.0, 0.6), (3.6, 2.2, 0.5)):
        ops.add(Displace(Ellipsoid((x, y, H + 0.15), (r * 1.25, r, r * 0.65), rot_matrix(0, 0, x * 25)),
                         lambda X, Y, Z: 0.08 * fine(X, Y, Z), 0.1), 0.2)
    # a shed (moulted) leg lying on the floor
    sl = np.array([-6.2, -1.5, H + 0.35])
    _tube(ops, np.array([sl, sl + np.array([1.4, -0.6, 0.15]), sl + np.array([2.6, -0.4, 0.0])]),
          0.45, config.r_haft(0.45), 0.08)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- surface details
    ops = OpList()
    gr = config.fdm_min(0.16, 0.4)
    for i in range(N_SEG - 1):
        c, t, u, s = C[i], TC[i], UC[i], SC[i]
        w = width(i)
        hh = 0.68 + 0.16 * w
        # paramedian sulci: two shallow longitudinal grooves on each tergite
        if not config.FDM:
            for sx in (-1, 1):
                line = [f.surface_point(c + s * sx * w * 0.34 + t * seg_len * a, u, 2.5)
                        for a in np.linspace(-0.42, 0.5, 9)]
                line = [p + u * 0.1 for p in line if p is not None]
                for a, b in zip(line[:-1], line[1:]):
                    ops.sub(Cone(a, b, 0.18), 0.06)
    # ocelli: a cluster of four on each side of the head
    for sx in (-1, 1):
        base = hc + hS * sx * 1.2 + hT * 0.55 + hU * 0.15
        for j, (a, b) in enumerate(((0, 0), (-0.38, 0.12), (-0.25, -0.28), (-0.65, -0.1))):
            p = f.surface_point(hc, _n(base - hc + hT * a + hU * b), 2.5)
            if p is not None:
                ops.add(Sphere(p, config.fdm_pick(0.24, 0.42)), 0.04)
    # antennal annuli: many short segments, each a slight swelling along the tapering flagellum
    # toothed anterior margin of the coxosternum
    for sx in (-1, 1):
        for j in range(2):
            p = cox + hT * 0.8 + hS * sx * (0.22 + 0.32 * j) - hU * 0.1
            ops.add(Cone(p - hT * 0.25, p + hT * 0.3, config.fdm_pick(0.22, 0.4), _rf(0.3)), 0.05)
    # tiny claws at the leg tips (resin): a slight bulb that reads as a tarsal spur
    f.apply_ops(ops.ops)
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
