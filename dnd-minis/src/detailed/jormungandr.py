"""Jörmungandr, Large, 50 mm base: the World Serpent of Norse mythology, which lies in the ocean encircling the
world, biting its own tail. Its great coils rise and dive through a heaving sea round the whole base, and its
horned head rears out of the water to clamp its jaws on the tip of its own tail, venom dripping from the fangs.

Built here:
- Body: one seamless spline tube, once round the base, thickening from the tail tip to the neck, rising in four
  humps and diving between them; the neck rears at the front right and curves over so the head, seen in profile
  from the front, takes the lifted tail tip into its jaws.
- Head, horns, teeth and scale texture from the Young Dragon (`young_dragon.py`); a low fin crest on the neck
  and humps.
- Venom: three teardrops hanging from the upper fangs, one on a strand.
- Sea: a heaving surface over the whole base with wave and foam crests and foam rings where the coils break it,
  after the Bakunawa (`bakunawa.py`).

Base (rocky): the swapped-in 50 mm ground, under the sea.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed import young_dragon as yd
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.undead import Tube, tube_chunks

META = {"name": "Jörmungandr", "diam": 50.0, "size": "L", "height": 20.3, "color": (64, 92, 84)}
TAGS = {"category": "monster", "race": "jormungandr", "creature_type": "monstrosity", "role": "world serpent",
        "weapons": ["bite", "venom"], "gear": [], "armor": "scale",
        "features": ["sea serpent", "biting own tail", "ring of coils", "horns", "dorsal fin crest", "waves",
                     "venom drops"],
        "pose": "coiled in a ring through the sea, biting its own tail"}
HEAD_TOP = None


def sea_field(H, R_top, W, seed, rng, tubes, crests=22):
    """Heaving sea over the whole base top, with wave crests and foam rings where the tubes [(points, radii)]
    break the surface at level W. Also used by the Kraken."""
    sea = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 4.5), config.vox(0.13))
    nz = Noise3(2.2, seed + 1)
    nf = Noise3(0.8, seed + 2)

    def water(X, Y, Z):
        swell = (0.32 * np.sin(0.75 * X + 0.35 * Y + 1.6 * nz(X, Y, Z * 0)) +
                 0.18 * np.sin(1.3 * Y - 0.5 * X) + 0.16 * nf(X, Y, Z * 0))
        rim = 0.5 * np.maximum(np.sqrt(X ** 2 + Y ** 2) - (R_top - 2.8), 0.0)
        return np.maximum(Z - (W - 0.15 + swell - rim), np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.5))

    sea.add(Func(water, (-R_top, -R_top, H - 0.7), (R_top, R_top, W + 1.0)))
    wave = lambda X, Y, Z: 0.3 * nf(X, Y, Z)  # noqa: E731
    for j in range(crests):  # wave crests: curled ridges inside and outside the ring
        a = j * 2 * math.pi / crests * 3 + rng.uniform(-0.3, 0.3)
        rad = (rng.uniform(3.0, 11.0), 8.0, 20.6)[j % 3] if j % 3 != 1 else rng.uniform(4.0, 11.0)
        c = np.array([math.cos(a) * rad, math.sin(a) * rad, W])
        yaw = math.degrees(a) + 90
        sea.add(Displace(Ellipsoid(c, (2.7, 0.9, 0.85), rot_matrix(0, 0, yaw)), wave, 0.3), k=0.7)
        sea.add(Displace(Ellipsoid(c + np.array([0, 0, 0.55]) - 0.35 * np.array([math.cos(a), math.sin(a), 0]),
                                   (1.7, 0.6, 0.55), rot_matrix(0, 0, yaw)), wave, 0.3), k=0.35)
    for P, r in tubes:  # foam rings where coils break the surface
      for i in range(1, len(P)):
        a, b = P[i - 1], P[i]
        if (a[2] - W) * (b[2] - W) < 0:
            q = a + (b - a) * (W - a[2]) / (b[2] - a[2])
            sea.add(Displace(Torus(q, np.array([0, 0, 1.0]), r[i] + 0.75, 0.6), wave, 0.3), k=0.35)
    X, Y, Zg = sea.grid()
    sea.d = np.maximum(sea.d, (H - 0.6) - np.broadcast_to(Zg, sea.d.shape)).astype(np.float32)
    sea.d = np.maximum(sea.d, np.sqrt(np.broadcast_to(X, sea.d.shape) ** 2 + np.broadcast_to(Y, sea.d.shape) ** 2)
                       - (R_top - 0.3)).astype(np.float32)
    sea.d[sea.d == 0] = 1e-4
    return sea


def build(seed=2083):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    W = H + 1.4  # sea level
    h = config.vox(config.fdm_pick(0.11, 0.12))
    # ---- head: seen in profile from the front, jaws toward -X
    hc, hR = np.array([2.6, -15.0, W + 17.0]), rot_matrix(20, 0, -76)
    Q = lambda q: hc + hR @ np.array(q, float)  # noqa: E731
    hb, det, info = yd.head_ops(hc, hR, jaw_open=33.0)
    # ---- the one body tube, ordered from the neck end back to the tail tip in the mouth
    ctrl = [Q((0, 1.6, -0.4)), Q((0, 4.6, -0.2))]
    ctrl += [(10.4, -13.6, W + 16.4), (12.8, -11.4, W + 10.0), (13.4, -9.4, W + 2.5)]

    def ring(a, rad, z):
        a = math.radians(a)
        return (rad * math.cos(a), rad * math.sin(a), W + z)

    ctrl.append(ring(-30, 16.2, -2.6))
    for a in (2, 58, 112, 164):  # four humps round the ring, diving between them
        ctrl += [ring(a - 14, 16.3, 1.4), ring(a, 16.3, 5.6), ring(a + 14, 16.3, 1.4), ring(a + 28, 16.0, -2.6)]
    ctrl.pop()
    ctrl += [ring(-165, 16.2, -2.4), ring(-138, 16.4, -0.4), (-9.6, -14.6, W + 4.2),
             Q((0, -8.8, -4.2)), Q((0, -6.0, -2.9)), Q((0, -3.6, -2.45)), Q((0, -1.2, -2.0))]
    P = yd.catmull(ctrl, 9)
    s = yd.arclen(P)
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    L = s[-1]
    r = np.interp(L - s, [0, 9, 28, 65, L - 18, L - 4, L], [0.8, 1.1, 1.65, 2.1, 2.6, 2.4, 2.1])
    r = np.maximum(r, config.r_haft(0.5))
    dors = []
    for p, t, sv in zip(P, T, s):
        hint = _n((0.7, -0.1, 0.7)) if sv < 24 else np.array([0, 0, 1.0])
        dors.append(_n(hint - t * (hint @ t)))
    dors = np.asarray(dors)
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 26.0), h)
    f.apply_ops(hb)  # head first: its gape cut must not cut the tail
    f.apply_ops([("add", tb, 0.15) for tb in tube_chunks(P, list(r), 20, exact=True)])
    yd.scale_pass(f, P, r, s, T, dors, [(info["mouth0"], info["mouth1"], 1.0)], seed=seed)
    for op, p, k in det:
        f.apply(p, op, k)
    yd.eye_details(f, info)
    # ---- low fin crest along the neck and the humps' backs
    t_fin = config.fdm_pick(0.7, 1.1)
    for sv in np.arange(2.5, L - 14.0, 1.35):
        i = int(np.searchsorted(s, sv))
        p, t, d, rr = P[i], T[i], dors[i], r[i]
        if p[2] < W + 0.6:
            continue
        lf = 0.5 + 0.45 * rr
        base = p + d * (rr - 0.35)
        f.add(FlatCone(base, base + d * lf + t * lf * 0.7, 0.3 * lf + 0.3, rf(0.15), t_fin, side=t, rr=0.3 * t_fin), k=0.2)
    # ---- venom: teardrops hanging from the upper fangs
    for sx, i, strand in ((1, 1, 2.0), (1, 3, 0.5), (-1, 1, 0.8)):
        u = i / (config.fdm_pick(7, 5) - 1)
        x, y = sx * (0.95 + 0.45 * u), -6.3 + 4.9 * u
        ln = 0.95 if i == 1 else 0.6 - 0.15 * u
        tip = Q((x * 0.97, y - 0.06, -0.95 - ln * 0.8))
        out = hR @ np.array([sx * 0.45, 0, 0])
        a = tip + out - np.array([0, 0, 0.5])
        b = a - np.array([0, 0, strand])
        f.add(Cone(tip, a, rf(0.3), rf(0.3)), k=0.1)
        f.add(Cone(a, b, rf(0.3), rf(0.25)), k=0.1)
        c = b - np.array([0, 0, 0.55])
        f.add(Sphere(c, config.fdm_pick(0.45, 0.6)), k=0.1)
        f.add(Cone(b + np.array([0, 0, 0.15]), c, rf(0.2), 0.4), k=0.15)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(info["top"], (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m = f.to_manifold()
    sea = sea_field(H, R_top, W, seed, rng, [(P, r)])
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + sea.to_manifold() + m


def measure_height(m):
    """Crown of the skull above the base top (horns excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jormungandr.py",
#  "items": [
#   {"id": "detail:jormungandr", "name": "Jörmungandr", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 20.3, "preview": "dnd-minis/previews/detail/jormungandr.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["monstrosity"],
#     "environment": ["coast", "water"],
#     "features": ["biting own tail", "dorsal fin crest", "horns", "ring of coils", "sea serpent", "venom drops", "waves"],
#     "origin": ["norse"],
#     "pose": ["coiled in a ring through the sea, biting its own tail"],
#     "race": ["jormungandr"],
#     "role": ["world serpent"],
#     "weapons": ["bite", "venom"]}}
#  ]}
# ///
