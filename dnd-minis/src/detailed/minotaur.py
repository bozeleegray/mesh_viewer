"""Minotaur, Large, 50 mm base: a bull-headed brute standing its ground in the labyrinth, head lowered
and horns forward, bellowing, its right fist round the haft of a great double-bitted axe planted on
the floor beside it and its left fist raised in a guard beside the head, elbow flung out and back.

Body (on the Ogre kit's limbs: `ogre.arm_ops`, `ogre.leg_ops2`, `ogre.grip_ops`, `ogre.fist_ops`) but
lean and heavily muscled instead of fat: a V-shaped torso with broad slab pectorals, a six-pack of
rectus segments between the obliques and serratus, lats flaring under the arms and a huge trapezius
hump rising into the bull neck. Thighs carved with the grooves between the quadriceps, the vastus
medialis teardrop, the IT band and the hamstrings, the calf split between its two heads, and coarse
hide hair over thighs, shins, hips and buttocks. Legs end in shaggy fetlocks over big cloven hooves
(scaled to carry the mass) with dewclaws behind.
Head: a broad bull skull lowered on the neck, a flat poll with a tangle of curls between the horn
roots, a short deep muzzle to a wide moist nose pad with flared nostrils and a ring through the septum,
side-set eyes under heavy brows, the lower jaw dropped in a bellow with a lip rim and the tongue lying
in the floor of the mouth, horizontal ears and thick horns of oval (flattened) section sweeping out,
forward and up to sharp tips, with raised growth ridges near the roots and lengthwise grain beyond.
Hide: faint large-scale variation; coarse hair on the chest, down the belly and on the forearms; a
bull's tail with a tuft.
Gear: a wrap of overlapping hide strips hung all round a thick belt (seamed edges, notched ragged hems,
ending above the knee) with a bronze disc buckle; a greataxe with a wrapped haft, a bronze butt cap and
two crescent bits bevelled to their edges.

Base (flagstone): the labyrinth floor with a broken stretch of block wall behind, its courses bedded
in recessed mortar, the blocks chipped at their edges and pitted, one fallen from the top course lying
tilted on the floor; rubble and a skull.

Engraved HP 76 (SRD 5.1 Minotaur).

Conventions: millimetres, Z up, the minotaur faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailed.biped import lerp
from detailed.canine import _basis, _n, _tip
from detailed.folk import Torus
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, rot_matrix

META = {"name": "Minotaur", "diam": 50.0, "size": "L", "height": 52.0, "color": (132, 98, 74)}
TAGS = {"category": "monster", "race": "minotaur", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["greataxe"], "gear": ["belt", "hide kilt", "nose ring"], "armor": "none",
        "features": ["bull head", "horns", "hooves", "tail", "muscular", "nose ring"],
        "pose": "standing its ground, bellowing, axe planted"}
INFO = {}


def build():
    return rustmodel.build("minotaur", INFO)  # dnd-models/src/models/minotaur.rs


# used by other figures
def bull_head_ops(c, R, s=1.0, jaw_open=18.0):
    """Bull head facing local -Y. Returns (body ops, detail ops, info)."""
    C = np.asarray(c, float)
    sq = lambda q: np.array([q[0], q[1] if q[1] > -1.5 else -1.5 + (q[1] + 1.5) * 0.68, q[2]])  # short, blunt muzzle
    P = lambda q: C + R @ (s * sq(np.asarray(q, float)))  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(q), np.asarray(rad, float) * s, R if rr is None else R @ rr)  # noqa: E731
    rf = config.r_feature
    body, det = [], []
    body += [("add", E((0, 0.2, 0.4), (2.5, 2.6, 2.3)), 0.0),  # cranium
             ("add", E((0, -1.2, 1.3), (2.3, 1.6, 1.1)), 0.7),  # broad flat forehead to the poll
             ("add", E((0, -3.0, -0.4), (1.75, 1.9, 1.45)), 0.9),  # upper muzzle
             ("add", E((0, -4.6, -0.9), (1.9, 1.3, 1.4)), 0.6),  # muzzle, deep and broad
             ("add", E((0, -5.6, -1.0), (2.0, 0.6, 1.3)), 0.4)]  # wide nose pad
    for sx in (-1, 1):
        body += [("add", E((sx * 1.85, -1.6, 0.45), (0.75, 0.9, 0.65)), 0.4),  # brow over the side-set eye
                 ("add", E((sx * 1.9, -0.4, -0.9), (0.95, 1.6, 1.3)), 0.6),  # cheek / masseter
                 ("add", E((sx * 1.3, -5.0, -0.8), (0.65, 0.75, 0.7)), 0.3)]  # nostril wing
    # lower jaw, hinged behind the cheek and dropped for the bellow
    piv = np.array([0, -0.6, -1.2])
    Rj = rot_matrix(jaw_open, 0, 0)
    J = lambda q: P(piv + Rj @ (np.asarray(q, float) - piv))  # noqa: E731
    body.append(("sub", Ellipsoid(P((0, -4.3, -1.9)), np.array([1.25, 2.2, 0.45]) * s, R @ rot_matrix(jaw_open * 0.5, 0, 0)), 0.15))
    body += [("add", Ellipsoid(J((0, -2.6, -2.15)), np.array([1.45, 2.3, 0.75]) * s, R @ Rj), 0.5),
             ("add", Ellipsoid(J((0, -4.4, -2.1)), np.array([1.1, 1.0, 0.6]) * s, R @ Rj), 0.4),
             ("add", Ellipsoid(J((0, -4.3, -1.62)), np.array([1.0, 0.5, 0.32]) * s, R @ Rj), 0.2)]  # lower lip rim
    # tongue lying in the floor of the mouth, behind the lip, its tip curled up against the lower teeth
    det += [("add", Ellipsoid(J((0, -2.9, -1.72)), np.array([0.72, 1.25, 0.26]) * s, R @ Rj @ rot_matrix(-6, 0, 0)), 0.12),
            ("add", Ellipsoid(J((0, -3.85, -1.6)), np.array([0.55, 0.38, 0.22]) * s, R @ Rj), 0.08),
            ("sub", Cone(J((0, -2.0, -1.47)), J((0, -3.8, -1.37)), 0.07 * s), 0.03)]  # median groove of the tongue
    for sx in (-1, 1):  # flat grinding teeth showing in the gape
        for k in range(3):
            det.append(("add", Ellipsoid(P((sx * 0.95, -4.0 - 0.55 * k, -1.85)), np.array([0.28, 0.25, 0.22]) * s, R), 0.04))
    # nostrils, eyes, brows
    for sx in (-1, 1):
        det.append(("sub", Ellipsoid(P((sx * 0.8, -6.15, -0.75)), np.array([0.42, 0.35, 0.3]) * s, R @ rot_matrix(0, 0, sx * 30)), 0.12))
        det.append(("add", Sphere(P((sx * 2.15, -2.0, 0.25)), 0.5 * s), 0.08))  # eye
        det.append(("add", E((sx * 2.1, -2.05, 0.68), (0.62, 0.55, 0.22)), 0.12))  # heavy upper lid
        det.append(("sub", Cone(P((sx * 0.9, -6.1, -1.4)), P((sx * 0.2, -6.15, -1.75)), 0.08 * s), 0.04))  # nose-pad crease
    det.append(("sub", Cone(P((0, -6.15, -0.6)), P((0, -6.1, -1.7)), 0.1 * s), 0.05))  # median groove of the nose
    # horizontal ears below the horn roots
    for sx in (-1, 1):
        b0, tip = P((sx * 2.3, 0.3, 0.9)), P((sx * 4.1, 0.7, 0.4))
        det.append(("add", Cone(b0, tip, 0.85 * s, rf(0.3)), 0.3))
        det.append(("sub", Ellipsoid(lerp(b0, tip, 0.55) + R @ np.array([0, -0.38, 0]) * s,
                                     np.array([0.85, 0.3, 0.42]) * s, R), 0.1))  # ear cup, opening forward
    # horns: thick roots on the poll, sweeping out, forward and up, ringed near the base
    horns = []
    for sx in (-1, 1):
        h0, h1, h2 = P((sx * 1.6, -0.5, 1.9)), P((sx * 6.0, -0.6, 2.6)), P((sx * 6.6, -2.8, 6.2))
        det += oval_horn_ops(h0, h1, h2, 1.45 * s, R @ np.array([0, 0, 1.0]), flat=0.7)
        horns.append((h0, h1, h2))
    curls = [P((x, y, 2.0 + 0.25 * math.cos(3 * x))) for x in np.linspace(-1.2, 1.2, 5) for y in (-1.4, -0.7, 0.0)]
    info = {"horns": horns, "curls": curls, "nose": P((0, -6.1, -1.0)), "top": P((0, -0.6, 1.8))}
    return body, det, info


def oval_horn_ops(h0, h1, h2, r0, up, flat=0.7, n=28):
    """Horn along a quadratic Bezier with an oval cross-section (flattened along up, the poll's normal),
    tapering to a point; flattening eases toward round at the tip."""
    h0, h1, h2 = (np.asarray(p, float) for p in (h0, h1, h2))
    ts = np.linspace(0, 1, n)
    pts = [(1 - t) ** 2 * h0 + 2 * (1 - t) * t * h1 + t * t * h2 for t in ts]
    ops = []
    for i, t in enumerate(ts[:-2]):
        tg = _n(pts[i + 1] - pts[i])
        seg = float(np.linalg.norm(pts[i + 1] - pts[i]))
        r = max(r0 * (1 - t) ** 1.15, _tip(0.2))
        fl = flat + (1 - flat) * t
        ops.append(("add", Ellipsoid(pts[i], np.array([r, r * fl, seg * 1.1 + 0.1]), _basis(tg, up)), 0.25))
    ops.append(("add", Cone(pts[-3], pts[-1] + _n(pts[-1] - pts[-2]) * 0.2, max(r0 * (1 - ts[-3]) ** 1.15, _tip(0.2)), _tip(0.16)), 0.1))
    return ops


def hoof_ops(ankle, fwd, g, s=1.0):
    """Shaggy fetlock over a cloven hoof standing on the ground plane g. Returns (ops, det)."""
    a = np.asarray(ankle, float)
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.cross(f, (0, 0, 1))
    B = _basis((0, 0, 1), f)
    c = np.array([a[0], a[1], g]) + f * 0.8 * s
    ops = [("add", Cone(a, c + np.array([0, 0, 2.3 * s]) - f * 0.6 * s, 2.15 * s, 1.95 * s), 0.8),  # pastern
           ("add", Ellipsoid(a - f * 1.4 * s - np.array([0, 0, 0.6 * s]), np.array([1.4, 1.3, 1.6]) * s, B), 0.7)]  # fetlock joint
    det = []
    for sxx in (-1, 1):  # two claws of the cloven hoof, flat-soled, toes rounded
        q = c + sd * sxx * 1.05 * s
        det.append(("add", Ellipsoid(q + np.array([0, 0, 0.9 * s]), np.array([1.15, 2.2, 1.35]) * s, B @ rot_matrix(-12, 0, 0)), 0.25))
        det.append(("add", Ellipsoid(q + f * 0.9 * s + np.array([0, 0, 0.35 * s]), np.array([0.95, 1.2, 0.6]) * s, B), 0.3))
    det.append(("sub", Box(c + f * 1.6 * s + np.array([0, 0, 0.9 * s]), np.array([0.14, 1.6, 1.6]) * s, 0.05, B), 0.06))  # the cleft
    det.append(("add", Torus(c + np.array([0, 0, 2.25 * s]), (0, 0, 1), 1.95 * s, config.r_feature(0.22)), 0.1))  # coronet band
    for sxx in (-1, 1):  # dewclaws behind
        det.append(("add", Ellipsoid(a - f * 2.4 * s + sd * sxx * 0.8 * s - np.array([0, 0, 1.3 * s]),
                                     np.array([0.45, 0.5, 0.55]) * s, B), 0.12))
    return ops, det


def measure_height(m):
    """Top of the poll above the base top (horns excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/minotaur.py",
#  "items": [
#   {"id": "detail:minotaur", "name": "Minotaur", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 52.0, "preview": "dnd-minis/previews/detail/minotaur.jpg", "hp": 76, "armor_class": 14, "challenge": 3.0, "stat_block": "Minotaur (SRD 5.1)", "engraved": "HP 76",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["abyss", "caves", "plane-of-earth", "underdark"],
#     "features": ["bull head", "hooves", "horns", "muscular", "nose ring", "tail"],
#     "gear": ["belt", "hide kilt", "nose ring"],
#     "origin": ["greek", "roman"],
#     "pose": ["standing its ground, bellowing, axe planted"],
#     "race": ["minotaur"],
#     "role": ["brute"],
#     "weapons": ["greataxe"]}}
#  ]}
# ///
