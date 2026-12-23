"""Hair that follows the body: fine grooves running along a swept body's spine instead of across
world axes (the old `sin(a*X + b*Z)` streaks drew horizontal contour rings round any body that was
not aligned with those axes).

For every voxel in the surface band, the nearest spine sample gives a local frame (t along the
spine, x to the side, z up). The groove phase is the arc length round the spine (angle times
radius) divided by the pitch, so grooves keep a constant spacing on thick and thin parts and run
lengthwise along the body, down the legs and along the tail. The angle is measured from the top of
the back, so the seam of the angle (+/- 180 degrees) lies along the middle of the belly, out of
sight. A slant term tilts the grooves backward and down over the flanks, as hair lies, and noise
breaks them into clumps of varying length.

Several polylines can be passed at once (body spine, legs, tail) by concatenating their samples;
`up` then gives each sample its own reference direction (for a near-vertical leg, the direction
the leg faces), so the frame stays defined where the tangent is vertical and the seam of the
angle lies at the back of the leg.

Used by the Giant Weasel, Giant Badger and Giant Lizard (scales) realism passes, and by the
Giant Goat, Panther and Jackal passes (body plus legs).
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit.sdf import Noise3


def _frames(tang, up=None):
    t = tang / np.linalg.norm(tang, axis=1, keepdims=True)
    up = np.array([0.0, 0.0, 1.0]) if up is None else np.asarray(up, float)
    x = np.cross(t, up)
    x /= np.maximum(np.linalg.norm(x, axis=1, keepdims=True), 1e-9)
    z = np.cross(x, t)
    return t, x, z


def spine_coords(f, pts, tang, band_w, up=None):
    """(band mask, nearest spine index, arc-around coordinate, along coordinate, angle, radius) for
    the surface band of field f."""
    X, Y, Z = f.grid()
    band = np.abs(f.d) < band_w
    P = np.stack([np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Z)], 1)
    s = np.concatenate([[0.0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    _, j = cKDTree(pts).query(P)
    t, x, z = _frames(np.asarray(tang, float), up)
    v = P - pts[j]
    va = np.einsum("ij,ij->i", v, t[j])
    vx = np.einsum("ij,ij->i", v, x[j])
    vz = np.einsum("ij,ij->i", v, z[j])
    ang = np.arctan2(vx, vz)  # 0 on the spine top, +/- pi along the belly
    r = np.hypot(vx, vz)
    return band, j, P, ang * r, s[j] + va, ang, r


def spine_hair(f, pts, tang, pitch, amp, seed, band_w=0.6, slant=0.35, clump=1.0, weight=None, up=None):
    """Lengthwise hair grooves round a swept body. weight(j, ang) -> per-voxel amplitude factor;
    up: optional per-sample reference directions (see the module docstring)."""
    band, j, P, arc, along, ang, r = spine_coords(f, pts, tang, band_w, up)
    n1, n2 = Noise3(1.1 * clump, seed), Noise3(0.35, seed + 1)
    # slant: grooves lean back and down over the flanks (|ang| grows away from the spine top)
    phase = 2 * math.pi * (arc + slant * along * np.sin(np.abs(ang))) / pitch
    phase = phase + 2.2 * n1(P[:, 0], P[:, 1], P[:, 2])
    groove = np.sin(phase)
    # clumps: amplitude broken up so locks start and stop instead of running as endless ridges
    a = amp * (0.55 + 0.45 * np.clip(n2(P[:, 0], P[:, 1], P[:, 2]) * 1.6 + 0.3, 0, 1))
    if weight is not None:
        a = a * weight(j, ang)
    f.d[band] = (f.d[band] + a * groove).astype(np.float32)
    return band


def spine_noise(f, amp, cell, seed, band_w=0.6):
    """Soft lumpy noise over the band (FDM-safe broad relief)."""
    X, Y, Z = f.grid()
    band = np.abs(f.d) < band_w
    n = Noise3(cell, seed)
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Z))
    f.d[band] = (f.d[band] + amp * n(Xb, Yb, Zb)).astype(np.float32)


def chain_samples(chains, step=0.2):
    """Sample joint chains (lists of points, each with an up hint) into (pts, tang, up) arrays for
    spine_hair. chains: [(joints, up_hint), ...]; the hint is a 3-vector, e.g. the way the leg
    faces, so a vertical segment still has a defined frame."""
    P, T, U = [], [], []
    for joints, uh in chains:
        J = [np.asarray(q, float) for q in joints]
        for a, b in zip(J[:-1], J[1:]):
            d = b - a
            n = max(2, int(np.linalg.norm(d) / step))
            for t in np.linspace(0, 1, n, endpoint=False):
                P.append(a + d * t)
                T.append(d)
                U.append(uh)
        P.append(J[-1])
        T.append(J[-1] - J[-2])
        U.append(uh)
    return np.asarray(P), np.asarray(T), np.asarray(U, float)
