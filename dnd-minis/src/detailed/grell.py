"""Grell, Medium, 25 mm base: a floating aberration of the Underdark, a man-sized naked brain with a hooked
beak and ten long tentacles trailing beneath it. It drops out of the dark on its prey: the brain tips
forward, beak gaping, two barbed tentacles thrown out to paralyze, one wound round the sword it has just
torn from its victim's hand, the rest trailing down to the cave floor.

Body: two cerebral hemispheres parted by a deep fissure and covered in winding folds of even width, with a
smaller ridged cerebellum behind. The beak grows out of a wrinkled collar of flesh: a long hooked upper half
over a shorter lower one, with a tongue between.
Tentacles: ten, in a ring under the brain, thick at the root, finely ringed, each ending in a club of barbs.

Base (rocky): a stalagmite, a skull and the victim's dropped helmet, stones.

No SRD stat block, so the base is engraved with the name only. Size, the ten tentacles, the beak and the hover
are from the stat block summary at https://www.aidedd.org/monster/grell.

Conventions: millimetres, Z up, the beak faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.otyugh import bezier
from detailed.parts import sword_ops
from detailed.undead import Tube, skull_ops

META = {"name": "Grell", "diam": 25.0, "size": "M", "height": 25.0, "color": (148, 150, 112)}
TAGS = {"category": "monster", "race": "grell", "creature_type": "aberration", "role": "ambusher",
        "weapons": ["beak", "tentacles"], "gear": ["sword", "helmet"], "armor": "none",
        "features": ["exposed brain", "hooked beak", "ten tentacles", "barbs", "skull", "cave base"],
        "pose": "hovering, tentacles lashing"}
HEAD_TOP = None


class _Squash(Func):
    """prim narrowed by the factor s along the unit vector n through c."""

    def __init__(self, prim, c, n, s):
        c, n = np.asarray(c, float), _n(n)

        def fn(X, Y, Z):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            t = ((X - c[0]) * n[0] + (Y - c[1]) * n[1] + (Z - c[2]) * n[2]) * (1.0 / s - 1.0)
            return prim(X + t * n[0], Y + t * n[1], Z + t * n[2]) * s
        super().__init__(fn, *prim.bbox())


def tentacle(ctrl, r0, r1, rng, n=40, coil=None, barbs=True):
    """Ops for a ringed tentacle along a Bezier curve (then the points `coil`), thick at the root, ending in a
    club of barbs."""
    P = [bezier(ctrl, t) for t in np.linspace(0, 1, n)]
    if coil is not None:
        P += list(coil)
    P = np.array(P)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    u = s / s[-1]
    rs = r1 + (r0 - r1) * (1 - u) ** 1.2
    if not config.FDM:  # fine rings
        rs = rs + 0.05 * np.sin(2 * math.pi * s / 0.95)
    ops = [("add", Tube(P, rs), 0.45)]
    if not barbs:
        return ops
    w = _n(P[-1] - P[-3])
    a, b, _ = frame(w)
    ops.append(("add", Ellipsoid(P[-1] - w * 0.2, (r1 * 1.45, r1 * 1.45, 1.15), np.stack([a, b, w], 1)), 0.2))
    m = config.fdm_pick(5, 3)
    for ring, (back, tilt, ln) in enumerate(((0.45, 0.95, 0.7),)):
        for j in range(m):
            th = 2 * math.pi * (j + 0.5 * ring) / m + rng.uniform(-0.2, 0.2)
            d = _n(w * math.cos(tilt) + (a * math.cos(th) + b * math.sin(th)) * math.sin(tilt))
            q = P[-1] - w * back
            ops.append(("add", Cone(q, q + d * (r1 + ln), config.fdm_pick(0.54, 0.6), _tip(0.26)), 0.12))
    ops.append(("add", Cone(P[-1], P[-1] + w * 1.4, config.fdm_pick(0.5, 0.6), _tip(0.24)), 0.12))
    return ops


def build(seed=1135):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.112)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    c = np.array([0.0, 1.9, H + 19.6])
    M = rot_matrix(13, 3, 0)  # tipped forward over the prey
    L = lambda x, y, z: c + M @ np.array([x, y, z], float)  # noqa: E731
    # ---- the brain: two hemispheres, temporal lobes
    ops = []
    for sx in (-1, 1):
        ops += [("add", Ellipsoid(L(sx * 2.55, 0.2, 0.4), (3.95, 6.7, 4.7), M), 0.0 if sx < 0 else 0.35),
                ("add", Ellipsoid(L(sx * 3.6, -0.6, -1.9), (3.1, 4.6, 2.7), M), 0.5)]  # temporal lobe
    ops.append(("add", Ellipsoid(L(0, 0.2, 0.2), (3.4, 6.3, 4.3), M), 0.5))  # keeps the fissure from splitting the brain
    fc = field_from_ops(ops, h, pad=0.7)
    X, Y, Z = fc.grid()
    dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
    u, v, w = (M[0, i] * dx + M[1, i] * dy + M[2, i] * dz for i in range(3))
    band = np.abs(fc.d) < 2.0
    Xb, Yb, Zb, ub, wb = (np.broadcast_to(q, fc.d.shape)[band] for q in (X, Y, Z, u, w))
    # sulci: the zero lines of a sum of plane waves of one wavelength in random directions wander at an even
    # spacing, as the folds of a brain do; the distance to the nearest line comes from the gradient
    wr = np.random.default_rng(seed + 7)
    K = wr.normal(size=(26, 3))
    K *= 2 * math.pi / config.fdm_pick(3.3, 4.2) / np.linalg.norm(K, axis=1)[:, None]
    q, G = np.zeros(Xb.shape), np.zeros((3,) + Xb.shape)
    for (kx, ky, kz), ph in zip(K, wr.uniform(0, 2 * math.pi, len(K))):
        t = kx * Xb + ky * Yb + kz * Zb + ph
        q += np.cos(t)
        sn = np.sin(t)
        G -= np.stack([kx * sn, ky * sn, kz * sn])
    dist = np.abs(q) / np.maximum(np.sqrt((G ** 2).sum(0)), 3.5)
    groove = np.clip(1.0 - dist / config.fdm_pick(0.5, 0.55), 0.0, 1.0) ** 1.2 * config.fdm_pick(0.56, 0.5)
    fissure = np.clip(1.0 - np.abs(ub) / 0.7, 0.0, 1.0) * 1.0 * np.clip((wb + 1.5) / 2.0, 0.0, 1.0)
    fc.d[band] = (fc.d[band] * 0.85 + np.maximum(groove, fissure) - 0.3).astype(np.float32)
    brain = fc
    # ---- everything else in one field, the brain merged in
    lo, hi = np.array([-R_b + 0.05, -R_b + 0.05, H - 0.7]), np.array([R_b - 0.05, R_b - 0.05, H + 29.0])
    f = Field(lo, hi, h)
    body = [("add", Func(lambda X, Y, Z: _sample(brain, X, Y, Z), brain.lo + h, brain.lo + h * (brain.n - 2)), 0.0),
            ("add", Displace(Ellipsoid(L(0, 5.6, -3.0), (3.5, 2.3, 2.1), M),
                             lambda X, Y, Z: 0.17 * np.sin(5.2 * (Z - 0.35 * Y)), 0.2), 0.3),  # cerebellum, ridged
            ("add", Ellipsoid(L(0, 0.6, -4.3), (4.7, 5.0, 1.7), M), 0.7)]  # the disc the tentacles hang from
    f.apply_ops(body)
    # ---- beak
    side = M @ np.array([1.0, 0, 0])
    b0 = L(0, -5.6, -1.3)
    for k in range(3):  # wrinkled collar
        f.add(Torus(L(0, -5.5 - 0.62 * k, -1.35 - 0.05 * k), M @ np.array([0, -1.0, -0.05]), 2.45 - 0.22 * k, config.fdm_pick(0.6, 0.65)), k=0.25)
    f.add(Sphere(L(0, -5.4, -1.3), 2.5), k=0.3)
    up = [L(0, -5.0, -0.6), L(0, -8.6, 0.9), L(0, -11.6, 0.2), L(0, -10.9, -4.2)]
    lw = [L(0, -5.0, -2.2), L(0, -7.2, -3.0), L(0, -8.8, -3.9), L(0, -9.3, -3.9)]
    ts = np.linspace(0, 1, 26)
    f.sub(Ellipsoid(L(0, -7.6, -1.75), (1.35, 2.2, 0.75), M), k=0.15)  # gape
    for ctrl, r0, r1, sq in ((up, 1.95, 0.2, 0.8), (lw, 1.35, 0.25, 0.95)):
        f.add(_Squash(Tube([bezier(ctrl, t) for t in ts], [max(_tip(r1), r0 + (r1 - r0) * t ** 1.25) for t in ts], exact=True), b0, side, sq), k=0.12)
    f.sub(Ellipsoid(L(0, -7.9, -1.85), (0.85, 1.9, 0.5), M), k=0.1)
    f.add(Tube([L(0, -6.0, -2.0), L(0, -7.7, -1.95), L(0, -8.9, -2.35)], [0.6, rf(0.45), rf(0.3)]), k=0.12)  # tongue
    for sx in (-1, 1):  # nostrils
        p = bezier(up, 0.3) + side * sx * 1.45 + M @ np.array([0, 0, 0.45])
        f.sub(Ellipsoid(p, (0.5, 0.55, 0.28), M), k=0.08)
    # ---- ten tentacles: (root azimuth, control offsets, tip) in base coordinates, z above the base top
    T = [(-35, (8.5, -5.5, 12.0), (9.2, -8.5, 3.5), (7.6, -8.2, 0.9)),      # floor, front left
         (-145, (-9.0, -4.5, 11.0), (-10.0, -8.0, 4.0), (-7.6, -7.4, 0.8)),  # floor, front right
         (35, (8.5, 6.0, 9.0), (6.0, 8.0, 3.0), (9.0, 5.2, 0.7)),            # floor, back left
         (145, (-8.5, 7.0, 9.0), (-5.5, 9.0, 3.0), (-9.2, 5.4, 0.7)),        # floor, back right
         (90, (0.0, 9.5, 9.0), (-3.0, 11.0, 3.0), (1.6, 10.4, 0.7)),         # floor, back
         (-90, (0.5, -3.0, 9.0), (-3.5, -1.0, 4.0), (0.8, -3.6, 0.8)),       # floor, middle front
         (60, (3.0, 3.5, 8.0), (-1.0, 3.0, 4.0), (3.2, 2.4, 0.6))]           # floor, middle back
    tops = []
    for a, p1, p2, p3 in T:
        a = math.radians(a)
        r = L(3.1 * math.cos(a), 0.6 + 3.3 * math.sin(a), -4.6)
        tops += tentacle([r, r + np.array([0, 0, -1.8])] + [np.array([x, y, H + z]) for x, y, z in (p1, p2, p3)],
                         1.15, config.fdm_pick(0.52, 0.6), rng)
    # two thrown out at the prey
    for sx, tip in ((-1, (-6.9, -8.2, 15.4)), (1, (5.2, -8.8, 12.6))):
        r = L(sx * 2.4, -2.6, -4.4)
        tops += tentacle([r, r + np.array([sx * 3.2, -1.5, -5.0]), np.array([sx * 7.5, -7.5, H + 5.0]), np.array([*tip[:2], H + tip[2]])],
                         1.1, config.fdm_pick(0.5, 0.6), rng)
    # and one round the sword it has torn away
    r = L(3.6, 1.0, -4.3)
    g = np.array([9.0, 0.4, H + 14.4])  # the grip
    sd = _n(np.array([-0.05, 0.12, 1.0]))
    e1, e2, _ = frame(sd)
    coil = [g + sd * (1.0 - 0.21 * t) + 0.95 * (e1 * math.cos(t + 2.6) + e2 * math.sin(t + 2.6)) for t in np.linspace(0, 3.6 * math.pi, 44)]
    tops += tentacle([r, r + np.array([2.0, 0, -4.0]), np.array([8.6, 3.5, H + 9.0]), np.array([9.4, 3.2, H + 13.8]), coil[0]],
                     1.1, config.fdm_pick(0.5, 0.58), rng, coil=coil[1:], barbs=False)
    f.apply_ops(tops)
    f.apply_ops(sword_ops(g - sd * 9.8, sd, blade_len=8.2, spin=0.0))
    # ---- cave floor
    nA = Noise3(1.6, seed + 3)
    gops = [("add", Displace(Cone((-3.4, 6.6, H - 0.2), (-3.9, 6.9, H + 5.4), 1.7, 0.45), lambda X, Y, Z: 0.3 * nA(X, Y, Z) + 0.12 * np.sin(4.5 * Z), 0.45), 0.2),
            ("add", Displace(Cone((-5.4, 8.2, H - 0.2), (-5.6, 8.4, H + 2.4), 1.1, 0.4), lambda X, Y, Z: 0.2 * nA(X, Y, Z), 0.3), 0.3)]
    sb, _ = skull_ops(np.array([4.6, -5.2, H + 1.5]), rot_matrix(-12, 14, 25), s=config.fdm_pick(0.82, 0.92), jaw_open=0.0, teeth=not config.FDM)
    gops += sb
    hc = np.array([-3.2, -7.6, H + 0.75])  # the victim's helmet, rolled on its side
    Rh = rot_matrix(-68, 0, -30)
    ax = Rh @ np.array([0, 0, 1.0])
    gops += [("add", Ellipsoid(hc, (1.9, 2.1, 2.3), Rh), 0.0), ("sub", Ellipsoid(hc - ax * 1.6, (1.1, 1.3, 1.5), Rh), 0.05),
             ("add", Torus(hc - ax * 0.35, ax, 2.0, rf(0.32)), 0.08),
             ("add", Tube([hc + Rh @ np.array([0, 2.15 * math.cos(t), 2.35 * math.sin(t)]) for t in np.linspace(0.1, math.pi - 0.1, 16)], [rf(0.3)] * 16), 0.1)]
    for x, y, q in ((8.9, 0.6, 0.6), (-9.6, 0.4, 0.75), (-8.6, 1.6, 0.5), (4.6, 7.6, 0.6), (0.2, -10.3, 0.55)):
        gops.append(("add", Ellipsoid((x, y, H + 0.1), (q, q * 0.8, q * 0.7), rot_matrix(0, 0, 50 * x)), 0.12))
    f.apply_ops(gops)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    low = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2), f.d.shape)  # nothing overhangs the bevel at floor level
    f.d = np.where(np.broadcast_to(Zg, f.d.shape) < H + 0.35, np.maximum(f.d, low), f.d).astype(np.float32)
    tp = f.surface_point(L(2.8, 0, 0), (0, 0, 1.0), t_max=8.0)
    HEAD_TOP = float(tp[2] - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    return max((base + f.to_manifold()).decompose(), key=lambda q: q.volume())


def _sample(src, X, Y, Z):
    """Field src sampled at grid points (trilinear)."""
    X, Y, Z = np.broadcast_arrays(X, Y, Z)
    return src.sample(np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)).reshape(X.shape)


def measure_height(m):
    """Top of the brain above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/grell.py",
#  "items": [
#   {"id": "detail:grell", "name": "Grell", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/grell.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark"],
#     "features": ["barbs", "cave base", "exposed brain", "hooked beak", "skull", "ten tentacles"],
#     "gear": ["helmet", "sword"],
#     "pose": ["hovering, tentacles lashing"],
#     "race": ["grell"],
#     "role": ["ambusher"],
#     "weapons": ["beak", "tentacles"]}}
#  ]}
# ///
