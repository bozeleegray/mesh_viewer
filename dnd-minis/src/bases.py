"""Textured miniature bases (SDF built, meshed with sdf.mesh). catalog.py engraves the name (detailkit/engrave.py)."""
import numpy as np

import quality
import sdf
from minilib import BASES

TEXTURES = (None, "plain", "cobble", "flagstone", "rocky", "grass", "cave")


def _rng_spots(name, D, n, rt, lo, hi, rng):
    out = []
    for _ in range(n):
        a = rng.uniform(0, 2 * np.pi)
        r = rng.uniform(lo, hi) * rt
        out.append((r * np.cos(a), r * np.sin(a)))
    return out


def make_base(size="M", texture=None, name=None):
    """name only seeds the scatter of stones and grass."""
    D = BASES[size] if isinstance(size, str) else float(size)
    h = 3.0 if D <= 25 else 3.5
    rt = D / 2 - 1.3
    body = sdf.revolve([(0, 0), (D / 2, 0), (D / 2, 0.45), (D / 2 - 0.9, h), (0, h)])

    def fade(P):
        r = np.sqrt(P[:, 0] ** 2 + P[:, 1] ** 2)
        return np.clip((rt - r) / 0.8, 0, 1)

    def top(P):  # texture only on the top face (spec gate, applied to every texture)
        return P[:, 2] > h - 0.6

    rng = np.random.default_rng(len(str(name)) + int(D))
    extras = []
    fn, amp = None, 0.5
    if texture == "cobble":
        amp = 0.4

        def fn(P):
            F1, F2, _ = sdf.cells(P * np.array([0.5, 0.5, 0.0]) + np.array([0, 0, 0.5]))
            return fade(P) * 0.35 * np.clip((F2 - F1) * 2.0, 0, 1) * top(P)
    elif texture == "flagstone":
        amp = 0.4

        def fn(P):
            F1, F2, _ = sdf.cells(P * np.array([1 / 4.5, 1 / 4.5, 0.0]) + np.array([0, 0, 0.5]))
            stones = (np.clip((F2 - F1) * 4.0, 0, 1) > 0.25) * 0.3
            return fade(P) * (stones + 0.05 * sdf.fbm(P * 1.5)) * top(P)
    elif texture == "rocky":
        def fn(P):
            return fade(P) * (0.35 * sdf.fbm(P * 0.9, 4) - 0.05) * top(P)
        for (x, y) in _rng_spots(name, D, 3, rt, 0.45, 0.8, rng):
            radii = (rng.uniform(1.2, 2.0), rng.uniform(1.0, 1.6), rng.uniform(0.6, 0.9))
            e = sdf.ellipsoid((x, y, h), radii)
            extras.append(sdf.displace(e, lambda P: 0.15 * sdf.fbm(P * 2.5), 0.15))
    elif texture == "grass":
        def fn(P):
            return fade(P) * 0.2 * sdf.fbm(P * 1.2) * top(P)
        r0, r1 = (0.5, 0.3) if quality.Q["fdm"] else (0.32, 0.12)
        for (cx, cy) in _rng_spots(name, D, 9, rt, 0.0, 0.85, rng):
            blades = []
            for _ in range(5):
                dx, dy = rng.uniform(-0.3, 0.3, 2)
                lx, ly = rng.uniform(-0.7, 0.7, 2)
                tz = h + 1.6 + 0.6 * rng.random()
                blades.append(sdf.round_cone((cx + dx, cy + dy, h - 0.1),
                                             (cx + dx + lx, cy + dy + ly, tz), r0, r1))
            extras.append(sdf.union(*blades))
    elif texture == "cave":
        def fn(P):
            return fade(P) * (0.4 * (1 - np.abs(2 * sdf.fbm(P * 0.8, 4) - 1)) - 0.1) * top(P)
        for (x, y) in _rng_spots(name, D, 4, rt, 0.2, 0.8, rng):
            extras.append(sdf.round_cone((x, y, h - 0.2), (x, y, h + 1.2), 0.7, 0.25))

    node = body
    if fn is not None:
        node = sdf.displace(node, fn, amp)
    if extras:
        node = sdf.union(node, *extras, k=0.3)
    v0 = quality.voxel(size if isinstance(size, str) else None)
    for k in (1.0, 1.013, 0.987, 1.029, 0.971, 1.047):  # marching cubes is occasionally non-manifold
        m = sdf.mesh(node, v0 * k)
        if not m.is_empty() and m.status().name == "NoError":
            break
    return m, h
