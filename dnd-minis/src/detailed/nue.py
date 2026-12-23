"""Nue, Medium, 25 mm base: the chimera of Japanese legend that brings ill fortune and storms, stalking
low across a rocky ledge under a wisp of black storm cloud. It has the snarling face of a monkey, the
body of a tanuki, the legs of a tiger, and a living snake for a tail that rears over its back to strike
past its shoulder.

Built on the Panther (`panther.py`: the long, low stalking cat body, Wolf leg kit, broad paws, sleek coat),
reworked:
- Head: a snarling macaque. A domed cranium, a flat face with a heavy brow ridge, deep-set eyes, a short
  jutting muzzle with flared nostrils, the jaw dropped to bare long upper and lower fangs, small round
  ears, and a shaggy ruff of fur framing the face and covering the neck.
- Body: a tanuki's rounded belly and thick fur. A shaggy coat layered over the panther's coat and tiger
  stripes cut across the back and the legs.
- Tail: a living serpent. The panther tail is re-routed to rise and arch over the rump and back, ringed
  with belly scutes. It ends in a viper head with jaws open, fangs bared and eyes under ridged brows,
  striking forward past the shoulder.

Base (rocky, from the Panther): the boulder, gnawed bone, grass and pebbles, plus a curling wisp of black
storm cloud swept up from the ground behind the forelegs.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Displace, Ellipsoid, Noise3, Sphere
from detailed import panther
from detailed.canine import _n, _tip
from detailed.folk import Torus

META = {"name": "Nue", "diam": 25.0, "size": "M", "height": 13.0, "color": (120, 96, 70)}
TAGS = {"category": "monster", "race": "nue", "creature_type": "monstrosity", "role": "omen",
        "weapons": ["bite", "claws", "snake bite"], "gear": [], "armor": "none",
        "features": ["monkey face", "snake tail", "tiger stripes", "fangs", "storm cloud"],
        "pose": "stalking low, snake tail rearing over the back"}

# tail re-routed: up from the rump, arching over the back, the snake's neck reaching forward over the shoulders
TAIL = [(0.0, 7.4, 8.4), (0.3, 9.2, 9.6), (0.7, 10.2, 12.2), (0.6, 9.4, 14.8), (0.3, 7.4, 16.2),
        (0.0, 5.0, 16.4), (-0.2, 2.6, 15.6)]


def monkey_head_ops(c, R, s=1.0, jaw_open=30.0):
    """Snarling macaque head (local -Y forward). Same return shape as panther.head_ops."""
    C = np.asarray(c, float)
    s = 1.05
    P = lambda q: C + s * (R @ np.asarray(q, float))  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(q), np.asarray(rad, float) * s, R if rr is None else R @ rr)  # noqa: E731
    rf = config.r_feature
    body, det, ears = [], [], []
    body.append(("add", E((0, 0.35, 0.35), (1.35, 1.4, 1.35)), 0.0))  # domed cranium
    body.append(("add", E((0, -0.8, 0.0), (1.2, 0.7, 1.05)), 0.5 * s))  # flat face
    body.append(("add", E((0, -1.05, 0.62), (1.15, 0.42, 0.3)), 0.25 * s))  # heavy brow ridge
    for sx in (-1, 1):
        body.append(("add", E((sx * 0.95, -0.85, -0.25), (0.5, 0.55, 0.55)), 0.35 * s))  # cheek pads
    body.append(("add", E((0, -1.55, -0.45), (0.78, 0.75, 0.6)), 0.4 * s))  # short jutting muzzle
    body.append(("sub", E((0, -1.75, -0.95), (0.6, 0.9, 0.25)), 0.08 * s))  # gape
    piv = np.array([0, -0.4, -0.75])
    from detailkit.sdf import rot_matrix
    Rj0 = rot_matrix(jaw_open, 0, 0)
    J = lambda q: C + s * (R @ (piv + Rj0 @ (np.asarray(q, float) - piv)))  # noqa: E731
    Rj = R @ Rj0
    body.append(("add", Ellipsoid(J((0, -1.25, -1.05)), np.array([0.7, 0.85, 0.35]) * s, Rj), 0.3 * s))  # lower jaw
    body.append(("add", Ellipsoid(J((0, -1.3, -0.88)), np.array([0.38, 0.7, 0.14]) * s, Rj), 0.06 * s))  # tongue
    # shaggy ruff framing the face and covering the neck
    fur = Noise3(0.35, 77)
    ruff = Displace(Torus(P((0, -0.2, 0.0)), R @ np.array([0, 1.0, 0.25]), 1.55 * s, 0.6 * s),
                    lambda X, Y, Z: 0.14 * fur(X, Y, Z), 0.16)
    body.append(("add", ruff, 0.4 * s))
    body.append(("add", Displace(Ellipsoid(P((0, 1.8, -0.6)), np.array([1.6, 1.8, 1.5]) * s, R),
                                 lambda X, Y, Z: 0.14 * fur(X, Y, Z), 0.16), 0.6 * s))  # neck mane
    eyes = []
    for sx in (-1, 1):
        ec = (sx * 0.5, -1.05, 0.25)
        det.append(("sub", Sphere(P((ec[0], ec[1] - 0.2, ec[2])), 0.34 * s), 0.08 * s))  # deep socket
        det.append(("add", Sphere(P(ec), 0.26 * s), 0.02 * s))  # eyeball
        det.append(("sub", Sphere(P((sx * 0.16, -2.27, -0.3)), 0.11 * s), 0.03 * s))  # flared nostrils
        # fangs
        det.append(("add", Cone(P((sx * 0.38, -2.0, -0.78)), P((sx * 0.36, -1.95, -1.5)), rf(0.2 * s), _tip(0.07 * s)), 0.05 * s))
        det.append(("add", Cone(J((sx * 0.34, -1.85, -0.92)), J((sx * 0.33, -1.9, -0.35)), rf(0.18 * s), _tip(0.07 * s)), 0.05 * s))
        if not config.FDM:  # brow furrows
            det.append(("sub", Cone(P((sx * 0.2, -1.4, 0.65)), P((sx * 0.45, -1.3, 0.95)), 0.05 * s), 0.03 * s))
        eyes.append(P(ec))
        # small round ears set on the sides, half buried in the ruff
        ears.append(("add", E((sx * 1.45, 0.25, 0.35), (0.25, 0.5, 0.6)), 0.15 * s))
        ears.append(("sub", Sphere(P((sx * 1.72, 0.15, 0.35)), 0.3 * s), 0.05 * s))
    for k in range(4):  # incisors
        x = -0.24 + 0.16 * k
        det.append(("add", Sphere(P((x, -2.08, -0.82)), rf(0.1 * s)), 0.03 * s))
    det.append(("add", E((0, -2.12, -0.15), (0.38, 0.2, 0.22)), 0.1 * s))  # nose pad
    info = {"eyes": eyes, "nose": P((0, -2.1, -0.2)), "skull": P((0, 0.6, 0.6)), "muzzle": P((0, -1.6, -0.4))}
    # the snake head at the tail tip (part of the same body field)
    body += snake_ops(C)
    return body, det, ears, info


def snake_ops(_c):
    g = panther_g[0]
    pts = [np.array([x, y, g + z]) for x, y, z in TAIL]
    tip = pts[-1]
    fwd = _n(tip - pts[-2] + np.array([0, -0.4, -0.5]))
    side = _n(np.cross(fwd, (0, 0, 1)))
    up = np.cross(side, fwd)
    rf = config.r_feature
    ops = []
    # belly scute rings along the arched tail
    tp, tu = panther.catmull([(x, y, g + z) for x, y, z in TAIL])
    for i in range(20, len(tp) - 6, 16):
        ax = _n(tp[i + 1] - tp[i - 1])
        rr = config.r_haft(0.95 - 0.3 * tu[i])
        ops.append(("add", Torus(tp[i], ax, rr * 0.92, rf(0.16)), 0.05))
    Rh = np.stack([side, -fwd, up], 1)  # local -Y forward
    P = lambda q: tip + 1.4 * (Rh @ np.asarray(q, float))  # noqa: E731
    ops.append(("add", Ellipsoid(P((0, -0.6, 0.15)), np.array((0.95, 1.1, 0.55)) * 1.4, Rh), 0.3))  # skull
    ops.append(("add", Ellipsoid(P((0, -1.6, 0.25)), np.array((0.6, 0.8, 0.35)) * 1.4, Rh), 0.3))  # snout
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(P((sx * 0.5, -0.9, 0.55)), np.array((0.32, 0.45, 0.2)) * 1.4, Rh), 0.1))  # brow ridge
        ops.append(("add", Sphere(P((sx * 0.62, -1.0, 0.38)), rf(0.3)), 0.03))  # eyes
        ops.append(("add", Cone(P((sx * 0.35, -1.9, -0.05)), P((sx * 0.33, -1.75, -0.75)), rf(0.26), rf(0.14)), 0.05))  # fangs
    ops.append(("add", Ellipsoid(P((0, -1.2, -0.8)), np.array((0.62, 1.0, 0.36)) * 1.4, Rh @ _rx(35)), 0.15))  # dropped lower jaw
    return ops


def _rx(a):
    a = math.radians(a)
    return np.array([[1, 0, 0], [0, math.cos(a), -math.sin(a)], [0, math.sin(a), math.cos(a)]])


panther_g = [0.0]


def build(seed=4141):
    from detailkit.bases import base_dims
    _, H, _ = base_dims(META["diam"])
    panther_g[0] = H + 0.15
    orig = (panther.head_ops, panther.TAIL, panther.textured_base, panther.spine_noise, dict(panther.META))
    tb = panther.textured_base

    def base_with_cloud(D, kind, seed=0):
        from detailkit.sdf import field_from_ops
        g = H + 0.15
        nz = Noise3(0.5, seed + 3)
        cl = []
        for i, (x, y, z, r) in enumerate(((-5.4, -2.0, 0.8, 1.6), (-5.8, -0.4, 2.2, 1.3), (-5.0, 1.0, 3.4, 1.1),
                                          (-3.8, 1.6, 4.4, 0.9), (-2.8, 1.2, 5.2, 0.7), (6.0, -1.4, 0.7, 1.4),
                                          (6.4, 0.6, 1.8, 1.1), (5.6, 2.0, 2.6, 0.8))):
            cl.append(("add", Displace(Sphere((x, y, g + z), r), lambda X, Y, Z: 0.25 * nz(X, Y, Z), 0.3), 0.6))
        cf = field_from_ops(cl, config.vox(0.08), pad=0.6)
        cf.d = np.maximum(cf.d, (H - 0.6) - np.broadcast_to(cf.grid()[2], cf.d.shape)).astype(np.float32)
        b, info = tb(D, kind, seed=seed)
        return b + cf.to_manifold(), info

    try:
        g = H + 0.15

        def striped_noise(f, amp, cell, sd, band_w=0.6):
            # the panther's coat ripple with tiger stripes added: wavy bands across the back, flanks and legs
            orig[3](f, amp, cell, sd, band_w=band_w)
            band = np.abs(f.d) < band_w
            X, Y, Z = (np.broadcast_to(A, f.d.shape)[band] for A in f.grid())
            w = np.sin(Y * 2.1 + 0.9 * np.sin(Z * 0.9) + 0.5 * np.abs(X)) + 0.25 * np.sin(Z * 2.3)
            on = (w > 0.55) & (Y > -4.8) & (Y < 6.2) & (Z > g + 1.5) & (Z < g + 11.5)
            f.d[band] = (f.d[band] + np.where(on, config.fdm_pick(0.16, 0.12), 0.0)).astype(np.float32)
        panther.spine_noise = striped_noise
        panther.head_ops = monkey_head_ops
        panther.TAIL = TAIL
        panther.textured_base = base_with_cloud
        panther.META.update(META)
        m = panther.build(seed)
    finally:
        panther.head_ops, panther.TAIL, panther.textured_base, panther.spine_noise = orig[:4]
        panther.META.clear()
        panther.META.update(orig[4])
    return m


def measure_height(m):
    """Top of the shoulder blades above the base top."""
    return panther.TOP
