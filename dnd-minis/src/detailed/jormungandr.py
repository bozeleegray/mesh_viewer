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

from detailkit import config, rustmodel
from detailkit.sdf import Displace, Ellipsoid, Field, Func, Noise3, rot_matrix
from detailed.folk import Torus

META = {"name": "Jörmungandr", "diam": 50.0, "size": "L", "height": 20.3, "color": (64, 92, 84)}
TAGS = {"category": "monster", "race": "jormungandr", "creature_type": "monstrosity", "role": "world serpent",
        "weapons": ["bite", "venom"], "gear": [], "armor": "scale",
        "features": ["sea serpent", "biting own tail", "ring of coils", "horns", "dorsal fin crest", "waves",
                     "venom drops"],
        "pose": "coiled in a ring through the sea, biting its own tail"}
INFO = {}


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


def build():
    return rustmodel.build("jormungandr", INFO)  # dnd-models/src/models/jormungandr.rs


def measure_height(m):
    """Crown of the skull above the base top (horns excluded)."""
    return INFO["head_top"]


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
