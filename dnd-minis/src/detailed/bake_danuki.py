"""Bake-danuki, Medium, 25 mm base: the jolly shape-shifting raccoon dog of Japanese folklore, a trickster
who sets a leaf on its head to change its form and is pictured as a pot-bellied wanderer with a straw hat,
a sake flask and an unpaid bar ledger. It stands upright on a stepping-stone path, round belly out, a
leaf on its crown, the wide straw hat (kasa) hanging on its back by a cord, a gourd-bellied sake flask
(tokkuri) on a rope in its right hand and the bound ledger (kayoi-cho) tucked under its left arm, its
thick ringed tail curled down behind it to the ground.

Built directly as one signed-distance field in the 25 mm frame: hind feet and short legs, a big round
belly, a chest and narrow shoulders, short arms, a round head with a raccoon-dog mask (raised cheek ruffs,
sunken eye patches), small rounded ears and a short muzzle, a ringed bushy tail, and props (leaf, kasa,
cord, tokkuri with rope, ledger). A soft noise fur texture on the body.

Base (earth): packed earth with two flat stepping stones.

Detail pass (#1698): combed fur strands running down the body in clumps (the noise is now a soft
clumping under them); a ringed raccoon-dog mask with brow tufts, whisker pads, a nose pad and nostrils
(resin); fingered, clawed paws; broad, low tail bands in place of rope-like rings; straw bundles and a bound
rim on the kasa; a cork in the tokkuri; a title slip, page edges (resin) and a stitched spine on the
ledger; moss tufts at the stepping stones' edges.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Bake-danuki", "diam": 25.0, "size": "M", "height": 15.0, "color": (128, 104, 78)}
TAGS = {"category": "monster", "race": "bake-danuki", "creature_type": "fey", "role": "trickster",
        "weapons": [], "gear": ["sake flask", "ledger", "straw hat", "leaf"], "armor": "none",
        "features": ["pot belly", "raccoon-dog mask", "ringed tail", "leaf on head", "shapeshifter"],
        "pose": "standing upright, belly out, flask in hand"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def build(seed=2263):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), config.vox(0.07))
    nz = Noise3(0.45, seed)
    fine = Noise3(0.2, seed + 1)
    fur = lambda X, Y, Z: 0.05 * nz(X, Y, Z) + 0.03 * fine(X, Y, Z)  # soft clumping; the combed strands come later
    cn = lambda X, Y, Z: 0.15 * nz(X, Y, Z)
    # stepping stones
    for (x, y, a, b, r) in ((0.0, -0.4, 5.4, 4.4, 10), (-5.0, 7.2, 3.4, 2.8, -20)):
        f.add(Displace(Ellipsoid(np.array([x, y, H + 0.2]), (a, b, 0.75), rot_matrix(0, 0, r)), cn, 0.2), k=0.4)
    G = H + 0.9  # stone top
    # feet and short legs
    for sx in (-1, 1):
        ft = np.array([sx * 1.7, -1.2, G + 0.45])
        f.add(Displace(Ellipsoid(ft, (1.05, 1.5, 0.6), rot_matrix(0, 0, -sx * 12)), fur, 0.25), k=0.3)
        for o in (-0.45, 0.0, 0.45):
            f.add(Sphere(ft + np.array([o + sx * 0.15, -1.25, -0.1]), 0.34), k=0.1)  # toes
        f.add(Displace(Tube([ft + np.array([0, 0.3, 0.2]), np.array([sx * 1.8, -0.4, G + 2.6]), np.array([sx * 1.6, -0.1, G + 4.2])],
                            [0.95, 1.0, 1.2]), fur, 0.25), k=0.6)
    # big round belly, chest, narrow shoulders
    bc = np.array([0.0, -0.6, G + 6.0])
    f.add(Displace(Ellipsoid(bc, (3.5, 3.4, 3.2)), fur, 0.2), k=0.6)
    f.add(Displace(Ellipsoid(np.array([0.0, 0.2, G + 8.6]), (2.6, 2.2, 2.0)), fur, 0.25), k=1.0)
    f.add(Torus(bc + np.array([0, -3.25, 0.0]), _n((0, -1.0, 0.05)), 0.32, 0.16), k=0.05)  # navel rim
    f.sub(Sphere(bc + np.array([0, -3.4, 0.0]), 0.26), k=0.05)
    # head: round, cheek ruffs, mask, short muzzle, round ears
    hc = np.array([0.0, -0.4, G + 11.6])
    f.add(Displace(Ellipsoid(hc, (2.3, 2.1, 2.0)), fur, 0.2), k=0.6)
    f.add(Cone(np.array([0.0, 0.0, G + 9.6]), hc + np.array([0, 0.2, -1.0]), 1.5, 1.4), k=0.6)  # neck
    for sx in (-1, 1):
        f.add(Displace(Ellipsoid(hc + np.array([sx * 1.75, -0.9, -0.8]), (1.0, 0.9, 0.9)), fur, 0.3), k=0.5)  # cheek ruff
        f.sub(Ellipsoid(hc + np.array([sx * 0.85, -1.95, 0.15]), (0.62, 0.35, 0.42), rot_matrix(0, sx * 20, 0)), k=0.18)  # mask patch
        f.add(Sphere(hc + np.array([sx * 0.82, -1.72, 0.18]), 0.34), k=0.06)  # eye
        f.add(Torus(hc + np.array([sx * 0.88, -1.9, 0.15]), _n((sx * 0.35, -1.0, 0.1)), 0.66, rf(0.17)), k=0.08)  # the mask patch's rim
        f.add(Cone(hc + np.array([sx * 0.5, -1.75, 0.85]), hc + np.array([sx * 1.1, -1.6, 1.25]), rf(0.22), rf(0.16)), k=0.08)  # brow tuft
        f.add(Ellipsoid(hc + np.array([sx * 0.45, -2.6, -0.75]), (0.42, 0.42, 0.35)), k=0.15)  # whisker pad
        ea = hc + np.array([sx * 1.45, 0.2, 1.55])
        f.add(_FlatEllipse(ea, _n((1.0, 0, -sx * 0.4)) * sx, np.array([0, 0, 1.0]), np.array([0, 1.0, 0]), 0.7, 0.62, 0.36), k=0.2)  # round ear
    f.add(Cone(hc + np.array([0, -1.3, -0.4]), hc + np.array([0, -2.85, -0.65]), 0.95, 0.62), k=0.4)  # muzzle
    f.add(Ellipsoid(hc + np.array([0, -2.98, -0.45]), (0.5, 0.36, 0.38)), k=0.12)  # nose pad
    if not config.FDM:
        for sx in (-1, 1):
            f.sub(Sphere(hc + np.array([sx * 0.18, -3.3, -0.5]), 0.1), k=0.02)  # nostrils
    f.sub(Cone(hc + np.array([-0.6, -2.4, -1.2]), hc + np.array([0.6, -2.4, -1.2]), 0.1), k=0.05)  # smile
    # leaf on the crown
    lc = hc + np.array([0.2, -0.2, 2.05])
    f.add(_FlatEllipse(lc, _n((1.0, 0.3, 0)), _n((-0.3, 1.0, 0.25)), _n((0, -0.25, 1.0)), 0.75, 1.5, 0.35), k=0.1)
    f.add(Cone(lc + np.array([0, -1.4, -0.1]), lc + np.array([0, -1.9, -0.35]), 0.34, 0.32), k=0.05)  # stem
    f.sub(Cone(lc + np.array([-0.15, -1.2, 0.36]), lc + np.array([0.15, 1.2, 0.5]), 0.08), k=0.03)  # midrib
    HEAD_TOP = float(lc[2] + 0.3 - H)
    # straw hat hanging on the back by a cord over the shoulders
    kc = np.array([0.0, 3.3, G + 7.4])
    kn = _n((0, 1.0, 0.25))
    ku, kv = np.array([1.0, 0, 0]), _n(np.cross(kn, np.array([1.0, 0, 0])))
    f.add(_FlatEllipse(kc, ku, kv, kn, 4.2, 4.2, 0.42), k=0.2)  # brim
    f.add(Cone(kc, kc + kn * 1.9, 2.4, 0.4), k=0.3)  # crown cone
    for r in (1.4, 2.4, 3.4):
        f.add(Torus(kc + kn * 0.42, kn, r, rf(0.14)), k=0.04)  # plaited rings
    f.add(Torus(kc, kn, 4.15, rf(0.3)), k=0.06)  # the bound rim
    for j in range(16):  # radial straw bundles standing on the brim
        a = 2 * math.pi * j / 16
        dv = ku * math.cos(a) + kv * math.sin(a)
        f.add(Cone(kc + kn * 0.25 + dv * 2.5, kc + kn * 0.25 + dv * 3.95, rf(0.17), rf(0.17)), k=0.04)
    for sx in (-1, 1):
        f.add(Tube(spline([np.array([sx * 1.2, 1.6, G + 9.4]), np.array([sx * 1.6, -0.6, G + 9.6]),
                           np.array([sx * 0.6, -1.8, G + 9.2])], 4), [rf(0.32)] * 10), k=0.05)  # cord
    # arms
    for sx in (-1, 1):
        sh = np.array([sx * 2.4, 0.2, G + 9.0])
        el = np.array([sx * 3.6, -0.2, G + 7.0]) if sx < 0 else np.array([sx * 3.4, 0.4, G + 7.0])
        wr = np.array([sx * 4.4, -1.4, G + 5.6]) if sx < 0 else np.array([sx * 2.6, -1.6, G + 6.6])
        f.add(Displace(Tube([sh, el, wr], [1.0, 0.8, 0.7]), fur, 0.2), k=0.5)
        pw = wr + (wr - el) * 0.3
        f.add(Sphere(pw, 0.75), k=0.2)  # paw
        fd = _n(wr - el)
        sd_ = _n(np.cross(fd, (0, 0, 1.0)))
        for o_ in (-0.42, -0.14, 0.14, 0.42):  # fingers curled under, each with a claw
            fq = pw + fd * 0.55 + sd_ * o_ - np.array([0, 0, 0.2])
            f.add(Sphere(fq, rf(0.26)), k=0.08)
            f.add(Cone(fq + fd * 0.15, fq + fd * 0.35 - np.array([0, 0, 0.3]), rf(0.15), rf(0.1)), k=0.03)
    # tokkuri (sake flask) on a rope from the right paw
    pr = np.array([-4.5, -1.6, G + 5.0])
    fl = np.array([-4.9, -2.0, G + 1.8])
    f.add(Tube([pr, pr + np.array([-0.1, -0.1, -0.8]), fl + np.array([0, 0, 1.9])], [rf(0.32)] * 3), k=0.05)  # rope
    f.add(Ellipsoid(fl, (1.15, 1.15, 1.25)), k=0.1)  # gourd body
    f.add(Cone(fl + np.array([0, 0, 0.9]), fl + np.array([0, 0, 1.9]), 0.6, 0.42), k=0.25)  # neck
    f.add(Torus(fl + np.array([0, 0, 1.75]), (0, 0, 1.0), 0.42, 0.14), k=0.05)  # rope collar
    f.add(Torus(fl + np.array([0, 0, 0.3]), (0, 0, 1.0), 1.12, rf(0.15)), k=0.05)  # glaze band
    f.add(Cone(fl + np.array([0, 0, 1.85]), fl + np.array([0, 0, 2.35]), 0.42, 0.36), k=0.05)  # cork stopper
    # ledger tucked under the left arm against the flank
    lb = np.array([3.2, -1.2, G + 6.3])
    f.add(Box(lb, np.array([0.45, 1.5, 1.95]), 0.12, rot_matrix(0, -14, 8)), k=0.15)
    Rl = rot_matrix(0, -14, 8)
    f.add(Box(lb + Rl @ np.array([0.38, 0.3, 0.3]), np.array([0.16, 0.42, 1.2]), 0.04, Rl), k=0.04)  # the title slip
    if not config.FDM:
        for j in range(5):  # the page block's edge
            f.sub(Box(lb + Rl @ np.array([0.0, -1.52, -1.5 + 0.75 * j]), np.array([0.32, 0.06, 0.04]), 0.0, Rl), k=0.01)
    for j in range(4):  # cord stitches along the spine
        f.add(Torus(lb + Rl @ np.array([0.0, 1.5, -1.3 + 0.85 * j]), Rl @ np.array([0, 0, 1.0]), 0.42, rf(0.14)), k=0.03)
    # ringed bushy tail curling down behind to the ground
    Q = spline([np.array([0.0, 2.6, G + 5.0]), np.array([0.6, 4.8, G + 3.2]), np.array([1.6, 5.8, G + 1.2]),
                np.array([3.2, 5.0, G + 0.6])], 6)
    n = len(Q)
    f.add(Displace(Tube(Q, [1.25 + 0.35 * math.sin(math.pi * i / (n - 1)) for i in range(n)]), fur, 0.2), k=0.5)
    for i in range(2, n - 1, 3):
        d = _n(Q[min(i + 1, n - 1)] - Q[i - 1])
        f.add(Torus(Q[i], d, 0.95 + 0.35 * math.sin(math.pi * i / (n - 1)), 0.5), k=0.3)  # broad, low colour bands
    # ---- combed fur: strands running down the body, broken into clumps (not on the props or the stones)
    idx = np.nonzero(np.abs(f.d) < 0.3)
    P = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    keep = (P[:, 2] > G + 0.35) & (np.linalg.norm(P - kc, axis=1) > 4.6) & (np.linalg.norm(P - fl, axis=1) > 2.5) \
        & (np.linalg.norm(P - lb, axis=1) > 2.6) & (np.linalg.norm(P - lc, axis=1) > 2.0)
    P = P[keep]
    idx = tuple(i_[keep] for i_ in idx)
    th = np.arctan2(P[:, 1] + 0.4, P[:, 0]) * 2.6
    n3 = Noise3(0.6, seed + 3)
    ph = th / 0.42 + 0.9 * n3(P[:, 0], P[:, 1], P[:, 2]) + 0.25 * P[:, 2]
    g = ph - np.floor(ph)
    strand = config.fdm_pick(0.07, 0.09) * (np.abs(g - 0.5) * 2 - 0.5)
    f.d[idx] = (f.d[idx] + strand).astype(np.float32)
    nm = Noise3(0.3, seed + 4)
    for (x, y) in ((4.2, -3.6), (-4.6, 3.2), (-2.6, 9.4), (5.6, 1.6), (-6.6, -2.0)):  # moss tufts at the stones' edges
        f.add(Displace(Ellipsoid(np.array([x, y, H + 0.35]), (0.9, 0.7, 0.45)), lambda X, Y, Z: 0.15 * nm(X, Y, Z), 0.15), k=0.2)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the leaf on the crown above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bake_danuki.py",
#  "items": [
#   {"id": "detail:bake_danuki", "name": "Bake-danuki", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/bake_danuki.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["urban"],
#     "features": ["leaf on head", "pot belly", "raccoon-dog mask", "ringed tail", "shapeshifter"],
#     "gear": ["leaf", "ledger", "sake flask", "straw hat"],
#     "origin": ["japanese"],
#     "pose": ["standing upright, belly out, flask in hand"],
#     "race": ["bake-danuki"],
#     "role": ["trickster"]}}
#  ]}
# ///
