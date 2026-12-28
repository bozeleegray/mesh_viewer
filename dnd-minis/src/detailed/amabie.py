"""Amabie, Medium, 25 mm base: the sea spirit of Japanese folklore that rose glowing from the sea off Higo in 1846,
foretold six years of good harvests and an epidemic, and told people to draw its picture and show it to the sick.

Detail pass, sculpted from scratch:
- Pose: risen on its three tails on a wet rock, beak open in mid-prophecy, while a great wave breaks behind its left shoulder.
- Head: diamond eyes in raised lids, an open hooked beak with nostrils and a tongue, webbed ear fins, and combed hair
  parted in the middle.
- Hair: a thick mantle of separate, grooved locks that reaches the ground, blown away from the wave.
- Body: overlapping fish scales, tips toward the tails, that shrink along each tail; every tail ends in a webbed, rayed fan.
- Base: a swell with foam, limpets on the rock, and the woodblock news sheet of 1846 washed up in front, with the
  Amabie's own picture and two columns of writing on it.
In FDM the scales and locks are fewer and larger, the fins are thicker, and the foam is coarser.

Folklore creature (no SRD statistics). As in the 1846 print it has no arms.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.spatial import cKDTree

from detailkit import rustmodel
from detailkit.sdf import FAR, Prim
from detailed.gray_ooze import _curve

META = {"name": "Amabie", "diam": 25.0, "size": "M", "height": 20.8, "color": (150, 176, 170)}
TAGS = {"category": "monster", "race": "amabie", "creature_type": "fey", "role": "prophet",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["bird beak", "diamond eyes", "long hair", "scales", "three tails"],
        "pose": "risen on three tails on a sea rock before a breaking wave"}
INFO = {}


class Skin(Prim):
    """Elliptic tube along a curve with relief(a, s): a = angle round the tube (0 toward `front`), s = arc length.
    rx is the half width across `front`, ry the half depth along it."""

    def __init__(self, pts, rx, ry, front, relief=None, amp=0.3):
        C = _curve(pts, 24)
        L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))]
        self.s = np.linspace(0, L[-1], max(60, int(L[-1] / 0.03)))
        self.Q = np.stack([np.interp(self.s, L, C[:, k]) for k in range(3)], 1)
        u = self.s / L[-1]
        self.rx = PchipInterpolator(np.linspace(0, 1, len(rx)), rx)(u)
        self.ry = PchipInterpolator(np.linspace(0, 1, len(ry)), ry)(u)
        T = np.gradient(self.Q, axis=0)
        self.T = T / np.linalg.norm(T, axis=1, keepdims=True)
        F = np.asarray(front, float) - self.T * (self.T @ np.asarray(front, float))[:, None]
        self.F = F / np.linalg.norm(F, axis=1, keepdims=True)
        self.S = np.cross(self.T, self.F)
        self.relief, self.amp = relief, amp
        self.tree = cKDTree(self.Q)

    def bbox(self):
        r = np.maximum(self.rx, self.ry)[:, None] + self.amp
        return (self.Q - r).min(0), (self.Q + r).max(0)

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        dist, i = self.tree.query(P, distance_upper_bound=float(max(self.rx.max(), self.ry.max())) + 1.6, workers=-1)
        out = np.full(len(P), FAR)
        ok = np.isfinite(dist)
        i, o = i[ok], P[ok] - self.Q[i[ok]]
        a = np.arctan2((o * self.S[i]).sum(1), (o * self.F[i]).sum(1))
        r = 1 / np.sqrt((np.sin(a) / self.rx[i]) ** 2 + (np.cos(a) / self.ry[i]) ** 2)
        if self.relief is not None:
            r = r + self.relief(a, self.s[i])
        out[ok] = (dist[ok] - r) * 0.85
        return out.reshape(X.shape)


def build():
    return rustmodel.build("amabie", INFO)  # dnd-models/src/models/amabie.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/amabie.py",
#  "items": [
#   {"id": "detail:amabie", "name": "Amabie", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.8, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["coast", "water"],
#     "features": ["bird beak", "diamond eyes", "long hair", "scales", "three tails"],
#     "origin": ["japanese"],
#     "pose": ["risen on three tails on a sea rock before a breaking wave"],
#     "race": ["amabie"],
#     "role": ["prophet"]}}
#  ]}
# ///
