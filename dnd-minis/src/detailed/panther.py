"""Panther (new monster), Medium, 25 mm base: a black panther stalking low across a rocky ledge,
shoulder blades jutting above the back line, head carried low and forward in a snarl, the left
forepaw lifted mid-step and the long tail swept round the left side of the base, its tip curling up.

Body: a long, low, muscular cat. A deep chest and heavy shoulders, the shoulder blades standing up
over the back in the stalk, a straight back, a slim loin and powerful rounded haunches. Forelegs on
the Wolf's leg kit (`wolf.foreleg_ops`) with extra forearm muscle, broad round paws (`wolf.paw_ops`
scaled up, pads on the raised paw); hind legs crouched and coiled (thigh, stifle forward, hock back).
A long, thick tail of near-even width, swept along a Catmull-Rom spline.

Head: a short, broad feline skull: a rounded cranium, a short muzzle with full whisker pads and
whisker-root dots (resin), a broad nose leather, forward-facing almond eyes under heavy brows, small
rounded ears laid back for the snarl, the jaw dropped with long upper and lower canines, small
incisors and a tongue, and snarl wrinkles across the nose bridge (resin). Coat: short and sleek,
a fine grain over a faint ripple.

Realism pass: the coat grain now runs along the body, down each leg and along the tail
(`spinefur.spine_hair` with per-leg frames) instead of the world-aligned streaks that drew contour
rings round the haunches, shoulders and tail; the loose belly skin (primordial pouch) hangs under
the loin; the tail tapers from a heavy root to a rounded tip instead of ending in a club.

Base (rocky): a weathered boulder behind the right hind leg, a gnawed bone, grass tufts and pebbles.

Engraved HP 13 (SRD 5.1 Panther).

Conventions: millimetres, Z up, the panther faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailed.canine import FlatCone, _n, _tip
from detailed.parts import bezier_tube_ops
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid, Sphere, rot_matrix

META = {"name": "Panther", "diam": 25.0, "size": "M", "height": 12.0, "color": (92, 92, 100)}
TAGS = {"category": "monster", "race": "panther", "creature_type": "beast", "role": "ambusher",
        "weapons": ["bite", "claws"], "gear": ["bone"], "armor": "none",
        "features": ["snarl", "sleek fur", "long tail", "fangs", "whiskers"], "pose": "stalking low, paw raised"}
INFO = {}


def build():
    return rustmodel.build("panther", INFO)  # dnd-models/src/models/panther.rs


# used by other figures
def head_ops(c, R, s=1.0, jaw_open=30.0):
    """Short, broad snarling cat head (local -Y forward, +X the figure's left).
    Returns (body ops, detail ops, ear ops, info)."""
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))
    E = lambda q, rad, rr=None: Ellipsoid(P(q), np.asarray(rad, float) * s, R if rr is None else R @ rr)
    rf = config.r_feature
    body, det, ears = [], [], []
    body.append(("add", E((0, 0.25, 0.1), (1.45, 1.55, 1.2)), 0.0))  # rounded cranium
    body.append(("add", E((0, 1.1, 0.55), (0.4, 0.9, 0.45)), 0.35 * s))  # sagittal crest
    body.append(("add", E((0, -0.75, 0.42), (1.1, 0.75, 0.66)), 0.4 * s))  # forehead
    for sx in (-1, 1):
        body.append(("add", E((sx * 1.18, -0.45, -0.35), (0.72, 1.0, 0.72)), 0.4 * s))  # zygomatic cheeks
        body.append(("add", E((sx * 0.7, -1.3, 0.58), (0.5, 0.36, 0.24), rot_matrix(0, -sx * 14, 0)), 0.2 * s))  # heavy brows
        body.append(("add", E((sx * 0.46, -2.05, -0.5), (0.5, 0.5, 0.45)), 0.25 * s))  # whisker pads
    body.append(("add", E((0, -1.55, -0.2), (0.82, 0.9, 0.66)), 0.4 * s))  # short muzzle
    body.append(("add", E((0, -1.85, 0.12), (0.46, 0.75, 0.38)), 0.3 * s))  # nose bridge
    # open mouth: cut the gape, then the lower jaw swung down about its hinge
    body.append(("sub", E((0, -1.7, -0.98), (0.62, 1.15, 0.3), rot_matrix(jaw_open * 0.45, 0, 0)), 0.1 * s))
    piv = np.array([0, -0.2, -0.75])
    Rj0 = rot_matrix(jaw_open, 0, 0)
    J = lambda q: C + s * (R @ (piv + Rj0 @ (np.asarray(q, float) - piv)))
    Rj = R @ Rj0
    body.append(("add", Ellipsoid(J((0, -1.2, -1.05)), np.array([0.75, 1.1, 0.38]) * s, Rj), 0.3 * s))  # lower jaw
    body.append(("add", Ellipsoid(J((0, -1.95, -1.08)), np.array([0.45, 0.4, 0.32]) * s, Rj), 0.2 * s))  # chin
    body.append(("add", Ellipsoid(J((0, -1.45, -0.86)), np.array([0.42, 0.95, 0.16]) * s, Rj), 0.08 * s))  # tongue
    # ---- crisp details
    det.append(("add", E((0, -2.45, -0.1), (0.36, 0.22, 0.22)), 0.1 * s))  # broad nose leather
    for sx in (-1, 1):
        det.append(("sub", Sphere(P((sx * 0.15, -2.66, -0.16)), 0.09 * s), 0.03 * s))  # nostrils
    det.append(("sub", Cone(P((0, -2.6, -0.3)), P((0, -2.45, -0.62)), 0.06 * s), 0.04 * s))  # philtrum
    if not config.FDM:
        for k in range(3):  # snarl wrinkles across the nose bridge
            y = -1.45 - 0.22 * k
            det.append(("sub", Cone(P((-0.42, y, 0.28 - 0.03 * k)), P((0.42, y, 0.28 - 0.03 * k)), 0.05 * s), 0.04 * s))
    eyes = []
    for sx in (-1, 1):
        sl = rot_matrix(0, -sx * 12, 0)
        ec = (sx * 0.68, -1.32, 0.2)
        det.append(("sub", E((ec[0], ec[1] - 0.08, ec[2]), (0.46, 0.28, 0.28), sl), 0.08 * s))  # almond socket
        det.append(("add", Sphere(P(ec), 0.32 * s), 0.03 * s))  # eyeball, forward-facing
        det.append(("add", E((ec[0], ec[1] - 0.15, ec[2] + 0.25), (0.44, 0.22, 0.12), sl), 0.06 * s))  # upper lid, lowered
        det.append(("add", E((ec[0], ec[1] - 0.14, ec[2] - 0.24), (0.38, 0.2, 0.09), sl), 0.05 * s))  # lower lid
        if not config.FDM:  # slit pupil, whisker-root dots
            det.append(("sub", Cone(P((ec[0], ec[1] - 0.33, ec[2] - 0.15)), P((ec[0], ec[1] - 0.33, ec[2] + 0.15)), 0.05 * s), 0.02 * s))
            for j, (dz, dy) in enumerate(((0.12, -0.15), (-0.08, -0.05), (-0.28, 0.05))):
                for i in range(3):
                    q = (sx * (0.72 + 0.1 * i), -2.2 + dy + 0.18 * i, -0.45 + dz)
                    det.append(("add", Sphere(P(q), rf(0.07 * s)), 0.015 * s))
        # canines: long, the upper ones overlapping the lower lip line
        det.append(("add", Cone(P((sx * 0.4, -2.2, -0.75)), P((sx * 0.38, -2.15, -1.55)), rf(0.21 * s), _tip(0.07 * s)), 0.05 * s))
        det.append(("add", Cone(J((sx * 0.36, -1.95, -0.92)), J((sx * 0.35, -2.0, -0.3)), rf(0.19 * s), _tip(0.07 * s)), 0.05 * s))
        # lips drawn back from the teeth
        det += bezier_tube_ops(P((sx * 0.8, -1.0, -0.82)), P((sx * 0.72, -1.7, -0.82)), P((sx * 0.3, -2.35, -0.78)),
                               0.17 * s, 0.14 * s, n=6, k=0.06 * s)
        det += bezier_tube_ops(J((sx * 0.62, -0.95, -1.0)), J((sx * 0.55, -1.6, -0.98)), J((sx * 0.22, -2.1, -0.95)),
                               0.16 * s, 0.13 * s, n=6, k=0.06 * s)
        for k in range(2):  # premolars
            yk = -1.4 + 0.35 * k
            det.append(("add", Cone(P((sx * 0.56, yk, -0.78)), P((sx * 0.56, yk, -1.08)), rf(0.15 * s), _tip(0.07 * s)), 0.03 * s))
        eyes.append(P(ec))
    for k in range(4):  # small incisors between the canines
        x = -0.24 + 0.16 * k
        det.append(("add", Sphere(P((x, -2.32, -0.82)), rf(0.11 * s)), 0.03 * s))
        det.append(("add", Sphere(J((x * 0.9, -2.05, -0.88)), rf(0.1 * s)), 0.03 * s))
    # ears: small and rounded, set wide, laid back and out for the snarl, each cupped
    t = config.fdm_pick(0.6, 1.1)
    for sx in (-1, 1):
        b0 = P((sx * 1.0, 0.55, 0.85))
        tip = P((sx * 1.6, 1.25, 1.45))
        opening = R @ _n((sx * 0.6, -0.6, 0.45))
        side = np.cross(opening, tip - b0)
        ears.append(("add", FlatCone(b0, tip, 0.62 * s, rf(0.32 * s), t, side=side, rr=0.35 * t), 0.2 * s))
        cut = opening * (t * 0.5 + 0.08)
        ears.append(("sub", FlatCone(b0 + (tip - b0) * 0.15 + cut, b0 + (tip - b0) * 0.85 + cut, 0.42 * s, 0.15 * s, 0.5 * s,
                                     side=side), 0.1 * s))
    info = {"eyes": eyes, "nose": P((0, -2.45, -0.1)), "skull": P((0, 0.6, 0.4)), "muzzle": P((0, -1.8, -0.3))}
    return body, det, ears, info


def measure_height(m):
    """Top of the shoulder blades above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/panther.py",
#  "items": [
#   {"id": "detail:panther", "name": "Panther", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 12.0, "preview": "dnd-minis/previews/detail/panther.jpg", "hp": 13, "armor_class": 12, "challenge": 0.25, "stat_block": "Panther (SRD 5.1)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["forest", "grassland", "hills", "jungle"],
#     "features": ["fangs", "long tail", "sleek fur", "snarl", "whiskers"],
#     "gear": ["bone"],
#     "pose": ["stalking low, paw raised"],
#     "race": ["panther"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
