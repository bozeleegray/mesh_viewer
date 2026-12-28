"""Hippocampus, Large, 50 mm base: the sea-horse of Greek myth, a horse in front and a great fish behind. It
bursts up through the crest of a breaking wave with both forelegs striking, neighing, its webbed crest raised,
while its scaled tail sweeps round the base through the surf and lifts a broad forked fluke beside it.

Built here (detail pass):
- Body: one swept form from the poll to the tail tip (`Sweep`): every voxel is given its place along the spine,
  round the section and out from it, so horse and fish are a single skin with no seam. Overlapping scales grow
  out of the hide behind the shoulder and shrink with the tail; the belly carries transverse plates.
- Fins: webbed membranes on raked rays with scalloped edges. The mane crest and the tail's dorsal fin are keyed
  to the sweep; the fluke, cheek, fetlock and hip fins are cupped fans (`fan`).
- Head: open jaws with teeth and tongue, flared nostrils, lidded eyes, facial crests, cupped ears.
- Forelegs: separate shoulder, forearm and cannon masses, knees and hooves with a coronet and a flat sole.
- Sea: a swell that heaps up into a breaking wave under the chest, with a ragged lip of foam spilling off its crest.
- Props: a barnacled amphora adrift in the surf, and a rock with a starfish.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import config, rustmodel
from detailkit.sdf import Box, Cone, Ellipsoid, rot_matrix, Sphere
from detailed.undead import Tube

META = {"name": "Hippocampus", "diam": 50.0, "size": "L", "height": 33.0, "color": (70, 120, 130)}
TAGS = {"category": "monster", "race": "hippocampus", "creature_type": "beast", "role": "steed",
        "weapons": ["hooves", "bite"], "gear": [], "armor": "none",
        "features": ["fish tail", "webbed fin crest", "scales", "waves", "forked fluke", "amphora", "starfish"],
        "pose": "rearing out of a breaking wave, forelegs striking, tail swept round the base"}
INFO = {}


def _step(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0, 1)
    return t * t * (3 - 2 * t)


def head_ops(poll, R, s):
    """Neighing horse head; local x left, y forward along the face, z up from the face."""
    rf = config.r_feature
    T = lambda x, y, z: poll + R @ np.array([x, y, z], float) * s  # noqa: E731
    E = lambda q, r, M=np.eye(3): Ellipsoid(T(*q), np.array(r, float) * s, R @ M)  # noqa: E731
    C = lambda a, b, r0, r1: Cone(T(*a), T(*b), r0 * s, r1 * s)  # noqa: E731
    ops = [("add", E((0, 0.8, 0.1), (1.4, 1.8, 1.45)), 0.8),
           ("add", C((0, 1.6, 0.45), (0, 6.0, 0.1), 1.1, 0.8), 0.5),
           ("add", C((0, 2.4, -0.3), (0, 6.3, -0.3), 1.05, 0.85), 0.4),
           ("add", E((0, 6.8, -0.15), (1.0, 1.05, 0.98)), 0.4),
           ("add", C((0, 1.6, -1.6), (0, 5.8, -3.1), 0.95, 0.6), 0.5),
           ("add", E((0, 5.9, -3.15), (0.78, 0.85, 0.62)), 0.25)]
    for x in (-1, 1):
        ops += [("add", E((x * 0.72, 1.8, -0.95), (0.72, 1.6, 1.45), rot_matrix(-18, 0, 0)), 0.3),  # cheek
                ("add", C((x * 0.92, 2.9, -0.15), (x * 0.72, 4.9, -0.2), 0.24, 0.16), 0.25),  # facial crest
                ("add", E((x * 0.98, 2.2, 0.55), (0.45, 0.8, 0.6)), 0.3),  # orbit
                ("sub", E((x * 1.45, 2.35, 0.5), (0.3, 0.6, 0.42)), 0.1),
                ("add", Sphere(T(x * 1.16, 2.35, 0.5), 0.4 * s), 0.03),
                ("add", Tube([T(x * 1.12, 1.6, 0.6), T(x * 1.42, 2.1, 0.95), T(x * 1.38, 2.6, 0.92), T(x * 1.1, 3.1, 0.55)],
                             [rf(0.24)] * 4), 0.1),  # upper lid
                ("add", E((x * 0.62, 7.35, 0.25), (0.42, 0.6, 0.52)), 0.2),  # nostril
                ("sub", E((x * 0.92, 7.6, 0.28), (0.32, 0.34, 0.3)), 0.08)]
        # ear: leaf, cupped forward and out
        M = R @ rot_matrix(28, x * 20, -x * 25)
        ec = T(x * 0.8, -0.1, 2.35)
        t = config.fdm_pick(0.42, 0.62)
        ops += [("add", Ellipsoid(ec, np.array([0.62, t, 1.6]) * s, M), 0.25),
                ("sub", Ellipsoid(ec + M @ np.array([0, t * 1.05, 0.15]) * s, np.array([0.36, t * 0.7, 1.0]) * s, M), 0.08)]
    w = config.fdm_pick(0.0, 0.06)
    ops += [("add", Tube([T(0, 3.2, -2.0), T(0, 4.8, -2.15), T(0, 6.0, -2.35)], [0.55 * s, 0.5 * s, 0.38 * s]), 0.1),  # tongue
            ("add", Box(T(0, 7.15, -1.0), np.array([0.52 + w, 0.32 + w, 0.36]) * s, 0.1, R), 0.05),  # incisors
            ("add", Box(T(0, 6.45, -2.72), np.array([0.44 + w, 0.28 + w, 0.36]) * s, 0.1, R), 0.05)]
    for x in (-0.25, 0.0, 0.25):
        ops.append(("sub", Box(T(x, 7.6, -1.15), np.array([0.05, 0.3, 0.25]) * s, 0.0, R), 0.02))
    return ops, T


def build():
    return rustmodel.build("hippocampus", INFO)  # dnd-models/src/models/hippocampus.rs


def measure_height(m):
    """Top of the poll above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hippocampus.py",
#  "items": [
#   {"id": "detail:hippocampus", "name": "Hippocampus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "preview": "dnd-minis/previews/detail/hippocampus.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "environment": ["water"],
#     "features": ["amphora", "fish tail", "forked fluke", "scales", "starfish", "waves", "webbed fin crest"],
#     "origin": ["greek", "roman"],
#     "pose": ["rearing out of a breaking wave, forelegs striking, tail swept round the base"],
#     "race": ["hippocampus"],
#     "role": ["steed"],
#     "weapons": ["bite", "hooves"]}}
#  ]}
# ///
