"""Mušḫuššu, Large, 50 mm base: the scaly dragon of Mesopotamian myth, beast of Marduk, which strides
along the walls of the Ishtar Gate of Babylon: a slim scaly body, the forelegs of a lion, hind legs like
the talons of an eagle, a long neck and tail, a horned viper's head with a snake's tongue and a curled
crest. It paces down the processional way as on the gate, neck upright, tail carried high, the left
foreleg leading, past a broken stretch of the glazed wall it belongs to.

Detail pass (modelled from scratch; it was a low dragon with the Young Dragon's head and spines):
- Body, neck and tail: one swept form (`Swept`) with a deep chest and a tucked belly, in lapped scales that
  follow the body and shrink with it (`lap_scales`), and broad belly scutes from throat to groin.
- Head: long flat viper's skull, slightly gaping, with almond eyes under a brow, two straight ringed horns,
  a forked tongue, and spiral curls behind the horns and down the nape.
- Forelegs: a lion's, heavy at the shoulder and forearm, short-furred, on broad paws with claws.
- Hind legs: an eagle's, scaled thigh with a fringe of feathers, bare scuted shank, hooked talons.
- Base: the paved processional way; a ruined wall of glazed brick with a rosette frieze and the spade of
  Marduk in relief, fallen bricks, and one of Nebuchadnezzar's square bricks stamped with cuneiform.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

from scipy.spatial import cKDTree
import numpy as np

from detailed.canine import _smoothstep
from detailed.loft import curve
from detailkit import rustmodel
from detailkit.sdf import Prim

META = {"name": "Mušḫuššu", "diam": 50.0, "size": "L", "height": 32.0, "color": (70, 98, 140)}
TAGS = {"category": "monster", "race": "mushhushshu", "creature_type": "dragon", "role": "guardian",
        "weapons": ["bite", "claws", "talons"], "gear": ["glazed brick wall", "stamped brick"], "armor": "scale",
        "features": ["horns", "forked tongue", "curled crest", "lion forelegs", "eagle hind legs", "long neck",
                     "raised tail"],
        "pose": "striding, neck and tail raised"}
INFO = {}


def build():
    return rustmodel.build("mushhushshu", INFO)  # dnd-models/src/models/mushhushshu.rs


# used by other figures
class Swept(Prim):
    """Tube with an egg-shaped section along a spline (rows as BODY). coords() gives each point the
    conformal coordinates (length / radius, angle from the back) in which equal scales stay in proportion."""

    def __init__(self, rows, dorsal=None):
        n = int(np.linalg.norm(np.diff(np.asarray(rows)[:, :3], axis=0), axis=1).sum() / 0.08) + 2
        q = curve(rows, n)
        self.c, self.r = q[:, :3], q[:, 3:]
        T = np.gradient(self.c, axis=0)
        self.T = T / np.linalg.norm(T, axis=1)[:, None]
        U = np.cross((1.0, 0, 0), self.T) if dorsal is None else np.broadcast_to(np.asarray(dorsal, float), T.shape)
        U = U - (U * self.T).sum(1)[:, None] * self.T
        self.U = U / np.linalg.norm(U, axis=1)[:, None]
        self.S = np.cross(self.T, self.U)
        ds = np.r_[0.0, np.linalg.norm(np.diff(self.c, axis=0), axis=1)]
        self.s = np.cumsum(ds)
        self.t = np.cumsum(ds / self.r.mean(1))
        self.tree = cKDTree(self.c)

    def bbox(self):
        m = self.r.max(1)[:, None]
        return (self.c - m).min(0), (self.c + m).max(0)

    def coords(self, P):
        """(distance, sample index, angle from the back in -pi..pi) of points P."""
        _, j = self.tree.query(P, workers=-1)
        v = P - self.c[j]
        a, u, q = ((v * A[j]).sum(1) for A in (self.S, self.U, self.T))
        ra, rb = self.r[j, 0], np.where(u > 0, self.r[j, 1], self.r[j, 2])
        rc = 0.8 * np.minimum(ra, rb)
        k0 = np.sqrt((a / ra) ** 2 + (u / rb) ** 2 + (q / rc) ** 2)
        k1 = np.sqrt((a / ra ** 2) ** 2 + (u / rb ** 2) ** 2 + (q / rc ** 2) ** 2) + 1e-6
        return np.where(k0 < 0.25, -0.75 * np.minimum(ra, rb), k0 * (k0 - 1) / k1), j, np.arctan2(a, u)

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        P = np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)
        return self.coords(P)[0].reshape(X.shape)


def scale_height(t, th, n_round, belly):
    """Relief 0..1 of overlapping round-ended scales, n_round to the circumference, tips toward +t; `belly`
    (0..1) fades to broad scutes across the underside."""
    dth = 2 * math.pi / n_round
    dt = dth * 0.72
    k0 = np.floor(t / dt)
    h = np.zeros_like(t)
    done = np.zeros(t.shape, bool)
    for back in (2, 1, 0):  # the scale rooted nearest the head lies on top
        k = k0 - back
        x = (t - k * dt) / (2.35 * dt)
        off = 0.5 * np.mod(k, 2)
        y = (th / dth - off) - np.round(th / dth - off)
        inside = (np.abs(y) / 0.56) ** 2.4 + np.clip((x - 0.35) / 0.65, 0, None) ** 2 < 1
        m = inside & ~done
        h[m] = (0.2 + 0.8 * x[m]) * (1 - 0.35 * (y[m] / 0.5) ** 2)
        done |= m
    p = np.mod(t / (dt * 1.5) + 0.25 * np.cos(th), 1.0)
    plate = np.clip(p / 0.8, 0, 1) * (1 - _smoothstep(0.84, 1.0, p))
    return h * (1 - belly) + plate * belly


def measure_height(m):
    """Crown of the skull above the base top (horns excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mushhushshu.py",
#  "items": [
#   {"id": "detail:mushhushshu", "name": "Mušḫuššu", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/mushhushshu.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["dragon"],
#     "environment": ["temple", "urban"],
#     "features": ["curled crest", "eagle hind legs", "forked tongue", "horns", "lion forelegs", "long neck", "raised tail"],
#     "gear": ["glazed brick wall", "stamped brick"],
#     "origin": ["mesopotamian"],
#     "pose": ["striding, neck and tail raised"],
#     "race": ["mushhushshu"],
#     "role": ["guardian"],
#     "weapons": ["bite", "claws", "talons"]}}
#  ]}
# ///
