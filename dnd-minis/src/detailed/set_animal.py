"""Set animal (sha), Medium, 25 mm base: the creature of Egyptian myth that stands for the god Set, a
black, canine-bodied beast with a long, downward-curving snout, tall erect ears with squared tops and
a stiff tail forked at the end. As it is usually shown, it sits at rest, here on a low temple plinth,
forelegs straight, head high on a slender neck.

Built here as one smooth field, in the plain, rounded forms of a temple statue:
- Body: a slim seated canine, haunches folded under it, a deep narrow chest, straight forelegs on oval
  paws with toes, the hind feet lying along the plinth, and a long neck.
- Head: a small rounded cranium, a long, slender snout that curves down to a blunt tip, a mouth line,
  almond eyes, and two tall ears standing straight up, each a narrow stem widening to a squared top.
- Tail: straight and stiff, rising behind it and splitting into two prongs at the tip.

Base (flagstone): the plinth, a block with a cornice and a rolled moulding along its top edge.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.undead import Tube

META = {"name": "Set animal", "diam": 25.0, "size": "M", "height": 16.0, "color": (62, 58, 54)}
TAGS = {"category": "monster", "race": "set animal", "creature_type": "monstrosity", "role": "sacred beast",
        "weapons": ["bite"], "gear": ["plinth"], "armor": "none",
        "features": ["canine body", "long curved snout", "square-topped ears", "forked tail", "black"], "pose": "seated at rest"}
HEAD_TOP = None


def build(seed=6161):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    rf = config.r_feature
    pt = H + 3.0  # plinth top
    P = lambda x, y, z: np.array([x, y, pt + z])  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, pt + 18.0), config.vox(0.08))
    # ---- plinth with cornice and roll moulding
    f.add(Box((0, 0.6, H + 1.3), np.array([3.9, 6.6, 1.5]), 0.15), k=0.0)
    hc = config.fdm_pick(0.35, 0.55)  # cornice half-height (FDM: 1.1 mm slab)
    f.add(Box((0, 0.6, pt - hc), np.array([4.3, 7.0, hc]), 0.12), k=0.1)
    for sx in (-1, 1):
        f.add(Cone((sx * 3.95, -6.2, pt - 0.95 - hc + 0.35), (sx * 3.95, 7.4, pt - 0.95 - hc + 0.35), config.fdm_pick(0.25, 0.45), config.fdm_pick(0.25, 0.45)), k=0.08)
    for sy in (-1, 1):
        f.add(Cone((-3.95, 0.6 + sy * 6.6, pt - 0.95 - hc + 0.35), (3.95, 0.6 + sy * 6.6, pt - 0.95 - hc + 0.35), config.fdm_pick(0.25, 0.45), config.fdm_pick(0.25, 0.45)), k=0.08)
    # ---- body
    ops = [("add", Ellipsoid(P(0, 2.9, 2.1), (2.3, 2.7, 2.2)), 0.0),  # haunches
           ("add", Cone(P(0, 2.4, 3.0), P(0, -0.9, 7.2), 1.95, 1.75), 0.9),  # back
           ("add", Ellipsoid(P(0, -1.1, 7.0), (1.75, 1.7, 2.3)), 0.8),  # chest
           ("add", Tube([P(0, -1.2, 8.4), P(0, -1.55, 10.4), P(0, -1.8, 12.0)], [1.15, 0.95, 0.85]), 0.6)]  # neck
    for sx in (-1, 1):
        ops += [("add", Tube([P(sx * 1.15, -1.3, 6.8), P(sx * 1.05, -2.0, 3.5), P(sx * 1.0, -2.3, 0.9)], [0.75, 0.55, 0.48]), 0.4),  # foreleg
                ("add", Ellipsoid(P(sx * 1.0, -2.75, 0.45), (0.6, 0.95, 0.45)), 0.25),  # fore paw
                ("add", Ellipsoid(P(sx * 1.75, 2.5, 2.5), (1.0, 2.3, 1.7), rot_matrix(-25, 0, 0)), 0.5),  # thigh
                ("add", Tube([P(sx * 1.85, 4.3, 1.4), P(sx * 1.8, 3.0, 0.5), P(sx * 1.7, 0.6, 0.45)], [0.6, 0.48, 0.45]), 0.3),  # hock and hind foot
                ("add", Ellipsoid(P(sx * 1.7, 0.2, 0.42), (0.6, 0.85, 0.42)), 0.2)]  # hind paw
    # ---- head
    c = P(0, -1.9, 12.7)
    ops += [("add", Ellipsoid(c, (1.0, 1.3, 1.0)), 0.5),
            ("add", Tube([c + np.array([0, -0.9, 0.05]), c + np.array([0, -2.5, -0.15]), c + np.array([0, -3.7, -0.6]),
                          c + np.array([0, -4.3, -1.25])], [0.72, 0.52, rf(0.43), rf(0.36)]), 0.35)]  # long, down-curved snout
    f.apply_ops(ops)
    X, Y, Zg = f.grid()
    sm = Noise3(1.6, seed)
    band = np.abs(f.d) < 0.3
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    f.d[band] = (f.d[band] + 0.03 * sm(Xb, Yb, Zb)).astype(np.float32)
    for sx in (-1, 1):
        for j in (-1, 0, 1):
            f.add(Sphere(P(sx * 1.0 + j * 0.3, -3.55, 0.28), rf(0.2)), k=0.06)  # toes
        f.add(Sphere(c + np.array([sx * 0.58, -0.75, 0.3]), 0.22), k=0.05)  # eye
        f.sub(Ellipsoid(c + np.array([sx * 0.6, -0.72, 0.3]), (0.12, 0.42, 0.2), rot_matrix(0, 0, -sx * 15)), k=0.04)  # eye corner line
        # tall ear: a narrow stem widening to a squared top
        t = config.fdm_pick(0.5, 1.0)
        e0 = c + np.array([sx * 0.55, 0.2, 0.7])
        M = rot_matrix(0, sx * 6, 0)
        f.add(Box(e0 + M @ np.array([0, 0, 1.4]), np.array([t / 2, config.fdm_pick(0.32, 0.55), 1.4]), 0.1, M), k=0.25)
        f.add(Box(e0 + M @ np.array([0, -0.05, 3.0]), np.array([t / 2, 0.62, 0.42]), 0.12, M), k=0.15)
    f.sub(Cone(c + np.array([0, -4.25, -1.4]), c + np.array([0, -1.6, -0.55]), 0.05), k=0.03)  # mouth line
    # ---- stiff tail, forked at the tip
    t0, t1 = P(0, 5.0, 2.6), P(0, 6.4, 9.6)
    f.add(Cone(t0, t1, 0.5, rf(0.38)), k=0.4)
    for sx in (-1, 1):
        f.add(Cone(t1, t1 + np.array([sx * 0.7, 0.35, 1.2]), rf(0.36), rf(0.26)), k=0.08)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    HEAD_TOP = float(c[2] + 1.0 - H)
    m = f.to_manifold()
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m


def measure_height(m):
    """Top of the skull above the base top (ears excluded)."""
    return HEAD_TOP
