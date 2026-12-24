"""Arthropod anatomy helpers: podomeres (leg segments) and jointed limbs without ball joints.

A real arthropod leg is a chain of hollow cuticle tubes. Each segment (podomere) is narrow at its base,
where it is tucked into the rim of the segment before it, swells to a belly and ends in a slightly flared
rim; consecutive segments meet at a narrow articular membrane, not a sphere. Segments are rarely round in
section: femora are flattened side to side or top to bottom, and scorpion and beetle segments carry
lengthwise keels (carinae).

Podomere is one primitive per segment with an elliptical section (flat < 1 flattens it along `up`), a
smooth radius profile and optional keels; jointed_ops chains them, hard-unioning the distal segments into
one primitive so no joint bulges, and putting a small membrane sphere (narrower than both rims) at each
articulation to close the wedge on the outside of the bend.

With --fdm, sections stay near round and no radius drops below 0.5 mm (1.0 mm across), so legs, necks and
antennae print with a 0.4 mm nozzle.

Conventions: millimetres, Z up.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Func, Sphere
from detailed.undead import HardUnion


def _n(v):
    v = np.asarray(v, float)
    return v / (np.linalg.norm(v) + 1e-12)


def _side_up(d, up):
    """Side and up unit vectors perpendicular to d, up as close to `up` as possible."""
    u = np.asarray(up, float) - d * (np.asarray(up, float) @ d)
    if np.linalg.norm(u) < 1e-6:
        u = np.array([1.0, 0, 0]) - d * d[0]
    u = _n(u)
    return np.cross(u, d), u


class Podomere(Func):
    """Leg segment from a to b. Radius profile (fractions of the segment length): r_a * neck at the base,
    r_a at 0.12, r_m at t_m, r_b at 0.9, r_b * rim at the end (a slight flare: the rim the next segment is
    tucked into). Section: an ellipse, its `up` half axis scaled by flat. keels: number of lengthwise ridges
    (evenly round the section, the first on top), keel_amp their height (mm); they fade out near both
    ends. square: the section's exponent (2 an ellipse; 3 to 4 a rounded square, as a scorpion's tail)."""

    def __init__(self, a, b, r_a, r_m, r_b, t_m=0.5, up=(0, 0, 1.0), flat=1.0, neck=0.72, rim=1.06,
                 keels=0, keel_amp=0.0, keel_phase=0.0, square=2.0):
        self.square = float(square)  # section exponent: 2 an ellipse, higher a rounded square
        self.a, self.b = np.asarray(a, float), np.asarray(b, float)
        self.L = float(np.linalg.norm(self.b - self.a))
        self.d = _n(self.b - self.a)
        self.sd, self.up = _side_up(self.d, up)
        self.flat = float(flat) if not config.FDM else max(float(flat), 0.92)  # FDM: near-round sections
        self.ts = np.array([0.0, 0.12, t_m, 0.9, 1.0])
        self.rs = np.array([r_a * neck, r_a, r_m, r_b, r_b * rim])
        if config.FDM:  # FDM: no neck or segment below 1.0 mm across
            self.rs = np.maximum(self.rs, 0.5 / self.flat)
        self.keels, self.ka, self.kph = int(keels), float(keel_amp), float(keel_phase)
        rmax = float(self.rs.max()) + self.ka + 0.05
        super().__init__(self._d, np.minimum(self.a, self.b) - rmax, np.maximum(self.a, self.b) + rmax)

    def _d(self, X, Y, Z):
        px, py, pz = X - self.a[0], Y - self.a[1], Z - self.a[2]
        d, sd, up = self.d, self.sd, self.up
        s = px * d[0] + py * d[1] + pz * d[2]
        u = px * sd[0] + py * sd[1] + pz * sd[2]
        v = px * up[0] + py * up[1] + pz * up[2]
        t = np.clip(s / self.L, 0.0, 1.0)
        r = np.interp(t, self.ts, self.rs)
        if self.square == 2.0:
            e = np.sqrt(u * u + (v / self.flat) ** 2)
        else:
            q = self.square
            e = (np.abs(u) ** q + np.abs(v / self.flat) ** q) ** (1.0 / q)
        if self.keels and self.ka > 0:
            th = np.arctan2(u, v / self.flat)
            ridge = np.maximum(np.cos(self.keels * th - self.kph), 0.0) ** 6
            win = np.clip(t / 0.18, 0, 1) * np.clip((1 - t) / 0.18, 0, 1)
            r = r + self.ka * ridge * win
        dr = (e - r) * min(self.flat, 1.0)
        ax = np.maximum(-s, s - self.L)  # flat ends (they meet the next segment inside its rim)
        return np.maximum(dr, ax)


def jointed_ops(ops, pts, prof, up=(0, 0, 1.0), flat=1.0, k_base=0.3, k_rest=0.04, membrane=0.8, keels=0,
                keel_amp=0.0, sockets=True, square=2.0, keel_phase=0.0):
    """Jointed limb through the joint points pts. prof: per segment (r_a, r_m, r_b, t_m). The first
    segment (coxa) is blended into the body with k_base; the rest are one hard union blended with k_rest.
    up: a fixed vector, or a callable i -> vector (the dorsal side of segment i). Returns the podomeres."""
    segs = []
    n = len(pts) - 1
    for i in range(n):
        ra, rm, rb, tm = prof[i]
        u = up(i) if callable(up) else up
        fl = flat[i] if isinstance(flat, (list, tuple)) else flat
        kl = keels[i] if isinstance(keels, (list, tuple)) else keels
        segs.append(Podomere(pts[i], pts[i + 1], config.r_haft(ra) if i == n - 1 else ra, rm,
                             config.r_haft(rb) if i == n - 1 else rb, tm, up=u, flat=fl,
                             neck=0.72 if i else 1.0, keels=kl, keel_amp=keel_amp, square=square,
                             keel_phase=keel_phase))
    parts = list(segs[1:])
    if sockets:
        for i in range(1, n):  # articular membrane: narrower than the rim and the next base
            r = membrane * min(prof[i - 1][2], prof[i][0]) * min(flat[i] if isinstance(flat, (list, tuple)) else flat, 1.0)
            parts.append(Sphere(pts[i], max(r, config.r_haft(0.3), config.fdm_pick(0.0, 0.55))))
    ops.append(("add", segs[0], k_base))
    if parts:
        ops.append(("add", HardUnion(parts), k_rest))
    return segs


def spine_ops(ops, base, tip, r0=0.22, k=0.03):
    """A tapering spine or spur, blended in from a broad socket."""
    ops.append(("add", Cone(base, tip, config.r_feature(r0), config.r_feature(0.1)), k))


def bead_chain(pts, radii, flat=1.0, up=(0, 0, 1.0)):
    """Antenna of short segments (flagellomeres): each a little barrel waisted at both ends, one hard union.
    pts: the joints; radii: per segment."""
    segs = []
    for i in range(len(pts) - 1):
        r = config.r_haft(radii[i])
        segs.append(Podomere(pts[i], pts[i + 1], r * 0.92, r * 1.05, r, 0.55, up=up, flat=flat, neck=0.8, rim=1.04))
    for i in range(1, len(pts) - 1):
        segs.append(Sphere(pts[i], max(config.r_haft(0.8 * min(radii[i - 1], radii[i])), config.fdm_pick(0.0, 0.55))))
    return HardUnion(segs)


def curve(p0, p1, p2, n):
    """n + 1 points on the quadratic Bezier p0, p1, p2."""
    p0, p1, p2 = (np.asarray(p, float) for p in (p0, p1, p2))
    return [(1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t ** 2 * p2 for t in np.linspace(0, 1, n + 1)]


def yaw_dir(sx, yaw_deg, elev_deg):
    """Unit vector: yaw measured from +x (sx=1) or -x (sx=-1) toward -Y (forward, positive yaw) and +Y
    (backward, negative yaw); elev up from horizontal."""
    a, e = math.radians(yaw_deg), math.radians(elev_deg)
    return np.array([sx * math.cos(a) * math.cos(e), -math.sin(a) * math.cos(e), math.sin(e)])
