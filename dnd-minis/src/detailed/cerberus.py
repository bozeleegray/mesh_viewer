"""Cerberus, Large, 50 mm base: the three-headed hound that guards the gates of the underworld in Greek
myth, braced over a scatter of bones before a broken gate, all three heads snarling: one raised and
barking, one low and growling, and the middle one lunging forward with its jaws wide.

Built from the Death Dog (`death_dog.py`: the starved, mangy wolf-kit hound with ribs, spine knobs,
hackles, scars, a riveted collar, a bare rat tail and gnawed bones) with a third, centre head on its own
neck from the fork (`death_dog.skeleton` extended), built in the 25 mm frame and scaled x1.85 onto the
50 mm base (as the Black Pudding scales the ooze). Additions in the 50 mm frame: a heavy broken chain
running from a staple in the ground, three obol coins (the ferryman's fare), and the toppled bars of the
broken gate.

Base (rocky): the swapped-in 50 mm rocky ground of the underworld's shore.

Mythological creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Field, rot_matrix
import detailed.death_dog as dd
from detailed.folk import Torus
from detailed.krampus import _chain

SCALE = 1.85
META = {"name": "Cerberus", "diam": 50.0, "size": "L", "height": 36.0, "color": (70, 62, 60)}
TAGS = {"category": "monster", "race": "cerberus", "creature_type": "monstrosity", "role": "guardian",
        "weapons": ["bites"], "gear": ["iron collar", "broken chain", "coins", "bones"], "armor": "none",
        "features": ["three heads", "snarl", "mange", "visible ribs", "hackles", "claws", "tail"],
        "pose": "braced, three heads snarling"}
HEAD_TOP = None


def build(seed=3):
    global HEAD_TOP
    old_sk, old_tb = dd.skeleton, dd.textured_base

    def skeleton3(H):
        S = old_sk(H)
        g = S["g"]
        S["heads"].insert(1, {"c": np.array([0.2, -7.6, g + 14.2]), "R": rot_matrix(-8.0, 0.0, 4.0), "jaw": 46.0})
        return S
    dd.skeleton = skeleton3
    dd.textured_base = lambda D, style, seed=0: (Manifold(), None)
    try:
        body = dd.build()
    finally:
        dd.skeleton, dd.textured_base = old_sk, old_tb
    _, H25, _ = base_dims(25.0)
    R, H, R_top = base_dims(META["diam"])
    body = body.scale((SCALE, SCALE, SCALE)).translate((0.0, 0.0, H - SCALE * H25))
    HEAD_TOP = float(dd.HEAD_TOP * SCALE) if dd.HEAD_TOP is not None else None
    # ---- additions in the 50 mm frame: broken chain, obols, gate bars
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 6.0), config.vox(0.103))
    st = np.array([-14.0, -6.0, H + 0.3])
    f.add(Torus(st + np.array([0, 0, 0.9]), (1.0, 0, 0), 1.0, rf(0.5)), k=0.05)  # ground staple
    f.add(Box(st + np.array([0, 0, 0.1]), np.array([1.8, 1.2, 0.4]), 0.2), k=0.1)  # its plate
    _chain(f, [st + np.array([0, 0, 0.6]), st + np.array([3.0, -2.6, 0.0]), st + np.array([7.0, -3.0, 0.0]), st + np.array([9.6, -6.6, 0.0])], 1.6, rf)
    for c in ((8.0, -16.0), (10.2, -15.0), (9.0, -17.6)):
        q = np.array([c[0], c[1], H + 0.35])
        f.add(Cone(q - np.array([0, 0, 0.2]), q + np.array([0, 0, 0.2]), 1.0, 1.0), k=0.02)  # obol coins
    for j in range(4):  # toppled gate bars with spear tips
        a = np.array([-16.0 + 2.2 * j, 13.0 - 1.0 * j, H + 0.6])
        b = a + np.array([6.0, 4.0, 0.0])
        f.add(Cone(a, b, 0.6, 0.6), k=0.05)
        f.add(Cone(b, b + np.array([1.2, 0.8, 0.0]), 0.9, rf(0.3)), k=0.03)
    f.add(Cone(np.array([-15.0, 13.4, H + 1.4]), np.array([-6.0, 17.4, H + 1.4]), 0.55, 0.55), k=0.1)  # cross rail
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.4)).astype(np.float32)
    extra = f.to_manifold()
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + extra + body


def measure_height(m):
    """Crown of the highest head above the base top (ears excluded)."""
    return HEAD_TOP
