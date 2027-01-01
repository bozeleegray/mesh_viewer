"""Young Green Dragon (#74), Large, 50 mm base: the dragon rears up on its hind legs, forelimbs
clutching the top of a boulder in front of it, neck raised in an S-curve, jaws open in a roar and
wings half-spread in a V behind it. The tail sweeps down and curls round the back of the base,
ending in a spade.

Head: long snout with a nasal ridge and flared nostrils, heavy brow ridges, sunken eyes, two swept
horns with growth rings, cheek horns, a crest of spikes on the skull, fan frills behind the jaw and a
chin frill, open jaws with rows of teeth and a forked tongue. Body: overlapping-scale texture over the
hide (finer on the head, neck and limbs), transverse belly plates from the throat to the groin,
dorsal spines from the head to the tail tip. Wings: arm and four finger bones, membrane at least
0.8 mm thick (1.1 mm with --fdm) billowing between the fingers, with fold creases and a scalloped
trailing edge. Four clawed feet: the hind feet grip the rocky base, the forefeet the boulder.

Realism pass: the trunk, neck and tail are one seamless tube (exact round cones, no blend bulge every
sample); legs, fingers, toes and wing bones are seamless limbs swept through their joints, swelling a little
at knees, hocks and knuckles instead of joint balls; the belly scutes are shingled toward the tail with
edges bowed into a shallow chevron, each a little uneven; the wing fold creases are single tapering ridges.

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""

import numpy as np

from detailkit import config, rustmodel
from detailkit.sdf import Cone, Ellipsoid, rot_matrix
from detailed.canine import FlatCone, _basis, _n, _tip
from detailed.membrane import bezier
from detailed.parts import bezier_tube_ops

META = {"name": "Young Green Dragon", "diam": 50.0, "size": "L", "height": 36.0, "color": (96, 122, 86)}
TAGS = {"category": "monster", "race": "young green dragon", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["horns", "open mouth", "scales", "wings",
        "claws", "tail", "spines"], "pose": "rearing"}
INFO = {}


# ------------------------------------------------------------------ curves
def arclen(P):
    return np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]


# ------------------------------------------------------------------ head
def head_ops(c, R, jaw_open=28.0):
    """Dragon head. c: cranium centre; R: local-to-world rotation (local -Y forward, +Z up).
    Returns (body ops, detail ops, info)."""
    C = np.asarray(c, float)
    P = lambda q: C + R @ np.asarray(q, float)
    E = lambda q, rad, rr=None: Ellipsoid(P(q), rad, R if rr is None else R @ rr)
    hinge = np.array([0, 1.0, -1.15])
    Rj = rot_matrix(jaw_open, 0, 0)
    J = lambda q: P(hinge + Rj @ (np.asarray(q, float) - hinge))
    EJ = lambda q, rad: Ellipsoid(J(q), rad, R @ Rj)
    rf, rh = config.r_feature, config.r_haft
    t_fin = config.fdm_pick(0.7, 1.1)
    body, det = [], []
    body.append(("add", E((0, 0.6, 0.25), (2.25, 2.55, 1.95)), 0.0))  # cranium
    body.append(("add", E((0, -2.9, -0.05), (1.65, 2.9, 1.25)), 0.9))  # muzzle
    body.append(("add", E((0, -5.7, -0.15), (1.28, 1.25, 1.0)), 0.6))  # snout tip
    body.append(("add", Cone(P((0, -6.1, 0.7)), P((0, -1.4, 1.6)), 0.42, 0.55), 0.45))  # nasal ridge
    for sx in (-1, 1):
        body.append(("add", E((sx * 1.3, -1.25, 1.1), (0.75, 1.75, 0.55), rot_matrix(0, sx * 10, sx * 8)), 0.45))  # brow ridge
        body.append(("add", E((sx * 1.55, -0.9, -0.65), (0.95, 1.7, 1.05)), 0.55))  # cheek / jaw muscle
        body.append(("add", E((sx * 0.62, -6.35, 0.5), (0.42, 0.55, 0.36)), 0.3))  # nostril flare
    body.append(("sub", E((0, -3.6, -1.35), (1.2, 3.4, 0.42), rot_matrix(jaw_open * 0.45, 0, 0)), 0.15))  # gape
    body.append(("add", EJ((0, -2.4, -1.75), (1.4, 3.6, 0.62)), 0.35))  # lower jaw
    body.append(("add", EJ((0, -5.5, -1.75), (0.95, 0.9, 0.55)), 0.3))  # chin
    body.append(("add", EJ((0, -1.6, -1.35), (0.75, 2.2, 0.25)), 0.12))  # tongue root
    body.append(("add", E((0, 1.6, -1.6), (1.4, 1.6, 1.0)), 0.7))  # throat
    # ---- crisp details (after the scale pass)
    for sx in (-1, 1):
        det.append(("sub", Ellipsoid(P((sx * 0.62, -6.72, 0.55)), (0.2, 0.26, 0.17), R @ rot_matrix(25, 0, sx * 25)), 0.06))  # nostrils
    # forked tongue
    for sx in (-1, 1):
        det += bezier_tube_ops(J((0, -3.4, -1.25)), J((sx * 0.15, -4.8, -1.0)), J((sx * 0.45, -5.9, -0.7)),
                               rf(0.32), _tip(0.12), n=6, k=0.06)
    # teeth: upper row pointing down, lower row pointing up, longer fangs at the front
    n_t = config.fdm_pick(7, 5)
    for sx in (-1, 1):
        for i in range(n_t):
            u = i / (n_t - 1)
            y = -6.3 + 4.9 * u
            x = sx * (0.95 + 0.45 * u)
            L = 0.95 if i == 1 else 0.6 - 0.15 * u
            det.append(("add", Cone(P((x, y, -0.95)), P((x * 0.97, y - 0.08, -0.95 - L)), rf(0.24), _tip(0.08)), 0.04))
            yl = -5.9 + 4.6 * u
            xl = sx * (0.82 + 0.4 * u)
            Ll = 0.85 if i == 1 else 0.5 - 0.12 * u
            det.append(("add", Cone(J((xl, yl, -1.3)), J((xl * 0.97, yl - 0.06, -1.3 + Ll)), rf(0.22), _tip(0.08)), 0.04))
    # main horns: swept back from the top of the skull, with growth rings
    horns = []
    for sx in (-1, 1):
        b0 = P((sx * 1.15, 1.3, 1.45))
        b1 = P((sx * 1.8, 4.1, 2.4))
        b2 = P((sx * 2.2, 7.0, 1.4))
        horns.append((b0, b1, b2))
        det += bezier_tube_ops(b0, b1, b2, 0.82, _tip(0.14), n=14, k=0.3)
        for t in (0.18, 0.32, 0.46, 0.6):
            q = bezier(b0, b1, b2)(t)
            r = 0.82 + (_tip(0.14) - 0.82) * t
            dq = _n(bezier(b0, b1, b2)(t + 0.01) - q)
            det.append(("sub", Ellipsoid(q, (r + 0.25, r + 0.25, 0.08), _basis(dq, (0, 0, 1))), 0.05))
        # cheek horns: three short spikes along the back of the jaw, pointing back and out
        for j, (y, z, L) in enumerate(((0.3, -1.0, 1.2), (1.3, -0.75, 1.5), (2.3, -0.45, 1.25))):
            a = P((sx * 1.95, y, z))
            det.append(("add", Cone(a, a + R @ np.array([sx * 0.55, L, -0.15 * j]), rf(0.42), _tip(0.1)), 0.15))
        # fan frill behind the jaw: three webbed fins
        for j, (dy, dz) in enumerate(((3.0, -1.6), (3.2, -0.6), (2.8, 0.5))):
            a = P((sx * 1.85, 1.4, -0.9 + 0.35 * j))
            b = a + R @ np.array([sx * 0.9, dy, dz])
            det.append(("add", FlatCone(a, b, 0.75, rf(0.22), t_fin, side=R @ np.array([0, -dz, dy]), rr=0.3 * t_fin), 0.2))
            det.append(("add", Cone(a, b, rf(0.3), _tip(0.12)), 0.08))  # fin ray
    # chin frill: a keel of short fins under the lower jaw
    for j in range(3):
        a = J((0, -4.6 + 1.3 * j, -2.1))
        b = a + R @ Rj @ np.array([0, 0.9, -1.0 + 0.15 * j])
        det.append(("add", FlatCone(a, b, 0.6, rf(0.2), t_fin, side=R @ np.array([0, 1.0, 0]), rr=0.3 * t_fin), 0.15))
    # skull crest: small spikes along the midline behind the brow
    for j in range(4):
        a = P((0, 1.0 + 1.0 * j, 1.75 - 0.25 * j))
        det.append(("add", FlatCone(a, a + R @ np.array([0, 0.75, 0.75 - 0.1 * j]), 0.5, rf(0.15), t_fin,
                                    side=R @ np.array([0, 1.0, 0]), rr=0.3 * t_fin), 0.12))
    eyes = [(P((sx * 0.4, -1.4, 0.6)), R @ _n((sx * 0.85, -0.45, 0.25))) for sx in (-1, 1)]
    info = {"eyes": eyes, "top": P((0, -0.6, 0.6)), "mouth0": P((0, -0.8, -1.2)), "mouth1": P((0, -5.4, -1.3)),
            "horns": horns}
    return body, det, info


# ------------------------------------------------------------------ limbs
ROCK = ((0.6, -11.6, 3.6), (8.6, 6.4, 6.6))


# ------------------------------------------------------------------ model
def build():
    return rustmodel.build("young_dragon", INFO)  # dnd-models/src/models/young_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/young_dragon.py",
#  "items": [
#   {"id": "detail:young_dragon", "name": "Young Green Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "hp": 136, "armor_class": 18, "challenge": 8.0, "stat_block": "Young Green Dragon (SRD 5.1)", "engraved": "HP 136",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["piercing", "poison", "slashing"],
#     "environment": ["forest"],
#     "features": ["claws", "horns", "open mouth", "scales", "spines", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["poison"],
#     "origin": ["germanic", "norse"],
#     "pose": ["rearing"],
#     "race": ["young green dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///
