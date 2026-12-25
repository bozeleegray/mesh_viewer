"""Tsuchinoko, Small, 25 mm base: the fat snake cryptid of Japanese folklore, a short, stout serpent as thick as a
beer bottle with a thin neck and a rat-like tail, said to leap a metre into the air, roll down slopes with its
tail in its mouth, snore, chirp, and drink sake. It lies draped over a mossy stump in a mountain meadow, head up
and grinning, a toppled sake bottle beside it, under a villager's reward poster nailed to a post.

Detail pass:
- Body: one smooth, flattened, bottle-fat barrel bent over the stump, with a pinched neck and a thin tail (it was
  a stack of rings).
- Skin (`_snakeskin`): rows of overlapping diamond scales that shrink with the body toward the neck and tail,
  dark saddle blotches sunk along the back, and broad belly scutes.
- Head: a triangular viper's head with heavy brows, slit eyes, a wide open grin with two fangs, and a forked
  tongue (from the front the old one read as a mushroom).
- Base (earth): the stump has cut rings, bark and roots; blades of grass in tufts (they were cones), a mushroom,
  the bottle's rope and spilt sake, a cup.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix, smax
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.gray_ooze import _curve, _limb
from detailed.magma_mephit import crust_fn
from detailed.spinefur import spine_coords
from detailed.undead import Tube

META = {"name": "Tsuchinoko", "diam": 25.0, "size": "S", "height": 11.0, "color": (120, 110, 70)}
TAGS = {"category": "monster", "race": "tsuchinoko", "creature_type": "beast", "role": "cryptid",
        "weapons": ["fangs"], "gear": ["sake bottle"], "armor": "none",
        "features": ["fat snake", "thin tail", "grinning head"],
        "pose": "draped over a stump, head raised"}
HEAD_TOP = None


def _smooth(x):
    x = np.clip(x, 0, 1)
    return x * x * (3 - 2 * x)


def _snakeskin(f, Q, rs, around, amp, blotch):
    """Diamond scales in the body's own frame: `around` scales in a ring whatever the girth, so they shrink with
    the body; scutes across the belly. blotch: depth of the saddle marks."""
    tang = np.gradient(Q, axis=0)
    band, j, P, _arc, _al, ang, _r = spine_coords(f, Q, tang, 0.45)
    ds = np.linalg.norm(np.diff(Q, axis=0), axis=1)
    pitch = 2 * math.pi * np.asarray(rs) / around
    cum = np.concatenate([[0.0], np.cumsum(ds / ((pitch[1:] + pitch[:-1]) / 2))])
    tn = tang / np.linalg.norm(tang, axis=1, keepdims=True)
    v = (cum[j] + np.einsum("ij,ij->i", P - Q[j], tn[j]) / pitch[j]) / 1.25
    u = ang / (2 * math.pi) * around
    p, q = u + v, v - u  # diamond lattice
    fp, fq = p - np.floor(p), q - np.floor(q)
    edge = np.minimum(np.minimum(fp, 1 - fp), np.minimum(fq, 1 - fq))
    scale = _smooth(edge / 0.36) * (0.75 + 0.25 * (fp + fq) / 2)
    fs = v * 0.9 - np.floor(v * 0.9)
    scute = np.clip(fs / 0.7, 0, 1) * _smooth((1 - fs) / 0.28)
    belly = np.clip((np.abs(ang) - 2.05) / 0.2, 0, 1)
    size = np.clip(np.asarray(rs)[j] / 1.6, 0.35, 1.0)
    rel = amp * size * ((1 - belly) * (scale - 0.6) + belly * (scute - 0.6))
    s = np.concatenate([[0.0], np.cumsum(ds)])[j]
    c = (s / 2.7) - np.round(s / 2.7)
    sad = np.clip(1.25 - np.sqrt((c / 0.30) ** 2 + (ang / 0.95) ** 2), 0, 0.25) * 4  # saddles along the back
    f.d[band] = (f.d[band] - rel + blotch * size * sad).astype(np.float32)


def _grass(f, x, y, z, n, rng, hgt=2.6):
    """A tuft of flat, pointed blades leaning out from a common root."""
    for i in range(n):
        a = 2 * math.pi * (i + rng.uniform(-0.3, 0.3)) / n
        d = np.array([math.cos(a), math.sin(a), 0])
        b = np.array([x, y, z - 0.2]) + d * 0.45
        L = hgt * rng.uniform(0.65, 1.1)
        m = b + d * 0.2 + (0, 0, L * 0.55)
        t = config.fdm_pick(0.62, 1.1)
        side = np.cross(d, (0, 0, 1.0))
        f.add(FlatCone(b, m, 0.55, 0.48, t, side=side, rr=0.15), k=0.08)
        f.add(FlatCone(m, m + d * 0.75 + (0, 0, L * 0.45), 0.48, config.fdm_pick(0.3, 0.55), t, side=side, rr=0.15), k=0.05)


def build(seed=6161):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf, fp = config.r_feature, config.fdm_pick
    rng = np.random.default_rng(seed)
    G = H + 0.2
    ST = G + 3.0
    box = ((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 13.5))
    # ---- the body, meshed on its own field so the skin touches nothing else
    f = Field(*box, config.vox(0.072))
    ctrl = [(6.6, 5.4, G + 0.7), (5.4, 6.4, G + 1.2), (3.6, 5.6, G + 2.6), (2.6, 3.4, ST + 1.7), (1.9, 0.8, ST + 1.95), (0.2, -1.3, ST + 2.0),
            (-2.0, -1.5, ST + 2.3), (-3.0, -2.4, ST + 3.7), (-2.4, -3.9, ST + 5.0)]
    rad = [0.42, 0.55, 0.85, 1.9, 2.45, 2.4, 1.6, 0.98, 0.95]
    Q = _curve(ctrl, 14)
    rs = np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rad)), rad)
    rs = np.convolve(np.pad(rs, 6, mode="edge"), np.ones(13) / 13, mode="valid")
    rs[:14] = np.maximum(rs[:14], fp(0.38, 0.52))
    for i in range(0, len(Q) - 1, 6):  # in short runs, each evaluated only near itself
        f.add(Tube(Q[i:i + 7], rs[i:i + 7], exact=True))
    _snakeskin(f, Q, rs, 20 if not config.FDM else 14, fp(0.17, 0.12), fp(0.14, 0.1))
    # ---- head
    hc = Q[-1] + np.array([0.25, -1.0, 0.35])
    M = rot_matrix(6, 0, 14)
    P = lambda x, y, z: hc + M @ np.array([x, y, z], float)  # noqa: E731
    E = lambda c, r, rx=0, ry=0, rz=0: Ellipsoid(P(*c), r, M @ rot_matrix(rx, ry, rz))  # noqa: E731
    f.add(E((0, 0.1, 0.25), (1.6, 1.6, 0.95)), k=0.5)
    f.add(E((0, -1.5, 0.12), (1.05, 1.5, 0.62), 8), k=0.45)  # snout
    for sx in (-1, 1):
        f.add(E((sx * 1.25, 0.55, -0.05), (0.85, 1.15, 0.75), 0, 0, sx * 14), k=0.4)  # venom glands: the triangle's corners
    f.add(E((0, -0.9, -0.85), (1.15, 1.75, fp(0.42, 0.62)), -14), k=0.25)  # lower jaw, dropped
    f.sub(E((0, -1.9, -0.42), (0.95, 1.55, 0.34), -6), k=0.12)  # the grin
    for sx in (-1, 1):
        f.sub(_limb([P(sx * 0.75, -1.9, -0.4), P(sx * 1.25, -0.8, -0.3), P(sx * 1.75, 0.05, 0.12)], [fp(0.2, 0.22), fp(0.18, 0.2), fp(0.12, 0.14)]), k=0.06)  # corners turned up
        f.add(E((sx * 0.98, -0.75, 0.62), (0.52, 0.55, 0.5)), k=0.05)  # eye
        f.sub(Box(P(sx * 1.42, -0.95, 0.66), (0.16, 0.12, 0.32), 0.05, M @ rot_matrix(0, 0, -sx * 25)), k=0.02)  # slit pupil
        f.add(_limb([P(sx * 0.62, -1.5, 0.62), P(sx * 1.0, -0.85, 0.92), P(sx * 1.35, 0.1, 0.72)], [fp(0.3, 0.42), fp(0.4, 0.48), 0.4]), k=0.3)  # brow
        f.sub(Sphere(P(sx * 0.35, -2.85, 0.35), 0.15), k=0.03)  # nostril
        f.add(Cone(P(sx * 0.55, -2.25, -0.05), P(sx * 0.52, -2.2, -0.95), fp(0.32, 0.5), rf(fp(0.2, 0.45))), k=0.04)  # fang
    for i in range(3):  # head shields
        f.add(E((0, 0.35 - 0.85 * i, 1.12 - 0.13 * i), (0.55 - 0.08 * i, 0.4, 0.16)), k=0.05) if not config.FDM else None
    tr = rf(fp(0.31, 0.58))
    t0, t1 = P(0, -1.6, -0.62), P(0, -3.6, -0.7)
    f.add(_limb([t0, P(0, -2.7, -0.55), t1], [tr * 1.3, tr * 1.1, tr]), k=0.05)
    for sx in (-1, 1):
        f.add(_limb([t1, P(sx * 0.3, -4.1, -0.55), P(sx * 0.75, -4.6, -0.2)], [tr, tr, tr]), k=0.04)
    HEAD_TOP = float(hc[2] + 1.2 - H)
    # ---- stump
    g = Field(*box, config.vox(0.08))
    sc = np.array([0.6, 0.9])
    bark, nz = crust_fn(seed, amp=0.18, crack=0.09, cell=0.7), Noise3(0.8, seed)

    def stump(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X - sc[0], Y - sc[1]
        r, a = np.sqrt(x * x + y * y), np.arctan2(y, x)
        rr = 4.0 + 0.2 * np.sin(3 * a + 1) + 1.1 * np.exp(-(Z - G) / 0.9) * (0.65 + 0.35 * np.cos(5 * a))
        ridge = 0.2 * np.abs(np.sin(9 * a + 1.5 * nz(X, Y, Z * 0.4)))
        top = ST - 0.1 * np.clip(1 - np.abs(np.sin(r * 4.4 + 0.3 * np.sin(2 * a))) / 0.35, 0, 1) * (r < 3.6)
        return smax((r - rr + ridge + 0.5 * bark(X, Y, Z)) * 0.8, Z - top, 0.12)
    g.add(Func(stump, (sc[0] - 6.5, sc[1] - 6.5, G - 0.8), (sc[0] + 6.5, sc[1] + 6.5, ST + 0.3)))
    for a, L in ((-155, 3.6), (-95, 2.8), (-35, 3.4), (35, 3.2), (105, 3.4), (170, 3.0)):
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        b = np.array([sc[0], sc[1], G]) + d * 4.0
        g.add(_limb([b + (0, 0, 1.0), b + d * L * 0.5 + (0.3, 0.2, 0.35), b + d * L + (0, 0, -0.15)], [1.05, 0.75, 0.5]), k=0.45)
    moss = lambda X, Y, Z: 0.16 * nz(X * 3, Y * 3, Z * 3)  # noqa: E731
    for x, y, z, r in ((-3.2, 2.6, ST - 0.2, 1.1), (-2.4, 3.6, ST - 0.7, 1.0), (4.3, -1.2, ST - 0.5, 0.9)):
        g.add(Displace(Ellipsoid((x, y, z), (r * 1.15, r, r * 0.55)), moss, 0.2), k=0.2)
    # ---- sake bottle, spill, cup
    sb, ax = np.array([-6.4, -5.0, G + 1.0]), _n(np.array([0.85, -0.5, 0.05]))
    g.add(_limb([sb - ax * 1.0, sb, sb + ax * 0.9, sb + ax * 1.7, sb + ax * 2.4, sb + ax * 2.9], [1.05, 1.2, 1.0, 0.55, 0.5, 0.62], 5), k=0.05)
    g.sub(Cone(sb + ax * 2.9, sb + ax * 4.0, fp(0.18, 0.12), fp(0.28, 0.2)), k=0.03)
    for t in (1.45, 1.75):
        g.add(Torus(sb + ax * t, ax, 0.62, rf(fp(0.2, 0.3))), k=0.03)  # rope round the neck
    g.add(Ellipsoid(sb + ax * 4.1 + (0, -0.1, -0.95), (1.5, 1.0, fp(0.3, 0.6)), rot_matrix(0, 0, -25)), k=0.2)  # spilt sake
    cc = np.array([1.4, -7.9, G - 0.1])
    g.add(Cone(cc, cc + (0, 0, 0.75), 0.62, 0.8), k=0.05)
    g.sub(Ellipsoid(cc + (0, 0, 1.6), (fp(0.55, 0.45), fp(0.55, 0.45), 0.62)), k=0.06)
    # ---- reward poster on its post
    pp = np.array([-6.6, 4.6, G])
    yaw = rot_matrix(0, 0, -18)
    L = lambda x, y, z: pp + yaw @ np.array([x, y, z], float)  # noqa: E731
    g.add(Displace(Box(L(0, 0, 4.1), (0.62, 0.62, 4.6), 0.12, yaw), lambda X, Y, Z: 0.06 * np.sin(9 * X + 7 * Y + 1.5 * nz(X, Y, Z * 0.3)), 0.07), k=0.0)
    g.add(Ellipsoid(L(0, 0, 0.1), (1.4, 1.4, 0.6)), k=0.4)

    def sheet(X, Y, Z):  # paper with curling lower corners
        d = [X - pp[0], Y - pp[1], Z - pp[2]]
        u, v, w = (yaw[0, i] * d[0] + yaw[1, i] * d[1] + yaw[2, i] * d[2] for i in range(3))
        v = v + 0.95 + 0.35 * np.clip((5.4 - w) / 1.5, 0, 1) ** 2 * np.abs(u)
        return smax(smax(np.abs(u) - 1.75, np.abs(w - 6.2) - 2.0, 0.1), np.abs(v) - fp(0.42, 0.56), 0.12) * 0.85
    g.add(Func(sheet, pp + (-3, -3, 3.8), pp + (3, 3, 8.6)), k=0.05)
    fy = -0.95 - fp(0.42, 0.56)
    for x, z0, n in ((1.25, 7.5, 5), (0.75, 7.5, 6)):
        for i in range(n):
            g.add(Box(L(x, fy, z0 - 0.42 * i), (0.17, 0.12, 0.13), 0.03, yaw), k=0.02) if not config.FDM else None
    g.add(_limb([L(-1.35, fy, 5.3), L(-0.8, fy, 5.7), L(-0.2, fy, 5.5), L(0.35, fy, 5.8)], [fp(0.16, 0.25), fp(0.42, 0.5), fp(0.4, 0.5), fp(0.22, 0.32)]), k=0.05)  # the drawing
    g.add(Box(L(-0.45, fy, 7.45), (0.75, 0.12, 0.22), 0.04, yaw), k=0.02)
    for sx in (-1, 1):
        g.add(Sphere(L(sx * 1.4, fy, 7.95), 0.2), k=0.02)
    # ---- grass, mushroom
    for x, y, n in ((6.9, -4.2, 6), (8.6, 0.4, 5), (-2.4, 8.0, 6), (-9.2, 0.0, 5), (4.6, -7.8, 5)):
        _grass(g, x, y, G, n, rng)
    mc = np.array([7.2, 2.6, G - 0.2])
    g.add(_limb([mc, mc + (0.1, 0, 0.9), mc + (0, 0, 1.6)], [0.5, 0.42, 0.42]), k=0.05)
    g.add(Ellipsoid(mc + (0, 0, 1.75), (1.05, 1.05, fp(0.6, 0.8))), k=0.08)
    for q in (f, g):
        X, Y, Zg = q.grid()
        q.d = np.maximum(q.d, (H - 0.6) - np.broadcast_to(Zg, q.d.shape)).astype(np.float32)
        q.d = np.maximum(q.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3)).astype(np.float32)
        q.d[q.d == 0] = 1e-4
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    m = base + g.to_manifold() + f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the raised head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tsuchinoko.py",
#  "items": [
#   {"id": "detail:tsuchinoko", "name": "Tsuchinoko", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 11.0, "preview": "dnd-minis/previews/detail/tsuchinoko.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "environment": ["grassland", "mountain"],
#     "features": ["fat snake", "grinning head", "thin tail"],
#     "gear": ["sake bottle"],
#     "origin": ["japanese"],
#     "pose": ["draped over a stump, head raised"],
#     "race": ["tsuchinoko"],
#     "role": ["cryptid"],
#     "weapons": ["fangs"]}}
#  ]}
# ///
