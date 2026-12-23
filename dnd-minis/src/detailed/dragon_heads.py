"""Dragon head variants for the young chromatic and metallic dragons (not a figure by itself).

`make_head(style)` returns a drop-in replacement for `young_dragon.head_ops`. It keeps the shared skull,
jaws, teeth and forked tongue, and adds each colour's own horns, frills and crests:
- red: a crown of swept-back horns with a row of small horns along the brow and cheeks, and a crest of
  head spikes.
- blue: one great horn rising off the snout, a pair of short brow horns, and frilled ears.
- black: forward-curving horns framing a gaunt, skull-like face, and deep eye sockets.
- white: a smooth, swept crest frill webbed between spines, and a beaked snout.
- brass: a broad blade-like head plate flaring back from the brow, and a chin ridge.
- bronze: swept horns with a ridged frill fanned between them, and tendrils on the jaw.
- copper: long segmented horns sweeping straight back off the brow, and a heavy brow ridge.
- gold: whisker tendrils from the snout and jaw, a pair of swept horns, and soft frills.
- silver: a smooth sweeping head frill webbed back from the brow, a chin frill, and a smooth crest.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere, rot_matrix
from detailed.canine import FlatCone, _basis, _n, _tip
from detailed.membrane import bezier
from detailed.parts import bezier_tube_ops
from detailed.folk import Torus


def _core(c, R, jaw_open=28.0):
    """The shared skull, jaws, teeth and tongue of `young_dragon.head_ops`. Returns (body, det, P, J, E, Rj)."""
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
    return body, det, P, J, E, Rj


def _ringed_horn(det, b0, b1, b2, r0, rings=(0.18, 0.32, 0.46, 0.6)):
    det += bezier_tube_ops(b0, b1, b2, r0, _tip(0.14), n=14, k=0.3)
    for t in rings:
        q = bezier(b0, b1, b2)(t)
        r = r0 + (_tip(0.14) - r0) * t
        dq = _n(bezier(b0, b1, b2)(t + 0.01) - q)
        det.append(("sub", Torus(q, dq, r + 0.02, 0.09), 0.04))  # growth ring: a shallow groove, not a cut


def make_head(style):
    def head_ops(c, R, jaw_open=28.0):
        body, det, P, J, E, Rj = _core(c, R, jaw_open)
        rf = config.r_feature
        t_fin = config.fdm_pick(0.7, 1.1)
        horns = []
        fin = lambda a, b, w, side: ("add", FlatCone(a, b, w, rf(0.22), t_fin, side=side, rr=0.3 * t_fin), 0.2)  # noqa: E731
        if style == "red":
            for sx in (-1, 1):
                b = (P((sx * 1.2, 1.2, 1.5)), P((sx * 1.9, 4.0, 3.2)), P((sx * 2.0, 7.2, 3.0)))
                horns.append(b)
                _ringed_horn(det, *b, 0.9)
                for j in range(4):  # small horns along the brow and cheek
                    a = P((sx * (1.45 + 0.12 * j), -1.6 + 1.0 * j, 1.0 - 0.55 * j))
                    det.append(("add", Cone(a, a + R @ np.array([sx * 0.5, 0.9, 0.4]), rf(0.4), _tip(0.1)), 0.12))
            for j in range(5):  # crest of head spikes
                a = P((0, 0.6 + 0.9 * j, 1.8 - 0.2 * j))
                det.append(("add", Cone(a, a + R @ np.array([0, 0.6, 1.0 - 0.12 * j]), rf(0.45), _tip(0.12)), 0.12))
        elif style == "blue":
            a = P((0, -4.6, 0.9))
            det += bezier_tube_ops(a, a + R @ np.array([0, -0.2, 1.8]), a + R @ np.array([0, 0.8, 3.6]), 0.85, _tip(0.14), n=12, k=0.3)  # great snout horn
            for sx in (-1, 1):
                b = (P((sx * 1.1, 1.0, 1.4)), P((sx * 1.4, 2.6, 2.2)), P((sx * 1.5, 3.8, 2.0)))
                horns.append(b)
                _ringed_horn(det, *b, 0.6, rings=(0.3, 0.55))
                for j, (dy, dz) in enumerate(((2.4, 0.6), (2.6, 1.4), (2.0, 2.0))):  # frilled ears
                    a = P((sx * 1.9, 0.9, 0.4 + 0.2 * j))
                    bq = a + R @ np.array([sx * 1.2, dy, dz])
                    det.append(fin(a, bq, 0.7, R @ np.array([0, -dz, dy])))
                    det.append(("add", Cone(a, bq, rf(0.3), _tip(0.12)), 0.08))
        elif style == "black":
            for sx in (-1, 1):
                b = (P((sx * 1.2, 1.1, 1.3)), P((sx * 2.2, 2.4, 2.8)), P((sx * 2.0, -1.6, 3.0)))  # curving forward
                horns.append(b)
                _ringed_horn(det, *b, 0.85)
                det.append(("sub", Sphere(P((sx * 0.7, -1.5, 0.6)), 0.6), 0.15))  # deep, skull-like sockets
                det.append(("add", Ellipsoid(P((sx * 1.0, -2.6, 0.4)), (0.45, 1.6, 0.4), R), 0.2))  # gaunt cheek ridge
        elif style == "white":
            for j in range(6):  # crest frill webbed between spines
                a = P((0, 0.4 + 0.9 * j, 1.8 - 0.25 * j))
                bq = a + R @ np.array([0, 1.4, 1.6 - 0.2 * j])
                det.append(fin(a, bq, 0.9, R @ np.array([1.0, 0, 0])))
                det.append(("add", Cone(a, bq, rf(0.32), _tip(0.12)), 0.08))
            for sx in (-1, 1):
                b = (P((sx * 1.2, 1.2, 1.2)), P((sx * 2.0, 3.0, 1.0)), P((sx * 2.4, 4.6, 0.4)))
                horns.append(b)
                _ringed_horn(det, *b, 0.6, rings=(0.35,))
            body.append(("add", E((0, -6.1, 0.3), (0.9, 0.9, 0.7)), 0.4))  # beaked snout
        elif style == "brass":
            for j in range(5):  # blade-like head plate: stacked swept fins flaring back from the brow
                a = P((0, -0.8 + 0.7 * j, 1.6 + 0.1 * j))
                bq = a + R @ np.array([0, 2.6 + 0.3 * j, 1.4 - 0.15 * j])
                for sx in (-1, 1):
                    det.append(fin(a + R @ np.array([sx * 0.5, 0, 0]), bq + R @ np.array([sx * (0.9 + 0.35 * j), 0, 0]), 1.0,
                                   R @ np.array([0, -1.0, 2.0])))
            for sx in (-1, 1):
                b = (P((sx * 1.3, 1.0, 1.0)), P((sx * 2.2, 3.0, 1.0)), P((sx * 2.6, 4.6, 0.4)))
                horns.append(b)
                _ringed_horn(det, *b, 0.6, rings=(0.35,))
            for j in range(3):  # chin ridge
                a = J((0, -4.4 + 1.3 * j, -2.1))
                det.append(fin(a, a + R @ Rj @ np.array([0, 0.9, -0.9]), 0.6, R @ np.array([1.0, 0, 0])))
        elif style == "bronze":
            for sx in (-1, 1):
                b = (P((sx * 1.15, 1.2, 1.4)), P((sx * 1.6, 3.8, 2.0)), P((sx * 1.4, 6.4, 1.2)))
                horns.append(b)
                _ringed_horn(det, *b, 0.75)
                for j in range(4):  # ridged frill fanned between horn and jaw
                    a = P((sx * 1.8, 1.0 + 0.2 * j, 0.9 - 0.55 * j))
                    bq = a + R @ np.array([sx * 0.9, 2.6, 0.3 - 0.3 * j])
                    det.append(fin(a, bq, 0.8, R @ np.array([0, -(0.3 - 0.3 * j), 2.6])))
                    det.append(("add", Cone(a, bq, rf(0.3), _tip(0.12)), 0.08))
                a = J((sx * 1.2, -2.8, -2.0))  # jaw tendrils
                det += bezier_tube_ops(a, a + R @ np.array([sx * 0.3, 0.4, -1.0]), a + R @ np.array([sx * 0.4, 1.3, -1.8]), rf(0.38), rf(0.24), n=6, k=0.1)
        elif style == "copper":
            for sx in (-1, 1):
                b = (P((sx * 1.0, 1.0, 1.5)), P((sx * 1.3, 4.4, 2.1)), P((sx * 1.4, 7.8, 1.8)))  # straight back
                horns.append(b)
                _ringed_horn(det, *b, 0.8, rings=(0.14, 0.26, 0.38, 0.5, 0.62, 0.74))
                body.append(("add", E((sx * 1.2, -1.4, 1.25), (0.95, 2.0, 0.65), rot_matrix(0, sx * 10, sx * 8)), 0.45))  # heavy brow
        elif style == "gold":
            for sx in (-1, 1):
                b = (P((sx * 1.15, 1.2, 1.5)), P((sx * 1.8, 3.6, 2.6)), P((sx * 1.9, 5.8, 2.2)))
                horns.append(b)
                _ringed_horn(det, *b, 0.75, rings=(0.3, 0.55))
                for a0, d1, d2 in ((P((sx * 0.9, -5.6, -0.2)), (sx * 0.8, 0.6, -1.0), (sx * 1.3, 2.0, -2.2)),
                                   (J((sx * 1.0, -4.0, -2.0)), (sx * 0.4, 0.8, -1.2), (sx * 0.6, 2.2, -2.0))):  # whiskers
                    det += bezier_tube_ops(a0, a0 + R @ np.array(d1), a0 + R @ np.array(d2), rf(0.38), rf(0.24), n=7, k=0.1)
                for j in range(2):  # soft frills behind the jaw
                    a = P((sx * 1.85, 1.4, -0.7 + 0.5 * j))
                    bq = a + R @ np.array([sx * 0.8, 2.4, -0.4 + 0.6 * j])
                    det.append(fin(a, bq, 0.8, R @ np.array([0, 0.4 - 0.6 * j, 2.4])))
        elif style == "silver":
            for j in range(5):  # sweeping head frill webbed back from the brow
                for sx in (-1, 1):
                    a = P((sx * (0.6 + 0.25 * j), 0.0 + 0.9 * j, 1.7 - 0.15 * j))
                    bq = a + R @ np.array([sx * 0.6, 2.2, 0.9 - 0.15 * j])
                    det.append(fin(a, bq, 0.9, R @ np.array([sx * 1.0, 0, 0.3])))
                    det.append(("add", Cone(a, bq, rf(0.3), _tip(0.12)), 0.08))
            for j in range(3):  # chin frill
                a = J((0, -4.6 + 1.3 * j, -2.1))
                det.append(fin(a, a + R @ Rj @ np.array([0, 0.9, -1.0]), 0.6, R @ np.array([1.0, 0, 0])))
            for sx in (-1, 1):
                horns.append((P((sx * 1.0, 1.0, 1.6)), P((sx * 1.3, 2.4, 2.4)), P((sx * 1.4, 3.6, 2.6))))
        else:
            raise ValueError(style)
        eyes = [(P((sx * 0.4, -1.4, 0.6)), R @ _n((sx * 0.85, -0.45, 0.25))) for sx in (-1, 1)]
        info = {"eyes": eyes, "top": P((0, -0.6, 0.6)), "mouth0": P((0, -0.8, -1.2)), "mouth1": P((0, -5.4, -1.3)),
                "horns": horns}
        return body, det, info
    return head_ops
