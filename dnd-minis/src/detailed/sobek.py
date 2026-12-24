"""Sobek, Medium, 25 mm base: the crocodile-headed god of the Nile in Egyptian myth, crowned with ram
horns, a sun disc and tall feathered plumes. He stands in the striding pose of a temple statue on the
reedy bank of the river, the was-sceptre in his right hand and an ankh hanging from his left.

Body, kilt, broad collar, arm bands and was-sceptre from the Anubis (`anubis.god_build`). Built here:
- Head: the Lizardfolk's crocodilian head (`lizardfolk.head_ops`, `head_details`: flat skull table,
  long snout and rostrum, lip line with interlocking teeth, raised nostrils, brow ridge, lidded eyes).
- Crown: a low drum on the skull, a pair of ram horns spreading sideways in waves, a sun disc
  standing upright between them and two tall plumes rising behind the disc.
- Ankh: held by its loop in the hanging left hand.

Base (earth): the river bank, with a clump of reed blades and a few pebbles.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid
from detailed import lizardfolk
from detailed.anubis import god_build
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.human import fist_ops
from detailed.undead import Tube

META = {"name": "Sobek", "diam": 25.0, "size": "M", "height": 34.0, "color": (96, 110, 80)}
TAGS = {"category": "monster", "race": "sobek", "creature_type": "celestial", "role": "river god",
        "weapons": ["was-sceptre", "bite"], "gear": ["ankh", "crown", "kilt", "broad collar"], "armor": "none",
        "features": ["crocodile head", "teeth", "ram horns", "sun disc", "plumes"], "pose": "striding, sceptre planted"}
HEAD_TOP = None
HEAD = [None]


def croc_head(J):
    C, Rh, hs = J["head"], J["Rh"], J["hs"]
    P = lambda q: C + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    hc = C + Rh @ np.array([0, 0.2, -0.5])
    body, _ = lizardfolk.head_ops(hc, Rh)
    body.append(("add", Cone(P((0, 0.6, -1.3)), J["neck"], 1.3 * hs, 1.8 * J["s"]), 0.6))  # throat
    HEAD[:] = [hc]
    return body, [], P, P((0, 0.6, 1.2))


def crown(f, J, P):
    lizardfolk.head_details(f, HEAD[0], J["Rh"])
    rf = config.r_feature
    fw = J["Rh"] @ np.array([0, -1.0, 0])
    f.add(Cone(P((0, 0.7, 0.9)), P((0, 0.7, 2.0)), 1.15, 1.0), k=0.2)  # drum
    for sx in (-1, 1):  # ram horns, waved, sideways
        pts = [P((sx * 0.4, 0.7, 2.0)), P((sx * 1.6, 0.6, 2.3)), P((sx * 2.6, 0.7, 1.9)), P((sx * 3.5, 0.5, 2.3)), P((sx * 4.1, 0.3, 2.0))]
        f.add(Tube(pts, [0.55, 0.48, 0.42, rf(0.34), rf(0.24)]), k=0.1)
    dc = P((0, 0.9, 4.0))
    f.add(Ellipsoid(dc, (1.65, 0.32, 1.65), J["Rh"]), k=0.05)  # sun disc
    f.add(Torus(dc + fw * 0.3, fw, 1.25, rf(0.18)), k=0.03)
    for sx in (-1, 1):  # two plumes behind the disc
        b0, tip = P((sx * 0.45, 1.5, 2.0)), P((sx * 0.6, 1.6, 8.0))
        t = config.fdm_pick(0.6, 1.0)
        f.add(FlatCone(b0, tip, 0.7, rf(0.35), t, side=fw, rr=0.3 * t), k=0.15)
        for z in (3.6, 5.0, 6.4):  # feather bands
            q = P((sx * 0.5, 1.55 - 0.32, z))
            f.add(Box(q, np.array([0.5, 0.06, 0.06]), 0.0), k=0.02)


def ankh(f, J):
    s = J["s"]
    hl = J[("hand", 1)]
    fb, fd = fist_ops(hl, (0, -1.0, 0.0), (1.0, 0, 0.0), s=s, rh=config.r_haft(0.28))
    for op, q, k in fb + fd:
        f.apply(q, op, k)
    rf = config.r_feature
    c = hl + np.array([0.15, 0, -0.5])
    f.add(Torus(c, (1.0, 0, 0), 0.75, rf(0.26)), k=0.05)  # loop, through the fist
    cb = c + np.array([0.15, 0, -1.05])
    w = config.fdm_pick(0.28, 0.55)  # FDM: crossbar and shaft at least 1.1 mm thick
    f.add(Box(cb, np.array([w, 1.25, config.fdm_pick(0.3, 0.55)]), 0.1), k=0.05)  # crossbar
    f.add(Box(cb + np.array([0, 0, -1.4]), np.array([w, config.fdm_pick(0.32, 0.55), 1.35]), 0.1), k=0.05)  # shaft


def reeds(H, rng):
    rf = config.r_feature
    ops = []
    for j in range(6):
        a = 2.6 + 0.35 * j + rng.uniform(-0.1, 0.1)
        b = np.array([6.6 + math.cos(a) * 1.2, 4.6 + math.sin(a) * 1.2, H])
        tip = b + np.array([math.cos(a) * 1.6, math.sin(a) * 1.0, 6.0 + 1.6 * rng.uniform()])
        t = config.fdm_pick(0.5, 1.0)
        ops.append(("add", FlatCone(b, tip, 0.55, rf(0.16), t, side=np.cross(_n(tip - b), (0, 0, 1.0)), rr=0.3 * t), 0.08))  # reed blade
    for (x, y, r) in [(-7.0, -5.5, 0.8), (-8.5, 2.6, 0.6), (4.0, -8.4, 0.7)]:
        ops.append(("add", Ellipsoid((x, y, H), (r, r * 0.8, r * 0.55)), 0.2))
    return ops


def build(seed=7303):
    global HEAD_TOP
    m, HEAD_TOP = god_build(croc_head, seed, left="down", left_item=ankh, head_extra=crown, ground_ops=reeds, base_style="earth")
    return m


def measure_height(m):
    """Top of the skull above the base top (crown excluded)."""
    return HEAD_TOP
