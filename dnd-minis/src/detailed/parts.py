"""Reusable detailed parts: arming sword, skull, bones."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Local, frame, rot_matrix


def sword_ops(tip, direction, blade_len=11.0, spin=0.0):
    """Arming sword from its blade tip along direction (toward the pommel).
    Blade with a fuller on both faces, cross-guard with knobbed ends, wrapped grip, wheel pommel."""
    u, v, w = frame(direction)
    R = np.stack([u, v, w], 1) @ rot_matrix(0, 0, spin)
    L = Local(tip, R)
    T = max(0.5, config.min_feature() / 2 + 0.2)  # half thickness of the blade
    ops = []
    ops.append(("add", L.box((0, 0, blade_len / 2), (0.95, T, blade_len / 2), 0.25), 0.0))
    ops.append(("add", L.cone((0, 0, 0.0), (0, 0, 1.2), 0.3, 0.9), 0.3))  # rounded point
    for s in (-1, 1):  # fuller grooves
        ops.append(("sub", L.cone((0, s * (T + 0.13), 1.6), (0, s * (T + 0.13), blade_len - 0.6), 0.25), 0.05))
    g = blade_len
    ops.append(("add", L.box((0, 0, g + 0.35), (2.5, 0.42, 0.35), 0.15), 0.1))
    for s in (-1, 1):
        ops.append(("add", L.sphere((s * 2.55, 0, g + 0.45), 0.5), 0.15))
    grip0, grip1 = g + 0.7, g + 3.7
    rg = config.r_haft(0.45)
    ops.append(("add", L.cone((0, 0, grip0), (0, 0, grip1), rg, rg * 0.95), 0.0))
    n = 90  # leather wrap: continuous helical cord, 0.15-0.2 mm relief
    for i in range(n):
        t = i / (n - 1)
        a = t * 2 * math.pi * 6.0
        ops.append(("add", L.sphere((rg * math.cos(a), rg * math.sin(a), grip0 + 0.15 + t * 2.7), 0.19), 0.06))
    ops.append(("add", L.ell((0, 0, grip1 + 0.75), (0.95, 0.55, 0.95)), 0.2))
    for s in (-1, 1):
        ops.append(("add", L.sphere((0, s * 0.45, grip1 + 0.75), 0.4), 0.1))
    return ops


def skull_ops(c, yaw=0.0, pitch=0.0, roll=0.0, scale=1.0, jaw=False, decay_seed=None):
    """Human skull facing local -Y; c is the cranium center."""
    s = scale
    L = Local(c, rot_matrix(pitch, roll, yaw), s)
    rf = config.r_feature
    ops = [
        ("add", L.ell((0, 0.2, 0.0), (1.95, 2.3, 2.0)), 0.0),
        ("add", L.ell((0, -1.55, -1.05), (1.35, 1.0, 1.25)), 0.55),  # face / maxilla
        ("add", L.ell((0, -1.9, 0.25), (1.6, 0.6, 0.55)), 0.35),  # brow ridge
    ]
    for sx in (-1, 1):
        ops.append(("add", L.ell((sx * 1.35, -1.25, -0.65), (0.6, 0.75, 0.42)), 0.3))  # cheekbones
        ops.append(("add", L.ell((sx * 1.85, 0.2, -0.9), (0.35, 0.7, 0.6)), 0.3))  # temporal / ear
    for sx in (-1, 1):
        ops.append(("sub", L.sphere((sx * 0.72, -2.15, -0.3), 0.62), 0.12))  # orbits
        ops.append(("sub", L.sphere((sx * 1.0, 0.6, -1.95), 0.45), 0.2))
    ops.append(("sub", L.cone((0, -2.55, -0.7), (0, -2.55, -1.35), 0.12, 0.32), 0.08))  # nasal cavity
    for i in range(8):  # upper teeth
        a = math.radians(-58 + i * (116 / 7))
        ops.append(("add", L.ell((0.95 * math.sin(a), -1.55 - 0.9 * math.cos(a), -2.05),
                                 (rf(0.2) / s, rf(0.2) / s, rf(0.32) / s)), 0.04))
    if jaw:
        ops.append(("add", L.ell((0, -1.3, -2.6), (1.25, 1.0, 0.45)), 0.2))
    if decay_seed is not None:  # dissolved pits
        rng = np.random.default_rng(decay_seed)
        for _ in range(7):
            th, ph = rng.uniform(0, 2 * math.pi), rng.uniform(-0.2, 1.2)
            q = np.array([2.0 * math.cos(th) * math.cos(ph), 0.3 + 2.3 * math.sin(th) * math.cos(ph), 2.0 * math.sin(ph)])
            if q[1] < -0.8:
                continue
            ops.append(("sub", L.sphere(q * 1.02, rng.uniform(0.35, 0.6)), 0.15))
    return ops


def bone_ops(a, b, r=0.45, knob=0.85):
    """Long bone with double-knob ends."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = (b - a) / np.linalg.norm(b - a)
    u, _, _ = frame(d)
    r = config.r_haft(r)
    ops = [("add", Cone(a, b, r, r * 0.9), 0.0)]
    for end, sgn in ((a, 1), (b, -1)):
        for s in (-1, 1):
            ops.append(("add", Cone(end + d * sgn * 0.4, end + u * s * knob * 0.55, knob * 0.62), 0.3))
    return ops


def rib_ops(c, R, radius, a0, a1, r=0.35, n=10):
    """Curved rib: an arc in the local XY plane of frame R around center c."""
    L = Local(c, R)
    r = config.r_feature(r)
    pts = [L.p((radius * math.cos(t), radius * math.sin(t), 0.0)) for t in np.linspace(a0, a1, n)]
    return [("add", Cone(pts[i], pts[i + 1], r * (1 - 0.25 * i / n), r * (1 - 0.25 * (i + 1) / n)), 0.05)
            for i in range(n - 1)]


def bezier_tube_ops(p0, p1, p2, r0, r1, n=12, k=0.05):
    """Tapered tube along a quadratic Bezier curve."""
    p0, p1, p2 = (np.asarray(p, float) for p in (p0, p1, p2))
    ts = np.linspace(0, 1, n)
    pts = [(1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t * t * p2 for t in ts]
    rs = [r0 + (r1 - r0) * t for t in ts]
    return [("add", Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), k) for i in range(n - 1)]
