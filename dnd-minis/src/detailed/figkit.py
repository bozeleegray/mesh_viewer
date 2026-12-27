"""Shared parts of the Miner, the Goblin Minion and the Vulture: gripping hand, feather, ground relief and the final
cut to the base."""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Cone, Ellipsoid, Func
from detailed.canine import _n
from detailed.loft import Loft, cord, no_specks


def V(*p):
    return np.array(p, float)


def basis(w, hint=(0, 0, 1)):
    """Rotation whose third column is w and whose second column lies as close to hint as possible."""
    w = _n(w)
    v = V(*hint) - w * float(np.dot(hint, w))
    v = _n(v) if np.linalg.norm(v) > 1e-3 else _n(np.cross(w, (1.0, 0.2, 0)))
    return np.stack([np.cross(v, w), v, w], 1)


def grip(f, c, axis, back, rh, s, thumb=1, turn=1, nails=0.0):
    """Fist round a bar of radius rh through c. back: from the bar to the back of the hand; turn: side the fingers
    come round from; thumb: end of the bar the thumb is on; nails > 0 adds claws of that length. Returns the wrist."""
    M = basis(axis, back)
    u, v, w = M[:, 0] * turn, M[:, 1], M[:, 2]
    r, fr = rh + 0.5 * s, 0.62 * s
    pt = lambda a, z, q=r: c + (v * math.cos(math.radians(a)) + u * math.sin(math.radians(a))) * q + w * z  # noqa: E731
    f.add(Ellipsoid(c + v * (rh + 0.75 * s), V(1.35 * s, 0.95 * s, 2.0 * s), M), k=0.3)
    for i in range(4):
        z = (i - 1.5) * 1.02 * s
        q = fr * (1.0 if i in (1, 2) else 0.93)
        f.add(cord([pt(a, z, r + (0.18 * s if a == 50 else 0)) for a in (15, 50, 110, 170, 225)], [q * 1.05, q * 1.08, q, q, q * 0.95]), k=0.08)
        if nails:
            f.add(Cone(pt(225, z), pt(262, z, r + 0.1 * s), q * 0.8, config.fdm_pick(0.2, 0.46)), k=0.05)
    zt = thumb * 1.75 * s
    f.add(cord([pt(-20, zt * 0.6, r + 0.2 * s), pt(-75, zt * 0.95), pt(-135, zt * 0.85), pt(-180, zt * 0.7, r + 0.35 * s)], [0.8 * s, 0.75 * s, 0.68 * s, 0.6 * s]), k=0.12)
    return c + v * (rh + 1.0 * s)


def feather(p0, p1, w, side, th, sag=0.0, nrm=None, tip=0.55, n=10):
    """Flat vane from p0 to p1, half width w across `side`, half thickness th, bowed by sag along nrm."""
    rows = []
    for t in np.linspace(0, 1, 7):
        p = p0 + (p1 - p0) * t + (0 if nrm is None else np.asarray(nrm, float) * sag * 4 * t * (1 - t))
        q = w * (0.6 + 0.4 * min(1, t / 0.3)) * (1 if t < 0.75 else 1 - (1 - tip) * ((t - 0.75) / 0.25) ** 2)
        rows.append((*p, th * (1 - 0.15 * t), max(q, th), max(q, th)))
    return Loft(rows, side, n=n, blade=True)


def ground(f, R_top, height, hi=2.0):
    """Relief over the whole base top: height(X, Y) in mm, faded out at the bevel."""
    def fn(X, Y, Z):
        X, Y = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
        fade = np.clip((R_top - 0.2 - np.hypot(X, Y)) / 0.8, 0, 1)
        return (Z - (height(X, Y) * fade - 0.12)) * 0.8
    f.add(Func(fn, (-R_top, -R_top, -0.6), (R_top, R_top, hi)), k=0.0)


def finish(f, diam, info):
    """Cut the field to the base, mesh it and set it on the bevelled base disc."""
    R_b, H, R_top = base_dims(diam)
    X, Y, Z = f.grid()
    f.d -= config.fdm_pick(0.02, 0.08)
    rad = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, -0.55 - Z)
    f.d = np.maximum(f.d, np.where(Z < 0.4, rad - (R_top - 0.15), rad - (R_b - 0.15))).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    info["voids"] = f.fill_voids()
    m = bevel_base(diam) + f.to_manifold().translate((0, 0, H))
    parts = sorted(m.decompose(), key=lambda q: -q.volume())
    info["dropped"] = [(round(q.volume(), 3), [round(c, 1) for c in q.bounding_box()]) for q in parts[1:]]
    print(info)
    if parts[1:] and parts[1].volume() > 0.1 and config.QUALITY == "print":
        raise RuntimeError("detached piece")
    return no_specks(parts[0].simplify(config.vox(0.004)))
