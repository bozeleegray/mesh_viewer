"""Serpopard, Large, 50 mm base: the monstrous lion of ancient Egyptian and Mesopotamian art, a big cat
with the body of a leopard and a long, serpentine neck carrying a round-eared head like a lioness's,
and the tuft of the species at the end of its tail. It stalks across a rocky ledge, its long neck
reared in an S curve and the head lowered toward its prey.

Built on the Panther (`panther.py`: long, muscular cat body, shoulder blades standing up in the stalk,
the left forepaw lifted, a long tail swept round the base, the short feline head with almond eyes and
small ears, a sleek coat with a fine grain) in its 25 mm frame and scaled x1.9 onto the 50 mm
base (as the Lion is). Changes:
- Neck: a long, thick serpentine neck rising from the chest in an S curve and bending forward, the
  head carried high above the shoulders, the muzzle tipped down.
- Tail: a tuft at the tip.

Base (rocky): the Panther's ledge, boulder, bone, grass tufts and pebbles, scaled with it.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Ellipsoid, Sphere, rot_matrix
from detailed import panther as pa
from detailed.undead import Tube

SCALE = 1.9
META = {"name": "Serpopard", "diam": 50.0, "size": "L", "height": 30.0, "color": (190, 150, 90)}
TAGS = {"category": "monster", "race": "serpopard", "creature_type": "monstrosity", "role": "predator",
        "weapons": ["bite", "claws"], "gear": [], "armor": "none",
        "features": ["leopard body", "serpentine neck", "feline head", "tail tuft"],
        "pose": "stalking, neck reared in an s-curve"}
HEAD_TOP = None


class _NoBase:
    def __add__(self, other):
        return other


def build(seed=6363):
    global HEAD_TOP
    _, H, _ = base_dims(25.0)
    _, H50, _ = base_dims(50.0)
    g = H + 0.15
    old_sk, old_head, old_tb = pa.skeleton, pa.head_ops, pa.textured_base
    hc = np.array([0.0, -9.0, g + 17.2])
    hR = rot_matrix(18.0, 0.0, 6.0)

    def skeleton(gg):
        S = old_sk(gg)
        S["head_c"], S["head_R"] = hc, hR
        return S

    def head_ops(c, R, s=1.0, jaw_open=30.0):
        body, det, ears, info = old_head(c, R, s=s, jaw_open=18.0)
        neck = [np.array([0, -4.4, g + 9.2]), np.array([0, -6.4, g + 11.2]), np.array([0.1, -6.8, g + 13.8]),
                np.array([0.1, -7.4, g + 16.0]), c + R @ np.array([0, 1.2, -0.3])]
        body.append(("add", Tube(neck, [1.55, 1.3, 1.15, 1.05, 1.0]), 0.7))
        tp, _ = pa.catmull([(x, y, g + z) for x, y, z in pa.TAIL])
        ax = tp[-1] - tp[-6]
        ax = ax / np.linalg.norm(ax)
        tc = tp[-1] + ax * 0.3
        body.append(("add", Ellipsoid(tc, (0.75, 0.75, 0.75)), 0.25))  # tail tuft
        body.append(("add", Sphere(tc + ax * 0.8, 0.45), 0.3))
        return body, det, ears, info

    orig_meta = dict(pa.META)
    try:
        pa.skeleton, pa.head_ops = skeleton, head_ops
        pa.textured_base = lambda D, kind, seed=0: (_NoBase(), H)
        fig = pa.build(seed)
    finally:
        pa.skeleton, pa.head_ops, pa.textured_base = old_sk, old_head, old_tb
        pa.META.clear()
        pa.META.update(orig_meta)
    HEAD_TOP = float((hc[2] + 1.3 - H) * SCALE)
    fig = fig.translate((0, 0, -H)).scale((SCALE, SCALE, SCALE)).translate((0, 0, H50))
    base, _ = textured_base(50.0, "rocky", seed=seed)
    return base + fig


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP
