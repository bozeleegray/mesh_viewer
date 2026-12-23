"""Bevelled round bases with textured tops (flagstone, rocky cave floor, cobblestone, earth)."""
import numpy as np
from manifold3d import CrossSection, Manifold
from scipy.spatial import cKDTree

from . import config
from .sdf import Field, Noise2

BEVEL = 0.9  # 45-degree top bevel width (mm)


def base_dims(diam):
    R = diam / 2.0
    H = 3.2 if diam <= 30 else 3.6
    return R, H, R - BEVEL


def bevel_base(diam):
    """Round base, Z from 0 to H, with a 45-degree top bevel and a 0.3 mm bottom chamfer."""
    R, H, R_top = base_dims(diam)
    prof = [(0.0, 0.0), (R - 0.3, 0.0), (R, 0.3), (R, H - BEVEL), (R_top, H), (0.0, H)]
    cs = CrossSection([[(float(r), float(z)) for r, z in prof]])
    return Manifold.revolve(cs, config.seg(256 if diam > 30 else 192))


def _voronoi_height(X, Y, spacing, seed, joint=0.55, relief=0.38):
    rng = np.random.default_rng(seed)
    lim = 40.0
    g = np.arange(-lim, lim + spacing, spacing)
    pts = np.array([(x, y) for x in g for y in g]) + rng.uniform(-0.35, 0.35, (len(g) ** 2, 2)) * spacing
    tree = cKDTree(pts)
    XX, YY = np.broadcast_arrays(X, Y)
    q = np.stack([XX.ravel(), YY.ravel()], 1)
    d, i = tree.query(q, k=2)
    gap = (d[:, 1] - d[:, 0]).reshape(XX.shape)
    cell = i[:, 0].reshape(XX.shape)
    tilt = rng.uniform(-0.03, 0.03, (len(pts), 2))
    off = rng.uniform(-0.06, 0.06, len(pts))
    cx, cy = pts[cell, 0], pts[cell, 1]
    plane = off[cell] + tilt[cell, 0] * (XX - cx) + tilt[cell, 1] * (YY - cy)
    edge = np.clip((gap - joint * 0.4) / joint, 0.0, 1.0)
    edge = edge * edge * (3 - 2 * edge)
    return relief * edge + plane * edge


def heightfield(style, X, Y, seed):
    if style == "flagstone":
        h = _voronoi_height(X, Y, 6.0, seed)
        h += 0.05 * Noise2(0.8, seed + 1)(X, Y) + 0.04 * Noise2(2.5, seed + 2)(X, Y)
    elif style == "cobblestone":
        h = _voronoi_height(X, Y, 3.2, seed, joint=0.7, relief=0.4)
        h += 0.04 * Noise2(0.6, seed + 1)(X, Y)
    elif style == "rocky":
        h = 0.22 + 0.16 * Noise2(4.0, seed)(X, Y) + 0.08 * Noise2(1.6, seed + 1)(X, Y) \
            + 0.04 * Noise2(0.5, seed + 2)(X, Y)
        crack = np.abs(Noise2(5.0, seed + 3)(X, Y))
        h -= 0.18 * np.clip(1.0 - crack / 0.06, 0.0, 1.0)
    elif style == "earth":  # packed forest floor: soft undulation, scattered pebbles, root grooves
        h = 0.2 + 0.12 * Noise2(2.4, seed)(X, Y) + 0.05 * Noise2(0.7, seed + 1)(X, Y)
        peb = _voronoi_height(X, Y, 1.7, seed + 4, joint=0.8, relief=0.28)
        keep = np.clip((Noise2(3.2, seed + 5)(X, Y) - 0.15) / 0.2, 0.0, 1.0)
        h += peb * keep
        root = np.abs(Noise2(6.0, seed + 6)(X, Y))
        h += 0.18 * np.clip(1.0 - root / 0.05, 0.0, 1.0)
    else:
        raise ValueError(style)
    return h


def textured_top(diam, style, seed=1):
    """Relief layer for the top face; it dips below the top plane at the bevel edge."""
    R, H, R_top = base_dims(diam)
    h = config.vox(0.14)
    rp = R_top - 0.15
    f = Field((-rp - 0.3, -rp - 0.3, H - 0.6), (rp + 0.3, rp + 0.3, H + 0.8), h)
    X, Y, Z = f.grid()
    hf = heightfield(style, X[:, :, :1], Y[:, :, :1], seed)
    r = np.sqrt(X ** 2 + Y ** 2)
    fade = np.clip((rp - r) / 0.9, 0.0, 1.0)
    top = H - 0.15 + (hf + 0.15) * fade
    d = np.maximum(np.maximum(Z - top, (H - 0.5) - Z), r - rp)
    f.d = d.astype(np.float32)
    return f.to_manifold()


def textured_base(diam, style, seed=1):
    R, H, _ = base_dims(diam)
    return bevel_base(diam) + textured_top(diam, style, seed), H
