"""Tabaxi Rogue (#33), Medium, 25 mm base: a lithe cat-folk swashbuckler in a fencing lunge, the left foot
forward, the right leg stretched back, the right arm thrusting a curved scimitar and the left hand held
back at the hip with a reversed main-gauche parrying dagger.

Head: a feline skull with a short muzzle (two whisker pads, a philtrum groove, a triangular nose pad with
nostril dimples, a small chin), big almond eyes with lids and slit pupils, a brow ridge, cheek ruffs of
tapered fur tufts, whisker roots, and tall cupped ears with inner fur tufts (a gold hoop in the left
one). A knotted bandana: a cloth cap with its edge across the forehead above the brows, in front of the
ears and under them at the back, holes cut round the ears, and two tails streaming back and resting on
the shoulders. Digitigrade legs (thigh, knee, raised hock, long foot) in loose trousers tucked into
wraps at the hock, with leather foot-wraps, toe pads and claws. A linen shirt open at the neck over
chest fur, a leather vest open at the front with a stitched edge and hanging strap tabs, a wide belt
with a square buckle, a pouch and an empty curved scabbard. Furred forearms and hands with claws, tabby
stripes, and a raised, curling, furred tail. Flagstone base.

Realism pass: muscled arms and legs from the bandit kit (detailed/bandit_kit.py), slimmed for a lithe build
(arms sleeve=0.84, legs trouser=0.82), under the shirt and trousers; the cat head and long feet are unchanged.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailed.canine import FlatCone, _basis, _n
from detailed.folk import Torus
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid, Sphere, rot_matrix

META = {"name": "Tabaxi Rogue", "diam": 25.0, "size": "M", "height": 32.0, "color": (150, 130, 100)}
TAGS = {"category": "hero", "race": "tabaxi", "creature_type": "humanoid", "role": "rogue",
        "weapons": ["scimitar", "dagger"], "gear": ["belt", "pouch", "scabbard", "earring"], "armor": "leather",
        "features": ["bandana", "whiskers", "fur", "stripes", "claws", "tail", "digitigrade"],
        "pose": "lunging"}
INFO = {}


def build():
    return rustmodel.build("tabaxi_rogue", INFO)  # dnd-models/src/models/tabaxi_rogue.rs


# used by other figures
CRANIUM = (1.75, 1.85, 1.6)

HEAD_SC = 1.05


def rf(r):
    return config.r_feature(r)


def cat_head_ops(c, R, s):
    """Feline head (local -Y forward, +X the figure's left). Returns (body ops, detail ops, ear/fur ops, info)."""
    C = np.asarray(c, float)
    P = lambda q: C + R @ (np.asarray(q, float) * s)
    E = lambda q, r, rr=None: Ellipsoid(P(q), np.asarray(r, float) * s, R if rr is None else R @ rr)
    body = [("add", E((0, 0, 0), CRANIUM), 0.0),  # rounded cranium
            ("add", E((0, -0.75, -0.95), (1.2, 1.15, 0.7)), 0.5 * s),  # jaw mass
            ("add", E((0, -1.5, 0.62), (1.3, 0.45, 0.28)), 0.3 * s),  # brow ridge
            ("add", E((0, -1.8, -0.3), (0.5, 0.6, 0.5)), 0.3 * s),  # nose bridge
            ("add", E((0, -1.8, -1.28), (0.5, 0.45, 0.35)), 0.25 * s)]  # chin
    for sx in (-1, 1):
        body.append(("add", E((sx * 0.98, -0.8, -0.78), (0.85, 0.95, 0.75)), 0.5 * s))  # cheeks
        body.append(("add", E((sx * 0.55, -1.95, -0.72), (0.62, 0.55, 0.5)), 0.2 * s))  # whisker pads
        body.append(("add", E((sx * 0.85, -1.45, 0.58), (0.55, 0.38, 0.2), rot_matrix(0, -sx * 14, 0)), 0.2 * s))  # brow arches
    det = []
    # nose pad with nostril dimples; philtrum and the Y of the mouth
    det.append(("add", E((0, -2.5, -0.42), (0.35, 0.25, 0.22)), 0.1 * s))
    for sx in (-1, 1):
        det.append(("sub", Sphere(P((sx * 0.14, -2.72, -0.46)), 0.1), 0.04))
    det.append(("sub", Cone(P((0, -2.62, -0.58)), P((0, -2.5, -1.0)), 0.08), 0.05))
    for sx in (-1, 1):
        det.append(("sub", Cone(P((0, -2.5, -1.0)), P((sx * 0.55, -2.25, -1.12)), 0.06), 0.04))
    eyes = []
    for sx in (-1, 1):
        sl = rot_matrix(0, -sx * 15, 0)  # almond slant: outer corner up
        ec = P((sx * 0.82, -1.5, 0.12))
        eyes.append(ec)
        det.append(("sub", E((sx * 0.82, -1.58, 0.12), (0.62, 0.34, 0.36), sl), 0.1))  # almond socket
        det.append(("add", Sphere(ec, 0.42 * s * 0.95), 0.03))  # eyeball
        det.append(("add", E((sx * 0.82, -1.7, 0.44), (0.58, 0.28, 0.15), sl), 0.07))  # upper lid
        det.append(("add", E((sx * 0.82, -1.69, -0.2), (0.5, 0.25, 0.1), sl), 0.06))  # lower lid
        if not config.FDM:  # vertical slit pupil (too fine for FDM)
            det.append(("sub", Cone(P((sx * 0.82, -1.93, -0.12)), P((sx * 0.82, -1.93, 0.38)), 0.07), 0.03))
        # whisker roots: three tiny dots on each pad
        for dv in ((0.55, -0.8, 0.25), (0.85, -0.5, -0.1), (0.5, -0.8, -0.45)):
            dv = _n(np.array([dv[0] * sx, dv[1], dv[2]]) / np.array([0.62, 0.55, 0.5]))
            q = np.array([sx * 0.55, -1.95, -0.72]) + dv * np.array([0.62, 0.55, 0.5])
            det.append(("add", Sphere(P(q), rf(0.1)), 0.02))
    fx = []
    # cheek ruffs: four tapered fur tufts per side flaring out and down below the ears
    for sx in (-1, 1):
        for i in range(4):
            b = (sx * (1.3 + 0.02 * i), -0.45 - 0.1 * i, -0.2 - 0.28 * i)
            tp = (sx * (2.3 + 0.18 * (i % 2) - 0.1 * i), -0.15 + 0.3 * i, -0.75 - 0.4 * i)
            fx.append(("add", Cone(P(b), P(tp), rf(0.35), rf(0.2)), 0.1))
    # ears: tall flat triangles, cupped, with inner tufts
    ear_t = config.fdm_min(0.82, 1.2)
    ears = []
    fwd = R @ np.array([0, -1.0, 0])
    for sx in (-1, 1):
        a_l = _n(np.array([sx * math.sin(math.radians(20)), -0.12, math.cos(math.radians(20))]))
        b0 = P((sx * 0.95, 0.25, 0.85))
        ax = R @ a_l
        tip = b0 + ax * 1.9 * s
        wd = R @ np.array([1.0, 0, 0])
        ne = _basis(tip - b0, wd)[:, 0]
        if ne @ fwd < 0:
            ne = -ne
        fx.append(("add", FlatCone(b0, tip, 0.75 * s, rf(0.2), ear_t, side=wd, rr=0.3 * ear_t), 0.2))
        cup_c = b0 + ax * 0.95 * s + ne * (ear_t / 2 + 0.14)
        fx.append(("sub", Ellipsoid(cup_c, np.array([0.4 * s, 0.26, 0.8 * s]), _basis(ax, ne)), 0.1))
        for j, (hh, wx) in enumerate(((0.5, -0.1), (0.9, 0.08), (1.3, -0.05))):  # inner fur tufts
            q0 = b0 + ax * hh * s + wd * wx * s + ne * (ear_t / 2 - 0.1)
            fx.append(("add", Cone(q0, q0 + ax * 0.45 * s + ne * 0.15, rf(0.32), rf(0.15)), 0.08))
        ears.append({"sx": sx, "b0": b0, "tip": tip, "ax": ax, "wd": wd, "ne": ne, "t": ear_t})
    # small gold hoop hanging from the lower rim of the left ear
    e = ears[1]
    rim = e["b0"] + e["ax"] * 0.2 * s + e["wd"] * 0.62 * s
    fx.append(("add", Torus(rim - e["ax"] * 0.22, e["wd"], 0.4, max(0.3, rf(0.18))), 0.1))
    info = {"P": P, "eyes": eyes, "nose": P((0, -2.5, -0.42)), "ears": ears, "C": C, "R": R, "s": s,
            "skull": P((0, 0.8, 0.1)), "muzzle": P((0, -2.0, -0.7))}
    return body, det, fx, info


def measure_height(m):
    """Crown of the skull (ears excluded) above the base top."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tabaxi_rogue.py",
#  "items": [
#   {"id": "detail:tabaxi_rogue", "name": "Tabaxi Rogue", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/tabaxi_rogue.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["bandana", "claws", "digitigrade", "fur", "stripes", "tail", "whiskers"],
#     "gear": ["belt", "earring", "pouch", "scabbard"],
#     "pose": ["lunging"],
#     "race": ["tabaxi"],
#     "role": ["rogue"],
#     "weapons": ["dagger", "scimitar"]}}
#  ]}
# ///
