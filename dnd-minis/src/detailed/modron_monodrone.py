"""Modron Monodrone (#1067), Medium, 25 mm base: the lowest rank of the clockwork servants of Mechanus, a ball with one
eye, two arms, two legs and a pair of small metal wings. It can hold one order at a time, and the order was to march.
A snail is crossing the gear in front of it, so it has stopped with one foot in the air to look.

- Body: a spherical shell of riveted plates with an equator band, tipped forward and a little sideways so that the
  eye looks at the snail. One tally stroke on the brow plate for its rank.
- Eye: a big glassy ball in a riveted bezel with iris rings, a sunk pupil and a heavy upper lid. Under it a small
  slot mouth with a grille.
- Limbs: ball joints, banded tubes, flared greaves and three-toed feet; three-fingered hands. The right hand has a
  javelin planted on the floor, the left is up, palm out: halt.
- Wings: five overlapping metal vanes each, on a toothed pivot at the back, either side of a round gear-case cover.
- Ground: the floor of Mechanus, one large spoked gear meshing with three others that run on under the rim.

There is no SRD stat block. The sculpt is an original design: no published artwork or miniature was used as a
reference; one eye, spherical body, limbs and wings are the creature's general description.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config, rustmodel
from detailkit.sdf import Box, Cone, Func, Local, Sphere, rot_matrix
from detailed.canine import _n
from detailed.undead import Tube

META = {"name": "Modron Monodrone", "diam": 25.0, "size": "M", "height": 24.0, "color": (176, 146, 92)}
TAGS = {"category": "monster", "race": "modron", "creature_type": "construct", "role": "lowest-ranking clockwork soldier",
        "weapons": ["javelin"], "gear": [], "armor": "plate",
        "features": ["spherical body", "single eye", "metal vane wings", "rivets", "ball joints", "meshing gears", "snail"],
        "pose": "halted in mid-step with one foot raised over a snail, left palm up, javelin planted"}
GEAR_TOP = 1.25  # top of the floor gears above the base


# Parts that the other modrons still build in Python.
def disc(c, n, r, t, edge=0.0):
    """Flat round plate through c, normal n, radius r, half-thickness t, rounded by edge."""
    c, n = np.asarray(c, float), _n(np.asarray(n, float))

    def fn(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        a = dx * n[0] + dy * n[1] + dz * n[2]
        q = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - a * a, 0)) - (r - edge)
        w = np.abs(a) - (t - edge)
        return np.minimum(np.maximum(q, w), 0) + np.sqrt(np.maximum(q, 0) ** 2 + np.maximum(w, 0) ** 2) - edge

    m = r + t
    return Func(fn, c - m, c + m)


def vane(p, d, n, L, w, t):
    """Metal wing vane from p along d: a flat blade, widest past the middle, with a midrib and a bevelled edge."""
    d = _n(d)
    n = _n(n - (n @ d) * d)
    s = np.cross(n, d)

    def fn(X, Y, Z):
        dx, dy, dz = X - p[0], Y - p[1], Z - p[2]
        a, b, c = (dx * e[0] + dy * e[1] + dz * e[2] for e in (d, s, n))
        u = np.clip(a / L, 0, 1)
        half = w * np.interp(u, [0, 0.55, 0.8, 0.93, 1.0], [0.6, 1.0, 0.95, 0.65, 0.35])
        edge = np.maximum(np.abs(b) - half, np.maximum(-a, a - L)) * 0.95
        th = t + 0.16 * np.clip(1 - np.abs(b) / 0.3, 0, 1) - 0.10 * np.clip(1 - (half - np.abs(b)) / 0.25, 0, 1)
        return np.maximum(edge, (np.abs(c) - th) * 0.9)

    e = np.abs(d) * L / 2 + np.abs(s) * w + np.abs(n) * (t + 0.2)
    m = p + d * L / 2
    return Func(fn, m - e, m + e)


def floor_gear(c, r, n, phase, z0, z1, spokes, R_clip):
    """Horizontal gear with trapezoid teeth and a sunk web between rim, spokes and hub."""
    lo = np.array([c[0] - r - 0.9, c[1] - r - 0.9, z0])
    hi = np.array([c[0] + r + 0.9, c[1] + r + 0.9, z1])

    def fn(X, Y, Z):
        dx, dy = X - c[0], Y - c[1]
        q, a = np.sqrt(dx * dx + dy * dy), np.arctan2(dy, dx)
        tooth = np.clip(1.7 * np.cos(n * (a - phase)) + config.fdm_pick(-0.12, 0.1), -1, 1)
        ac = np.hypot(c[0] + r * np.cos(phase + np.round((a - phase) * n / (2 * math.pi)) * 2 * math.pi / n),
                      c[1] + r * np.sin(phase + np.round((a - phase) * n / (2 * math.pi)) * 2 * math.pi / n))
        tooth = np.where(ac > R_clip - 0.35, -1.0, tooth)  # no slivers of teeth cut off by the base edge
        out = (q - r - 0.62 * tooth) * 0.75
        da = np.abs((a - phase + math.pi / spokes) % (2 * math.pi / spokes) - math.pi / spokes) * q  # arc to the next spoke
        web = np.minimum(np.minimum(r - 1.55 - q, q - 0.27 * r), da - config.fdm_pick(0.5, 0.65))  # > 0 inside a window
        top = z1 - config.fdm_pick(0.55, 0.5) * np.clip(web / 0.22, 0, 1)
        return np.maximum(np.maximum(out, (Z - top) * 0.8), np.maximum(z0 - Z, np.sqrt(X * X + Y * Y) - R_clip))

    return Func(fn, lo, hi)


def bolts(o, c, ax, R, n, r, a0=0.0, k=0.03):
    ax = _n(np.asarray(ax, float))
    u = _n(np.cross(ax, (0, 0, 1.0)) if abs(ax[2]) < 0.9 else np.cross(ax, (1.0, 0, 0)))
    v = np.cross(ax, u)
    for t in a0 + np.arange(n) * 2 * math.pi / n:
        o.add(Sphere(c + (u * math.cos(t) + v * math.sin(t)) * R, r), k)


def tube_limb(o, a, b, r, flare=1.0):
    """Limb tube from a to b with a collar at each end and a band in the middle; flare widens the lower end."""
    d = _n(b - a)
    L = np.linalg.norm(b - a)
    o.add(Cone(a, b, r, r * flare), 0.08)
    for t, w in ((0.27, config.fdm_pick(0.18, 0.42)), (0.76, config.fdm_pick(0.26, 0.45))):
        o.add(disc(a + d * L * t, d, r * (1 + (flare - 1) * t) + 0.2, w, 0.08), 0.04)


def foot(o, an, fwd, pitch, sole):
    """Three-toed plate foot under the ankle an, heading fwd (degrees from -Y), pitched toes-up."""
    F = Local(an, rot_matrix(0, 0, fwd) @ rot_matrix(pitch, 0, 0))
    o.add(F.cone((0, 0, 0), (0, 0, -sole + 0.65), 0.95, 1.1), 0.1)
    for a, L in ((-27, 2.35), (0, 2.75), (27, 2.35), (180, 1.5)):
        t = math.radians(a)
        d = np.array([math.sin(t), -math.cos(t), 0])
        R = rot_matrix(0, 0, a)
        o.add(F.box(d * L * 0.5 + (0, 0, -sole + 0.42), (0.56, L * 0.5, 0.42), 0.14, R), 0.05)
        o.add(F.cone(d * (L - 0.1) + (0, 0, -sole + 0.55), d * (L - 0.1) + (0, 0, -sole + 0.58), 0.55), 0.08)  # toe cap
    o.add(F.sphere((0, 0, 0), 1.02), 0.05)


def hand(o, wr, d, palm, grip=None):
    """Three-fingered hand at the wrist, reaching along d, palm facing palm. grip: point and axis of a haft."""
    fp = config.fdm_pick
    d = _n(d)
    palm = _n(palm - (palm @ d) * d)
    s = np.cross(d, palm)
    R = np.stack([s, d, palm], 1)
    o.add(Sphere(wr, 0.72), 0.05)
    if grip is None:
        P = wr + d * 1.2
        o.add(Box(P, (0.95, 0.85, 0.42), 0.2, R), 0.15)
        for x, a, L in ((-0.72, -0.24, 2.0), (0.0, 0.0, 2.3), (0.72, 0.24, 2.0)):
            q = P + s * x + d * 0.6
            e = _n(d + s * a)
            m = q + e * L * 0.55
            o.add(Tube([q, m, m + _n(e + palm * 0.25) * L * 0.45], [fp(0.4, 0.5)] * 3), 0.05)
            o.add(Sphere(m, fp(0.48, 0.57)), 0.03)
        q = P + s * 0.8 - d * 0.35
        o.add(Tube([q, q + s * 0.95 + d * 0.3, q + s * 1.35 + d * 1.1], [fp(0.42, 0.52)] * 3), 0.05)
        return
    g, ax = grip
    o.add(Box((wr + g) / 2 + (g - wr) * 0.12, (0.6, 0.6, 0.95), 0.25, np.stack([np.cross(ax, d), d, ax], 1)), 0.1)
    u = _n(d - (d @ ax) * ax)
    v = np.cross(ax, u)
    for z in (-0.95, 0.0, 0.95):  # rings of finger round the haft
        P = [g + ax * z + 0.68 * (u * math.cos(t) + v * math.sin(t)) for t in np.linspace(-2.6, 2.2, 13)]
        o.add(Tube(P, [fp(0.38, 0.46)] * 13), 0.04)


def build():
    return rustmodel.build("modron_monodrone")  # dnd-models/src/models/modron_monodrone.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/modron_monodrone.py",
#  "items": [
#   {"id": "detail:modron_monodrone", "name": "Modron Monodrone", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "environment": ["astral-plane", "laboratory"],
#     "features": ["ball joints", "meshing gears", "metal vane wings", "rivets", "single eye", "snail", "spherical body"],
#     "pose": ["halted in mid-step with one foot raised over a snail, left palm up, javelin planted"],
#     "race": ["modron"],
#     "role": ["lowest-ranking clockwork soldier"],
#     "weapons": ["javelin"]}}
#  ]}
# ///
