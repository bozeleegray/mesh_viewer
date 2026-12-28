"""Thunderbird, Large, 50 mm base: the colossal storm-eagle of North American and Pacific Northwest
legend, whose wingbeats are thunder and whose eyes flash lightning. It comes down on a mountain crag with
its wings thrown up, screaming, one foot on the summit and the other driving a bolt of lightning into the ground.

Detail pass: rebuilt at full size (it was a small ringed barrel of a body, scaled up from the 25 mm frame).
- Head: large and turned toward the bolt: a deep hooked beak, wide open with the tongue raised, heavy brows, a
  crest of swept-back feathers.
- Wings: arm, forearm and hand under real plumage: ten slotted primaries, secondaries and tertials, each with a
  shaft and barbs, under three rows of coverts on both faces.
- Body: a deep breast shingled with feathers that follow its form, long hackles on the neck, feathered thighs,
  a fanned tail.
- Feet: scutes on the shank, jointed toes with pads, long hooked talons.
- Lightning: a faceted, jagged bolt held in the right foot (it was two coil springs), and forks that crawl from the
  talons down the rock and over the ground.

Base (rocky): a crag of split, angular shards with ledges, the ground burst open where the bolt strikes, and a pine
snag riven by an earlier one.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import rustmodel
from detailkit import config
from detailkit.sdf import Ellipsoid, Func, Noise3, Sphere, rot_matrix, smax
from detailed.canine import _n
from detailed.undead import Tube, spline

META = {"name": "Thunderbird", "diam": 50.0, "size": "L", "height": 34.0, "color": (112, 98, 84)}
TAGS = {"category": "monster", "race": "thunderbird", "creature_type": "elemental", "role": "storm",
        "weapons": ["talons", "beak", "lightning"], "gear": [], "armor": "none",
        "features": ["giant eagle", "feathered wings", "lightning", "crag"],
        "pose": "landing on a crag, wings raised, a lightning bolt in one foot"}
INFO = {}


def _limb(pts, rs, n=6):
    Q = np.array(spline(pts, n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def _feather(p, d, nrm, L, w, t, lift=0.0, sweep=0.0, barbs=0.0, point=4.0):
    """A feather from p along d, its face toward nrm. lift: how far the tip curls toward nrm; sweep: how far it
    curves sideways; barbs: depth of the slanting grooves; point: higher is blunter."""
    p, d = np.asarray(p, float), _n(np.asarray(d, float))
    nrm = _n(np.asarray(nrm, float) - d * float(np.dot(nrm, d)))
    x = np.cross(d, nrm)

    def fn(X, Y, Z):
        dx, dy, dz = X - p[0], Y - p[1], Z - p[2]
        u, v, h = (dx * e[0] + dy * e[1] + dz * e[2] for e in (x, d, nrm))
        q = np.clip(v / L, 0.0, 1.0)
        u, h = u - sweep * q * q, h - lift * q * q
        half = w * np.sqrt(np.clip(1.0 - q ** point, 0, 1)) * (0.6 + 0.4 * np.minimum(1.0, q * 3))
        au = np.abs(u)
        face = np.abs(h) - t * (1 - 0.25 * np.clip(au / w, 0, 1) ** 2) - 0.13 * np.clip(1 - au / 0.24, 0, 1)
        if barbs:  # half as deep for FDM, where they would thin the blade
            s = (v - 1.1 * au) / 0.85
            face = face + config.fdm_pick(barbs, barbs * 0.5) * (1 - np.abs(2 * (s - np.floor(s)) - 1)) * np.clip((au - 0.2) / 0.2, 0, 1)
        return smax(smax(au - half, np.maximum(-v, v - L), 0.1), face, 0.16) * 0.8
    m = w + abs(sweep) + abs(lift) + t + 0.2
    e = p + d * L
    return Func(fn, np.minimum(p, e) - m, np.maximum(p, e) + m)


def _shard(c, H, r, h, lean, seed, sides=6, slope=0.25):
    """An angular block of rock: a tapering prism of uneven faces with a sloping top, ledged along its bedding."""
    rng = np.random.default_rng(seed)
    planes = []
    for i in range(sides):
        a = 2 * math.pi * (i + rng.uniform(-0.28, 0.28)) / sides
        planes.append((_n(np.array([math.cos(a), math.sin(a), rng.uniform(0.14, 0.42)])), r * rng.uniform(0.82, 1.08)))
    a = rng.uniform(0, 2 * math.pi)
    top = _n(np.array([slope * math.cos(a), slope * math.sin(a), 1.0]))
    R = rot_matrix(lean[0], lean[1], 0)
    o = np.array([c[0], c[1], H])
    n1, n2 = Noise3(2.6, seed), Noise3(0.8, seed + 1)
    bed = _n(np.array([rng.uniform(-0.2, 0.2), rng.uniform(-0.2, 0.2), 1.0]))
    step = rng.uniform(2.0, 2.7)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy, dz = X - o[0], Y - o[1], Z - o[2]
        x, y, z = (R[0, i] * dx + R[1, i] * dy + R[2, i] * dz for i in range(3))
        q = n1(X, Y, Z)
        s = (x * bed[0] + y * bed[1] + z * bed[2] + 0.5 * q) / step
        s = s - np.floor(s)
        ledge = 0.42 * s + 0.35 * np.clip(1 - s / 0.12, 0, 1)
        d = None
        for n, off in planes:
            v = x * n[0] + y * n[1] + z * n[2] - off - h * 0.5 * n[2]
            d = v if d is None else np.maximum(d, v)
        d = np.maximum(d + ledge - 0.25, x * top[0] + y * top[1] + (z - h) * top[2])
        return (d + 0.22 * q + 0.09 * n2(X, Y, Z)) * 0.85
    e = r * 1.9 + 1.0 + h * 0.35
    return Func(fn, (c[0] - e, c[1] - e, H - 1.0), (c[0] + e, c[1] + e, H + h + r * slope + 1.5))


def _grad(f, p, e=0.35):
    I = np.eye(3) * e
    return _n(np.array([float((f.sample([p + I[i]]) - f.sample([p - I[i]]))[0]) for i in range(3)]))


def _foot(f, c, fwd, up, s, toes, grip):
    """Eagle's foot at c. toes: [(angle, length)]; grip: how far the toes curl down (mm)."""
    rf = config.r_feature
    fwd, up = _n(fwd), _n(up)
    lat = np.cross(fwd, up)
    ops = [("add", Sphere(c, 1.0 * s), 0.3)]
    for a, L in toes:
        d = _n(fwd * math.cos(math.radians(a)) + lat * math.sin(math.radians(a)))
        q = [c, c + d * L * 0.36 + up * 0.35 * s, c + d * L * 0.74 - up * grip * 0.3, c + d * L - up * grip * 0.75]
        ops.append(("add", _limb(q, [0.85 * s, 0.72 * s, 0.66 * s, 0.6 * s], 5), 0.2))
        for t in (0.38, 0.72):  # knuckles and pads
            m = q[1] if t < 0.5 else q[2]
            ops.append(("add", Ellipsoid(m + up * 0.12 * s, np.array([0.78, 0.78, 0.74]) * s), 0.18))
        if not config.FDM:
            for t in np.linspace(0.18, 0.9, 7):  # scutes over the toe
                m = c + d * L * t + up * (0.35 * s if t < 0.5 else -grip * (t - 0.45) * 1.2)
                ops.append(("sub", _limb([m + lat_ + up * 0.45 * s for lat_ in (-np.cross(d, up) * 0.7 * s, up * 0.42 * s, np.cross(d, up) * 0.7 * s)], [0.09] * 3, 3), 0.05))
        e = q[-1]
        ops.append(("add", _limb([e + up * 0.1, e + d * 0.95 * s + up * 0.15 * s, e + d * 1.6 * s - up * 0.75 * s, e + d * 1.5 * s - up * 1.75 * s],
                                 [0.6 * s, 0.52 * s, rf(0.38 * s), config.fdm_pick(0.31, 0.55)], 5), 0.08))  # talon
    return ops


def build():
    return rustmodel.build("thunderbird", INFO)  # dnd-models/src/models/thunderbird.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/thunderbird.py",
#  "items": [
#   {"id": "detail:thunderbird", "name": "Thunderbird", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["mountain"],
#     "features": ["crag", "feathered wings", "giant eagle", "lightning"],
#     "origin": ["native american"],
#     "pose": ["landing on a crag, wings raised, a lightning bolt in one foot"],
#     "race": ["thunderbird"],
#     "role": ["storm"],
#     "weapons": ["beak", "lightning", "talons"]}}
#  ]}
# ///
