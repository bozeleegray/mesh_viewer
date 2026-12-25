"""Intellect Devourer, Tiny, 25 mm base: an aberration of the Underdark, a living brain that walks on four
clawed, beast-like legs. It hunts thinking creatures by the scent of their minds, eats the brain of a stunned
victim and takes its place inside the skull. Here it stalks over the cave floor and has just come to its last
host: the right forepaw is hooked over the broken rim of an empty skull, the left braced, the haunches bunched
to spring.

Brain: two cerebral hemispheres parted by a deep fissure and covered in winding folds of even width, temporal
lobes low on the sides, a finely ridged cerebellum behind. It has no eyes and no face.
Legs: on a pad of sinew under the brain, each with a muscled upper part, a lean lower part with tendons, a
knuckled paw and four hooked claws (three on FDM).

Base (rocky): the opened skull with the lifted cap of the cranium beside it, stalagmites and stones.

No SRD stat block, so the base is engraved with the name only. Size (Tiny) and habitat are from the stat block
summary at https://www.aidedd.org/monster/intellect-devourer. Shown larger than true scale, as the other Tiny
figures are, so that it prints and handles.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n, _tip
from detailed.undead import Tube, skull_ops, spline

META = {"name": "Intellect Devourer", "diam": 25.0, "size": "S", "height": 17.0, "color": (168, 128, 122)}
TAGS = {"category": "monster", "race": "intellect devourer", "creature_type": "aberration", "role": "body thief",
        "weapons": ["claws"], "gear": [], "armor": "none",
        "features": ["exposed brain", "four clawed legs", "opened skull", "stalagmites", "cave base"],
        "pose": "stalking, one forepaw hooked over an opened skull"}
HEAD_TOP = None


def _sample(src, X, Y, Z):
    """Field src sampled at grid points (trilinear)."""
    X, Y, Z = np.broadcast_arrays(X, Y, Z)
    return src.sample(np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)).reshape(X.shape)


def _fold(fc, M, c, seed):
    """Cut winding sulci and the fissure into the brain field fc. The zero lines of a sum of plane waves of one
    wavelength in random directions wander at an even spacing, as the folds of a brain do; the distance to the
    nearest line comes from the gradient."""
    X, Y, Z = fc.grid()
    dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
    u, w = (M[0, i] * dx + M[1, i] * dy + M[2, i] * dz for i in (0, 2))
    band = np.abs(fc.d) < 1.8
    Xb, Yb, Zb, ub, wb = (np.broadcast_to(q, fc.d.shape)[band] for q in (X, Y, Z, u, w))
    # evaluate the pattern at the nearest surface point, so the grooves cut straight in and leave no thin flakes
    N = np.stack([g[band] for g in np.gradient(gaussian_filter(np.minimum(fc.d, 4.0), 3.0), fc.h)])
    N /= np.maximum(np.sqrt((N ** 2).sum(0)), 0.2)
    Xb, Yb, Zb = (q - fc.d[band] * n for q, n in zip((Xb, Yb, Zb), N))
    rng = np.random.default_rng(seed)
    K = rng.normal(size=(26, 3))
    K *= 2 * math.pi / 2.7 / np.linalg.norm(K, axis=1)[:, None]
    q, G = np.zeros(Xb.shape), np.zeros((3,) + Xb.shape)
    for (kx, ky, kz), ph in zip(K, rng.uniform(0, 2 * math.pi, len(K))):
        t = kx * Xb + ky * Yb + kz * Zb + ph
        q += np.cos(t)
        sn = np.sin(t)
        G -= np.stack([kx * sn, ky * sn, kz * sn])
    G -= (G * N).sum(0) * N  # along the surface
    dist = np.abs(q) / np.maximum(np.sqrt((G ** 2).sum(0)), 3.0)
    t = np.clip(1.0 - dist / 0.72, 0.0, 1.0)
    groove = (1.0 - np.sqrt(np.maximum(1.0 - t * t, 0.0))) * config.fdm_pick(0.85, 0.75)  # rounded folds
    fissure = np.clip(1.0 - np.abs(ub) / 0.65, 0.0, 1.0) * np.clip((wb + 1.5) / 2.0, 0.0, 1.0)
    fc.d[band] = (fc.d[band] * 0.85 + np.maximum(groove, fissure) - 0.25).astype(np.float32)
    fc.d = gaussian_filter(np.minimum(fc.d, 4.0), 0.7)


def _leg(root, joint, wrist, paw, yaw, pitch=0.0, r=(2.0, 1.15, 0.8), bulge=1.0):
    """Leg from root over joint (elbow or knee) and wrist (or hock) to a clawed paw centred on `paw`; the toes
    point along yaw (degrees, 0 = -Y) and tip down by pitch degrees."""
    root, joint, wrist, paw = (np.asarray(p, float) for p in (root, joint, wrist, paw))
    fp = config.fdm_pick
    ops = [("add", Cone(root, joint, r[0], r[1]), 0.6)]
    up, lo = _n(joint - root), _n(wrist - joint)
    bend = _n(up - lo)  # points out of the bend, over the joint
    for a, s, rad in ((0.42, 0.78, 0.62), (0.5, -0.72, 0.58)):  # upper bellies, front and back
        ops.append(("add", Cone(root + (joint - root) * (a - 0.28) + bend * s * r[0], root + (joint - root) * (a + 0.32) + bend * s * 0.75 * r[1], r[0] * rad * bulge, r[1] * 0.55), 0.12))
    side = _n(np.cross(up, lo))
    for sg in (-1, 1):  # flank strands, running from the upper leg over the joint into the lower
        q = [root + (joint - root) * 0.1 + side * sg * r[0] * 0.3, root + (joint - root) * 0.5 + side * sg * r[0] * 0.62, joint + side * sg * r[1] * 0.82 - bend * 0.15, joint + (wrist - joint) * 0.6 + side * sg * r[2] * 0.72, wrist + side * sg * r[2] * 0.6]
        ops.append(("add", Tube(spline(q, 8), np.linspace(0.62, 0.34, 33)), 0.1))
    for t in (0.0, 0.3, 0.6):  # creased skin over the joint
        ops.append(("sub", Tube([joint + (wrist - joint) * (0.1 + 0.16 * t) + bend * r[1] * 1.25 + side * v * r[1] for v in (-0.9, 0.0, 0.9)], [0.2, 0.26, 0.2]), 0.08))
    ops.append(("add", Sphere(joint + bend * 0.4, r[1] * 0.8), 0.12))  # the point of the joint
    ops.append(("add", Cone(joint, wrist, r[1], r[2]), 0.3))
    ops.append(("add", Cone(joint + (wrist - joint) * 0.12 - bend * 0.5, joint + (wrist - joint) * 0.55 - bend * 0.35, r[1] * 0.85, r[2] * 0.75), 0.12))  # lower belly
    ops.append(("add", Cone(joint + (wrist - joint) * 0.35 + bend * r[2] * 0.75, wrist + bend * r[2] * 0.55, 0.42, 0.36), 0.08))  # tendon
    ops.append(("add", Cone(wrist, paw, r[2], fp(0.95, 1.0)), 0.3))
    P = rot_matrix(0, 0, yaw) @ rot_matrix(pitch, 0, 0)
    ops.append(("add", Ellipsoid(paw, (1.45, 1.3, 0.85), P), 0.35))
    n = fp(4, 3)
    for j in range(n):
        t = (j - (n - 1) / 2) / ((n - 1) / 2)
        T = P @ rot_matrix(0, 0, t * 34)
        base = paw + P @ np.array([t * 0.95, -0.45, 0.1])
        ln = 1.0 - 0.18 * abs(t)
        k = base + T @ np.array([0, -1.0 * ln, 0.45])  # knuckle
        e = base + T @ np.array([0, -1.85 * ln, -0.15])
        ops.append(("add", Cone(base, k, 0.58, fp(0.56, 0.62)), 0.12))
        ops.append(("add", Cone(k, e, fp(0.54, 0.62), fp(0.48, 0.58)), 0.1))
        cl = [e + T @ np.array(q) for q in ((0, 0.1, 0.12), (0, -0.7, 0.2), (0, -1.3, -0.1), (0, -1.6, -0.6))]
        ops.append(("add", Tube(spline(cl, 5), np.linspace(fp(0.44, 0.56), _tip(0.2), 16)), 0.06))
    return ops


def build(seed=1140):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.095, 0.1))
    rf, fp = config.r_feature, config.fdm_pick
    G = H + 0.15
    c = np.array([0.3, 1.4, H + 11.6])
    M = rot_matrix(9, -4, -8)  # front low, weight on its left side, looking to the skull
    L = lambda x, y, z: c + M @ np.array([x, y, z], float)  # noqa: E731
    # ---- brain
    ops = []
    for sx in (-1, 1):
        ops += [("add", Ellipsoid(L(sx * 2.3, -0.2, 0.5), (3.5, 6.5, 4.3), M), 0.0 if sx < 0 else 0.3),
                ("add", Ellipsoid(L(sx * 3.3, -0.9, -1.6), (2.7, 4.3, 2.4), M), 0.4)]  # temporal lobe
    ops.append(("add", Ellipsoid(L(0, -0.2, 0.2), (3.0, 6.1, 3.9), M), 0.45))  # keeps the fissure from splitting it
    brain = field_from_ops(ops, h, pad=0.7)
    _fold(brain, M, c, seed + 7)
    f = Field((-R_b + 0.05, -R_b + 0.05, H - 0.7), (R_b - 0.05, R_b - 0.05, H + 18.5), h)
    body = [("add", Func(lambda X, Y, Z: _sample(brain, X, Y, Z), brain.lo + h, brain.lo + h * (brain.n - 2)), 0.0)]
    for sx in (-1, 1):  # cerebellum: two finely ridged lobes
        body.append(("add", Displace(Ellipsoid(L(sx * 1.35, 5.2, -2.3), (2.1, 2.0, 1.8), M),
                                     lambda X, Y, Z: 0.15 * np.sin(6.0 * (Z - 0.3 * Y)), 0.2), 0.15))
    body += [("add", Ellipsoid(L(0, -0.4, -3.3), (3.7, 5.0, 1.5), M), 0.5)]  # pad of sinew the legs grow from
    f.apply_ops(body)
    # ---- legs
    sk = np.array([-3.9, -6.8, H + 3.3])  # the opened skull
    legs = _leg(L(3.0, -3.0, -3.2), (6.2, -2.0, H + 5.0), (5.1, -3.7, H + 2.2), (fp(5.1, 4.9), -4.9, G + 0.75), fp(20, 13), r=(1.75, 1.1, 0.82))
    legs += _leg(L(-3.0, -3.2, -3.0), (-7.4, -2.6, H + 8.9), (-6.2, -4.5, H + 8.1), (-5.4, -5.6, H + 6.7), -12, 42, r=(1.7, 1.1, 0.82))
    legs += _leg(L(3.1, 2.8, -3.2), (6.9, 1.6, H + 6.4), (6.2, 6.0, H + 3.2), (6.3, 4.6, G + 0.75), 16, r=(2.25, 1.25, 0.82), bulge=1.1)
    legs += _leg(L(-3.1, 2.8, -3.0), (-6.7, 1.0, H + 6.0), (-6.4, 5.4, H + 3.2), (-6.4, 4.0, G + 0.75), -14, r=(2.25, 1.25, 0.82), bulge=1.1)
    # ---- the skull, its cranium sawn open and empty
    Rk = rot_matrix(-6, 5, -14)
    sops, _ = skull_ops(sk, Rk, s=1.2, jaw_open=0.0, teeth=not config.FDM)
    if config.FDM:  # the teeth are left out: close the jaws with one solid row, scored between the upper and lower
        q = lambda x, y, z: sk + 1.2 * Rk @ np.array([x, y, z])  # noqa: E731
        sops.append(("add", Ellipsoid(q(0, -1.6, -2.1), (1.15, 1.1, 0.75), Rk), 0.2))
        for x in (-0.5, 0.0, 0.5):
            sops.append(("sub", Cone(q(x, -2.62 + 0.4 * abs(x), -1.75), q(x, -2.62 + 0.4 * abs(x), -2.45), 0.16), 0.05))
    sub = Field(f.lo, (R_b - 0.05, R_b - 0.05, H + 7.0), h)
    sub.apply_ops(sops)
    nA, nB = Noise3(1.6, seed + 3), Noise3(1.1, seed + 4)
    X, Y, Z = sub.grid()
    zc = sk[2] + 1.75 + 0.25 * (Y - sk[1]) * 0.3 + 0.35 * nB(X, Y, np.zeros_like(Z[:, :, :1]))  # broken edge
    cup = Ellipsoid(sk + Rk @ np.array([0, 0.45, 1.5]), fp((1.6, 1.95, 1.75), (1.4, 1.75, 1.65)), Rk)
    sub.d = np.maximum(np.maximum(sub.d, Z - zc), -cup(X, Y, Z)).astype(np.float32)
    f.add(Func(lambda X, Y, Z: _sample(sub, X, Y, Z), sub.lo + h, sub.lo + h * (sub.n - 2)), k=0.05)
    f.apply_ops(legs)
    # ---- cave floor
    gops = []
    for (x, y, r, z) in ((-1.6, 9.4, 1.35, 4.2), (0.6, 9.9, 0.95, 2.2), (-3.4, 9.7, 0.8, 1.5)):
        gops.append(("add", Displace(Cone((x, y, H - 0.2), (x + 0.2, y - 0.1, H + z), r, fp(0.4, 0.55)),
                                     lambda X, Y, Z: 0.4 * nA(1.3 * X, 1.3 * Y, 0.7 * Z), 0.45), 0.25))
    # the lifted cap of the cranium, lying like a bowl
    cc, Rc = np.array([1.2, -8.2, H + 1.25]), rot_matrix(14, -10, 0)
    cap = [("add", Ellipsoid(cc, (2.15, 2.2, 1.65), Rc), 0.0)]
    cf = Field(cc - 3.0, cc + 3.0, h)
    cf.apply_ops(cap)
    X, Y, Z = cf.grid()
    up = Rc @ np.array([0, 0, 1.0])
    plane = (X - cc[0]) * up[0] + (Y - cc[1]) * up[1] + (Z - cc[2]) * up[2] - 0.35 - 0.25 * nB(X, Y, np.zeros_like(Z[:, :, :1]))
    hollow = Ellipsoid(cc + up * 0.65, fp((1.35, 1.4, 1.2), (1.15, 1.2, 1.1)), Rc)
    cf.d = np.maximum(np.maximum(cf.d, plane), -hollow(X, Y, Z)).astype(np.float32)
    gops.append(("add", Func(lambda X, Y, Z: _sample(cf, X, Y, Z), cf.lo + h, cf.lo + h * (cf.n - 2)), 0.12))
    for x, y, q in ((9.6, -1.4, 0.7), (-10.0, -1.2, 0.8), (-9.2, 0.0, 0.5), (4.6, 9.2, 0.75), (3.6, 9.9, 0.5), (8.6, -5.8, 0.5), (0.4, 2.2, 0.6)):
        gops.append(("add", Displace(Ellipsoid((x, y, H + 0.15), (q, q * 0.8, q * 0.75), rot_matrix(0, 0, 50 * x)), lambda X, Y, Z: 0.15 * nA(2 * X, 2 * Y, 2 * Z), 0.2), 0.12))
    f.apply_ops(gops)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    low = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2), f.d.shape)  # nothing overhangs the bevel at floor level
    f.d = np.where(np.broadcast_to(Z, f.d.shape) < H + 0.35, np.maximum(f.d, low), f.d).astype(np.float32)
    tp = f.surface_point(L(2.4, 0, 0), (0, 0, 1.0), t_max=7.0)
    HEAD_TOP = float(tp[2] - H)
    base, _ = textured_base(D, "rocky", seed=seed)
    return max((base + f.to_manifold()).decompose(), key=lambda q: q.volume())


def measure_height(m):
    """Top of the brain above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/intellect_devourer.py",
#  "items": [
#   {"id": "detail:intellect_devourer", "name": "Intellect Devourer", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/intellect_devourer.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark"],
#     "features": ["cave base", "exposed brain", "four clawed legs", "opened skull", "stalagmites"],
#     "pose": ["stalking, one forepaw hooked over an opened skull"],
#     "race": ["intellect devourer"],
#     "role": ["body thief"],
#     "weapons": ["claws"]}}
#  ]}
# ///
