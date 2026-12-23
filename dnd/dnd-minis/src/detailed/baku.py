"""Baku, Medium, 25 mm base: the dream-eater of Japanese and Chinese legend that devours nightmares. It
prowls low beside a sleeper's pillow with its trunk curled up, drawing in a twisting wisp of bad dream.
It has the trunk and tusks of an elephant, the small eyes of a rhinoceros, the legs and paws of a
tiger, and the tufted tail of an ox.

Built on the Panther (`panther.py`: the long, low stalking cat body, Wolf leg kit, broad paws), reworked:
- Head: an elephant-like head. A domed brow, small deep-set eyes under heavy lids, broad fan ears laid
  back, short curving tusks, and a long ringed trunk that rises and curls forward and up to the dream
  wisp.
- Coat: the Panther coat with curled flame-like tufts at the elbows and haunches (as on old carvings),
  and a ridge of curls down the neck.
- Tail: the Panther tail re-routed as a short, thick ox tail ending in a big curled tuft.

Base (rocky, from the Panther): the boulder, bone and grass, plus a sleeper's tasselled pillow and a
twisting wisp of dream smoke rising from it into the tip of the trunk.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3, Sphere
from detailed import panther
from detailed.canine import _n
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Baku", "diam": 25.0, "size": "M", "height": 13.0, "color": (150, 132, 112)}
TAGS = {"category": "monster", "race": "baku", "creature_type": "celestial", "role": "guardian",
        "weapons": ["tusks", "claws"], "gear": ["pillow"], "armor": "none",
        "features": ["trunk", "tusks", "fan ears", "curled tufts", "dream smoke"],
        "pose": "prowling, trunk raised to a dream wisp"}

TAIL = [(0.0, 7.4, 8.4), (0.3, 9.0, 7.6), (0.9, 10.0, 5.6), (1.6, 10.4, 4.2)]
_STATE = {}


def head_ops(c, R, s=1.0, jaw_open=30.0):
    """Elephant-like baku head (local -Y forward). Same return shape as panther.head_ops."""
    C = np.asarray(c, float)
    s = 1.0
    P = lambda q: C + s * (R @ np.asarray(q, float))  # noqa: E731
    E = lambda q, rad: Ellipsoid(P(q), np.asarray(rad, float) * s, R)  # noqa: E731
    rf = config.r_feature
    body, det, ears = [], [], []
    body.append(("add", E((0, 0.2, 0.3), (1.5, 1.6, 1.5)), 0.0))  # domed skull
    body.append(("add", E((0, -1.0, 0.7), (1.2, 0.8, 0.8)), 0.5))  # brow dome
    body.append(("add", E((0, -1.3, -0.4), (0.95, 0.9, 0.9)), 0.5))  # trunk root
    # the trunk: rises forward and curls up
    tpts = [P((0, -1.7, -0.6)), P((0, -2.7, -1.3)), P((0, -3.6, -1.0)), P((0, -4.1, 0.0)), P((0, -4.0, 1.1))]
    pts = spline(tpts, 8)
    n = len(pts)
    radii = [0.8 - 0.42 * (i / (n - 1)) for i in range(n)]
    body.append(("add", Tube(pts, radii), 0.3))
    for i in range(3, n - 2, 3):
        ax = _n(pts[i + 1] - pts[i - 1])
        det.append(("sub", Torus(pts[i], ax, radii[i] * 1.02, 0.07), 0.03))  # trunk wrinkles
    det.append(("sub", Sphere(pts[-1] + _n(pts[-1] - pts[-2]) * 0.3, 0.22), 0.04))  # nostril
    _STATE["trunk_tip"] = pts[-1] + _n(pts[-1] - pts[-2]) * 0.4
    body.append(("add", E((0, -0.8, -1.3), (0.7, 0.8, 0.4)), 0.3))  # lower lip
    eyes = []
    for sx in (-1, 1):
        ec = (sx * 0.95, -1.05, 0.35)
        det.append(("sub", Sphere(P((ec[0], ec[1] - 0.1, ec[2])), 0.3), 0.06))
        det.append(("add", Sphere(P(ec), 0.22), 0.02))  # small eye
        det.append(("add", E((ec[0], ec[1] - 0.05, ec[2] + 0.22), (0.35, 0.2, 0.12)), 0.05))  # heavy lid
        # short curving tusks
        t0 = P((sx * 0.6, -1.5, -1.0))
        det.append(("add", Tube([t0, t0 + R @ np.array([sx * 0.3, -0.9, -0.3]), t0 + R @ np.array([sx * 0.4, -1.5, 0.4])],
                                [rf(0.32), rf(0.26), rf(0.2)]), 0.05))
        # broad fan ears laid back
        e0 = P((sx * 1.4, 0.3, 0.3))
        ears.append(("add", Ellipsoid(e0 + R @ np.array([sx * 0.4, 0.9, -0.3]), np.array([0.45, 1.2, 1.4]),
                                      R @ _rz(sx * 28)), 0.2))
    # ridge of curls down the neck
    for j in range(5):
        q = P((0, 1.6 + 0.9 * j, 1.2 - 0.25 * j))
        body.append(("add", Torus(q, R @ np.array([1.0, 0, 0]), 0.35, rf(0.2)), 0.1))
    info = {"eyes": eyes, "nose": pts[-1], "skull": P((0, 0.6, 0.6)), "muzzle": P((0, -1.3, -0.4))}
    body += _tufts()
    return body, det, ears, info


def _rz(a):
    a = math.radians(a)
    return np.array([[math.cos(a), -math.sin(a), 0], [math.sin(a), math.cos(a), 0], [0, 0, 1.0]])


def _tufts():
    """Curled flame-like tufts at the elbows and haunches, and the ox-tail tuft."""
    g = _STATE["g"]
    rf = config.r_feature
    ops = []
    S = panther.skeleton(g)
    for key in ("rf", "lf", "lh", "rh"):
        el = np.asarray(S[key][1], float)
        sx = math.copysign(1.0, el[0])
        for j in range(2):
            b = el + np.array([sx * 0.75, 0.5 + 0.5 * j, 0.2 - 0.6 * j])
            ops.append(("add", Torus(b, (1.0, 0, 0), 0.38, rf(0.22)), 0.1))  # curled tuft
            ops.append(("add", Sphere(b + np.array([0, 0.35, 0]), 0.32), 0.15))
    tp = [np.array([x, y, g + z]) for x, y, z in TAIL]
    end = tp[-1]
    tn = Noise3(0.35, 91)
    ops.append(("add", Displace(Ellipsoid(end + np.array([0.2, 0.6, -0.6]), (0.9, 1.0, 1.4)),
                                lambda X, Y, Z: 0.15 * tn(X, Y, Z), 0.2), 0.3))  # bushy tuft
    for j in range(3):
        a = 2 * math.pi * j / 3
        ops.append(("add", Torus(end + np.array([0.2 + math.cos(a) * 0.7, 0.6, -0.6 + math.sin(a) * 0.8]), (0, 1.0, 0), 0.32, rf(0.2)), 0.08))
    return ops


def build(seed=8181):
    from detailkit.bases import base_dims
    _, H, _ = base_dims(META["diam"])
    _STATE["g"] = H + 0.15
    orig = (panther.head_ops, panther.TAIL, panther.textured_base, dict(panther.META))
    tb = panther.textured_base

    def base_plus(D, kind, seed=0):
        from detailkit.sdf import field_from_ops
        rf = config.r_feature
        ops = []
        pc = np.array([-3.4, -8.0, H + 0.7])
        ops.append(("add", Box(pc, np.array([2.2, 1.3, 0.75]), 0.6), 0.0))  # pillow
        for sx in (-1, 1):
            for sy in (-1, 1):
                q = pc + np.array([sx * 2.4, sy * 1.4, 0])
                ops.append(("add", Sphere(q, 0.4), 0.1))
                ops.append(("add", Cone(q, q + np.array([sx * 0.4, sy * 0.3, -0.6]), 0.3, 0.2), 0.05))  # tassels
        ops.append(("add", Torus(pc + np.array([0, 0, 0.72]), (0, 0, 1.0), 1.0, rf(0.16)), 0.03))  # embroidered ring
        # dream wisp: twisting from the pillow to the trunk tip
        tip = _STATE["trunk_tip"]
        a = pc + np.array([0.4, 0, 0.9])
        nz = Noise3(0.5, seed + 5)
        wp = []
        for t in np.linspace(0, 1, 9):
            q = a + (tip - a) * t + np.array([math.sin(t * 7.0) * 0.9 * (1 - t), math.cos(t * 7.0) * 0.6 * (1 - t), 0])
            wp.append(q)
        ops.append(("add", Displace(Tube(wp, [0.75, 0.8, 0.75, 0.7, 0.6, 0.55, 0.5, 0.45, 0.4]),
                                    lambda X, Y, Z: 0.12 * nz(X, Y, Z), 0.15), 0.2))
        for j in (2, 4, 6):
            ops.append(("add", Torus(wp[j], _n(wp[j + 1] - wp[j - 1]), 0.75, rf(0.18)), 0.05))  # swirl
        wf = field_from_ops(ops, config.vox(0.07), pad=0.6)
        wf.d = np.maximum(wf.d, (H - 0.6) - np.broadcast_to(wf.grid()[2], wf.d.shape)).astype(np.float32)
        b, info = tb(D, kind, seed=seed)
        return b + wf.to_manifold(), info

    try:
        panther.head_ops = head_ops
        panther.TAIL = TAIL
        panther.textured_base = base_plus
        panther.META.update(META)
        m = panther.build(seed)
    finally:
        panther.head_ops, panther.TAIL, panther.textured_base = orig[:3]
        panther.META.clear()
        panther.META.update(orig[3])
    return m


def measure_height(m):
    """Top of the shoulder blades above the base top."""
    return panther.TOP
