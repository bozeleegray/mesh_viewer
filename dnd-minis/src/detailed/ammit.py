"""Ammit, Large, 50 mm base: the Devourer of the Dead of Egyptian myth, who waits beside the scales of
judgment to eat the hearts of the unworthy. She has the head of a crocodile, the maned forequarters of
a lion and the heavy hindquarters of a hippopotamus. She stalks low before the great balance, where a
heart is weighed against a feather, with her long jaws parted.

Built on the Lion (`lion.py`: the Panther body scaled 1.9x, with a heavy layered mane, a long tail
and a stalking pose with a forepaw raised). Changes:
- Head: the Lion's head swapped for the Lizardfolk's crocodilian skull masses (`lizardfolk.head_ops`:
  flat skull table, long snout and rostrum, jaw muscles, gular pouch), carried on the patched
  `lion.head_ops`. It has interlocking teeth along both jaws, raised nostrils on the rostrum, bony brow
  bosses over lidded eyes, and an Egyptian striped headcloth (nemes-like lappets) falling behind the
  mane.
- Hindquarters: bulked out into a hippo's barrel-round rump and thick legs (added masses).

Base (flagstone, from the Lion swap): the scales of judgment, a tall balance on a stepped plinth with a
heart in one pan and an ostrich feather in the other, plus a toppled offering jar.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, field_from_ops, rot_matrix
from detailed import lion
from detailed import lizardfolk
from detailed.folk import Torus
from detailed.undead import Tube

META = {"name": "Ammit", "diam": 50.0, "size": "L", "height": 22.0, "color": (150, 120, 80)}
TAGS = {"category": "monster", "race": "ammit", "creature_type": "monstrosity", "role": "devourer",
        "weapons": ["bite", "claws"], "gear": ["scales of judgment"], "armor": "none",
        "features": ["crocodile head", "mane", "hippo hindquarters", "teeth", "headcloth"],
        "pose": "stalking before the scales"}


def croc_head_ops(c, R, s=1.0, jaw_open=30.0):
    """Crocodile head (lizardfolk masses, shrunk to the lion head scale) with teeth and a headcloth."""
    k = 0.85
    C = np.asarray(c, float) + R @ np.array([0, -0.6, 0.1])
    Rs = R
    body, info = lizardfolk.head_ops(np.zeros(3), np.eye(3))
    rf = config.r_feature
    scaled = []
    for op, prim, kk in body:
        scaled.append((op, prim, kk))
    # rebuild at scale k by re-evaluating the primitive list in a scaled frame
    P = lambda q: C + Rs @ (np.asarray(q, float) * k)  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(q), np.asarray(rad, float) * k, Rs if rr is None else Rs @ rr)  # noqa: E731
    body = [("add", E((0, 0.65, 0.3), (1.7, 1.85, 1.3)), 0.0),
            ("add", E((0, 0.2, 0.8), (1.4, 1.9, 0.62)), 0.4),
            ("add", E((0, -2.3, 0.05), (1.0, 2.75, 0.64), rot_matrix(-4, 0, 0)), 0.5),
            ("add", E((0, -4.2, 0.05), (0.8, 0.7, 0.58)), 0.3),
            ("add", E((0, -1.85, -0.95), (0.88, 2.65, 0.4), rot_matrix(8, 0, 0)), 0.15),  # lower jaw, parted
            ("add", E((0, 0.55, -0.7), (1.55, 1.3, 1.0)), 0.45),
            ("add", E((0, 0.1, -1.5), (0.62, 1.2, 0.8), rot_matrix(-20, 0, 0)), 0.4)]
    det, ears = [], []
    eyes = []
    for sx in (-1, 1):
        det.append(("add", E((sx * 0.85, -0.2, 1.05), (0.42, 0.55, 0.32)), 0.08))  # brow boss
        det.append(("add", Sphere(P((sx * 0.9, -0.55, 0.9)), 0.26 * k), 0.03))  # lidded eye
        det.append(("add", Sphere(P((sx * 0.35, -4.4, 0.55)), 0.24 * k), 0.05))  # raised nostril
        for j in range(8):  # interlocking teeth
            y = -4.4 + 0.55 * j
            det.append(("add", Cone(P((sx * (0.72 - 0.02 * j), y, -0.35)), P((sx * (0.74 - 0.02 * j), y, -0.85)), rf(0.16), rf(0.12)), 0.02))
            det.append(("add", Cone(P((sx * (0.66 - 0.02 * j), y + 0.27, -0.95)), P((sx * (0.68 - 0.02 * j), y + 0.27, -0.5)), rf(0.15), rf(0.12)), 0.02))
        eyes.append(P((sx * 0.9, -0.55, 0.9)))
        # striped headcloth lappets falling behind the jaw
        l0 = P((sx * 1.6, 0.6, 0.4))
        ears.append(("add", Box(l0 + Rs @ np.array([sx * 0.3, 0.6, -1.6]), np.array([0.3, 1.0, 1.8]), 0.15, Rs), 0.3))
        for t in (-1.0, -0.2, 0.6, 1.4):
            ears.append(("sub", Box(l0 + Rs @ np.array([sx * 0.62, 0.6, -1.6 + t]), np.array([0.08, 1.05, 0.1]), 0.0, Rs), 0.02))
    body.append(("add", Ellipsoid(P((0, 0.9, 1.0)), np.array([1.8, 1.6, 0.9]) * k, Rs), 0.3))  # headcloth crown
    info = {"eyes": eyes, "nose": P((0, -4.4, 0.4)), "skull": P((0, 0.6, 0.6)), "muzzle": P((0, -2.0, 0.0))}
    return body, det, ears, info


def build(seed=4141):
    tb = lion.textured_base
    old_sk = lion.skeleton
    rf = config.r_feature

    def skeleton_ammit(g):
        S = old_sk(g)
        S["head_c"] = np.array([0.2, -8.0, g + 8.8])
        return S

    def judgment_base(D, kind, seed=0):
        from detailkit.bases import base_dims
        R, H, R_top = base_dims(D)
        ops = []
        sb = np.array([-14.0, -9.0, H])
        for j, (e, z) in enumerate(((2.4, 0.4), (1.9, 1.2), (1.4, 2.0))):  # stepped plinth
            ops.append(("add", Box(sb + np.array([0, 0, z]), np.array([e, e, 0.4]), 0.1), 0.0))
        post_top = sb + np.array([0, 0, 13.0])
        ops.append(("add", Cone(sb + np.array([0, 0, 2.4]), post_top, 0.55, 0.45), 0.1))  # post
        ops.append(("add", Sphere(post_top + np.array([0, 0, 0.5]), 0.7), 0.1))  # finial
        beam = (post_top + np.array([-4.2, 0.6, -0.3]), post_top + np.array([4.2, -0.6, 0.3]))
        ops.append(("add", Cone(beam[0], beam[1], 0.4, 0.4), 0.1))  # balance beam, level
        for jj, end in enumerate(beam):
            pan = end + np.array([0, 0, -5.0])
            for a in range(3):  # three chains as rods
                ang = 2 * math.pi * a / 3
                ops.append(("add", Cone(end, pan + np.array([math.cos(ang) * 1.4, math.sin(ang) * 1.4, 0.3]), rf(0.22), rf(0.22)), 0.03))
            ops.append(("add", Ellipsoid(pan, (1.7, 1.7, 0.45)), 0.05))  # pan
            if jj == 0:
                ops.append(("add", Ellipsoid(pan + np.array([0, 0, 0.8]), (0.7, 0.55, 0.8)), 0.1))  # heart
                ops.append(("add", Cone(pan + np.array([0, 0, 1.4]), pan + np.array([0.2, 0, 1.9]), 0.3, 0.25), 0.05))
            else:
                fb = pan + np.array([0, 0, 0.4])
                ops.append(("add", Cone(fb, fb + np.array([0.3, 0, 3.2]), rf(0.24), rf(0.24)), 0.03))  # feather quill
                ops.append(("add", Ellipsoid(fb + np.array([0.3, 0, 2.2]), (0.9, 0.32, 1.6)), 0.1))  # vane
        jc = np.array([15.0, -10.0, H + 1.2])
        M = rot_matrix(0, 80, -30)
        ops.append(("add", Ellipsoid(jc, (1.3, 1.3, 2.0), M), 0.0))  # toppled offering jar
        ops.append(("add", Torus(jc + M @ np.array([0, 0, 1.9]), M @ np.array([0, 0, 1.0]), 0.8, 0.3), 0.08))
        gf = field_from_ops(ops, config.vox(0.11), pad=0.6)
        gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
        b, info = tb(D, "flagstone", seed=seed)
        return b + gf.to_manifold(), info

    orig_fo = lion.field_from_ops

    def fo_with_hippo(ops, h, pad=1.0):
        if len(ops) > 60 and not getattr(fo_with_hippo, "done", False):
            fo_with_hippo.done = True
            g = lion.base_dims(25.0)[1] + 0.15
            ops = list(ops) + [("add", Ellipsoid((0, 5.6, g + 8.6), (2.9, 2.8, 2.6)), 1.0)]  # barrel-round hippo rump
            for sx in (-1, 1):
                ops.append(("add", Ellipsoid((sx * 1.9, 5.8, g + 5.0), (1.4, 1.6, 2.6)), 0.9))  # thick hind legs
        return orig_fo(ops, h, pad=pad)

    orig = (lion.head_ops, lion.textured_base, lion.skeleton, dict(lion.META))
    try:
        lion.head_ops = croc_head_ops
        lion.textured_base = judgment_base
        lion.skeleton = skeleton_ammit
        lion.field_from_ops = fo_with_hippo
        lion.META.update(META)
        m = lion.build(seed)
    finally:
        lion.head_ops, lion.textured_base, lion.skeleton = orig[:3]
        lion.field_from_ops = orig_fo
        lion.META.clear()
        lion.META.update(orig[3])
    return m


def measure_height(m):
    """Top of the shoulders above the base top."""
    return lion.TOP
