"""Elemental features for the genasi and the Lorwyn elemental kin (#1320)."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.biped import lerp, tube
from detailed.canine import _n
from detailed.goblin import texture
from detailed.wizard_mentor import Crystal


def flame_crown(f, hero, P, n=11, height=2.6, seed=0, spread=1.0):
    """Hair of flame: twisting, tapering tongues rising from the scalp, tallest at the crown."""
    hs, Rh = hero.hs, hero.Rh
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    for i in range(n):
        a = -math.pi * 0.85 + 1.7 * math.pi * i / (n - 1)
        e = 0.55 + 0.35 * rng.random()
        loc = np.array([1.7 * math.sin(a) * math.cos(e) * spread, 0.3 + 1.9 * math.cos(a) * math.cos(e) * 0.7, 0.4 + 1.9 * math.sin(e)])
        root = P(loc)
        hgt = height * (0.6 + 0.4 * math.cos(a * 0.5)) * (0.8 + 0.4 * rng.random())
        up = Rh @ _n(np.array([math.sin(a) * 0.25, 0.25 + 0.2 * math.cos(a), 1.0]))
        sw = Rh @ np.array([math.cos(a), -math.sin(a), 0]) * 0.35
        pts = [root - up * 0.3 * hs, root + up * hgt * 0.35 * hs + sw * hs * 0.3, root + up * hgt * 0.7 * hs - sw * hs * 0.2,
               root + up * hgt * hs + sw * hs * 0.25]
        tube(f, pts, [0.55 * hs, 0.42 * hs, max(rf(0.24 * hs), 0.32), max(rf(0.1), 0.3)], k=0.15)


def crack_texture(f, hero, where, seed, amp=0.08, cell=0.5):
    if not config.FDM:
        texture(f, where, amp, cell, seed, band=0.3)


def head_zone(hero, r=3.2):
    C, Rh, hs = hero.J["head"], hero.Rh, hero.hs

    def where(X):
        ql = (X - C) @ Rh / hs
        return np.linalg.norm(ql - np.array([0, 0.2, 0.1]), axis=1) < r
    return where


def crystal_cluster(f, c, up, s=1.0, n=4, seed=0):
    rng = np.random.default_rng(seed)
    for j in range(n):
        d = _n(np.asarray(up, float) + rng.normal(0, 0.35, 3))
        L = (0.8 + 0.7 * rng.random()) * s
        f.add(Crystal(np.asarray(c, float) + d * 0.2 * s, d, max(0.42 * s, 0.4), L * 0.7, L, alpha=35, spin=rng.uniform(0, 60)), k=0.04)
