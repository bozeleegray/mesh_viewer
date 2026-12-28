"""Death Knight, Medium, 25 mm base: a fallen knight risen in blackened plate. It has broken out of its own
tomb and stands with one boot on the broken slab, a rune-cut greatsword planted point-down in its right hand
and a globe of hellfire gathering over its raised left.

Detail pass (modelled from scratch; it was a stock human body with a bucket for a helm and a slab for a cape):
- Head: a bare skull with embers in the sockets, in an open helm with a brow peak, comb, long cheek pieces,
  a laminated neck guard and a crown of iron spikes that grow toward the sides.
- Harness: fluted breastplate with a medial ridge and a rolled edge, split over the ribs by the blow that
  killed it; plackart, belt with a skull buckle, fauld of four lames, two tassets, mail between them and a
  torn tabard; laminated pauldrons with haute-pieces and spikes; fluted couters, vambraces, poleyns with side
  wings, ridged greaves, sabatons with pointed toes, gauntlets with flared cuffs.
- Sword: long hexagonal blade with a fuller and runes, nicked edges, drooping guard with claw ends, ring-turned
  grip and a spiked pommel.
- Cape: blown back and to its left in deep folds, with a slit, holes and a hem in tatters.
- Base (flagstone): the broken end of the tomb slab with its carved cross and rubble, a leaning gothic headstone, a skeletal hand
  clawing out of the floor, and a skull.

Generic undead (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. All heights are above the base top.
"""
import math

from scipy.interpolate import PchipInterpolator
import numpy as np

from detailed.canine import _n, _smoothstep
from detailkit import rustmodel
from detailkit.sdf import Cone, Func, Sphere, smax

META = {"name": "Death Knight", "diam": 25.0, "size": "M", "height": 24.0, "color": (112, 116, 130)}
TAGS = {"category": "monster", "race": "death knight", "creature_type": "undead", "role": "warrior",
        "weapons": ["greatsword", "hellfire orb"], "gear": ["cape", "crowned helm", "tabard"], "armor": "plate",
        "features": ["skull face", "burning eyes", "spiked helm", "tattered cape", "rent breastplate", "broken tomb"],
        "pose": "boot on a broken tomb slab, greatsword planted, hellfire in the raised hand"}
INFO = {}


def build():
    return rustmodel.build("death_knight", INFO)  # dnd-models/src/models/death_knight.rs


# used by other figures
A = np.array


def _local(X, Y, Z, c, R):
    """Coordinates in the frame whose axes are the columns of R, origin c."""
    X, Y, Z = np.broadcast_arrays(X - c[0], Y - c[1], Z - c[2])
    return [X * R[0, i] + Y * R[1, i] + Z * R[2, i] for i in range(3)]


def _axes(w, front):
    """Frame (side, front, along) for a limb running along w with its outer face toward `front`."""
    w = _n(w)
    v = _n(np.asarray(front, float) - np.dot(front, w) * w)
    return np.stack([np.cross(v, w), v, w], 1)


def shell(a, b, front, rows, relief=None, keel=0.0, keel_w=0.28, amp=0.5, edge=0.12):
    """Plate turned round the line a-b. rows: (t, half width, front depth, back depth), t in 0..1 from a to b.
    keel raises a ridge down the front; relief(t, angle, mm from a) adds to the radius."""
    a, b = A(a, float), A(b, float)
    L = np.linalg.norm(b - a)
    R = _axes(b - a, front)
    T, rx, rf, rb = zip(*rows)
    rx, rf, rb = (PchipInterpolator(T, q) for q in (rx, rf, rb))
    m = max(rx(T).max(), rf(T).max(), rb(T).max()) + keel + amp

    def fn(X, Y, Z):
        u, v, w = _local(X, Y, Z, a, R)
        t = np.clip(w / L, T[0], T[-1])
        g, r = np.arctan2(u, v), np.hypot(u, v)
        rad = 1 / np.sqrt((np.sin(g) / rx(t)) ** 2 + (np.cos(g) / np.where(v > 0, rf(t), rb(t))) ** 2)
        rad = rad + keel * np.exp(-(g / keel_w) ** 2)
        if relief is not None:
            rad = rad + relief(t, g, w)
        return smax((r - rad) * 0.8, np.maximum(T[0] * L - w, w - T[-1] * L), edge)
    e0, e1 = a + (b - a) * T[0], a + (b - a) * T[-1]
    return Func(fn, np.minimum(e0, e1) - m, np.maximum(e0, e1) + m)


def rim(t, t0, w, h):
    """Rolled edge: a round bead of width w and height h at t0."""
    return h * np.sqrt(np.clip(1 - ((t - t0) / w) ** 2, 0, 1))


def lap(fr):
    """Profile of overlapping plates over one plate, fr 0..1: rises to the lower edge, then a steep sloped return
    (an undercut lip would print as a knife edge)."""
    return np.where(fr < 0.66, fr / 0.66 - 0.5, 0.5 - (fr - 0.66) / 0.34)


def dome(c, w, front, radii, lames=4, step=0.3, th0=0.55, th1=1.9, ridge=0.2):
    """Laminated dome (pauldron, couter): a cap round the axis w, then `lames` overlapping plates down to the
    polar angle th1. radii: side, front, height along w."""
    R = _axes(w, front)

    def fn(X, Y, Z):
        u, v, q = _local(X, Y, Z, c, R)
        k = np.sqrt((u / radii[0]) ** 2 + (v / radii[1]) ** 2 + (q / radii[2]) ** 2)
        th, g = np.arctan2(np.hypot(u / radii[0], v / radii[1]), q / radii[2]), np.arctan2(u, v)
        s = np.clip((th - th0) / (th1 - th0) * lames, 0, lames)
        fr = s - np.floor(s)
        rel = step * lap(fr) * (s > 0)  # each plate rises to its lower edge
        rel = rel + 0.5 * step * _smoothstep(th0 - 0.3, th0 - 0.06, th) * (th < th0)
        rel = rel + ridge * np.exp(-((np.abs(g) - math.pi / 2) * np.clip(th, 0.2, 9) / 0.22) ** 2)
        mr = min(radii)
        return smax((k - 1) * mr * 0.85 - rel, (th - th1) * mr * 0.8, 0.12)
    m = max(radii) + step + ridge + 0.2
    return Func(fn, A(c) - m, A(c) + m)


def _finger(P, r):
    """Armoured finger: lapped plates, one over each bone."""
    ops = []
    for i in range(len(P) - 1):
        ops.append(("add", Cone(P[i], P[i + 1], r * 1.08, r * 0.92), 0.03))
        ops.append(("add", Sphere(P[i], r * 1.17), 0.04))
    return ops


def measure_height(m):
    """Top of the helm's bowl above the base top (crown spikes excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/death_knight.py",
#  "items": [
#   {"id": "detail:death_knight", "name": "Death Knight", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/death_knight.jpg", "hp_note": "Undead knight", "engraved": "Undead knight",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["undead"],
#     "environment": ["ruins", "tomb"],
#     "features": ["broken tomb", "burning eyes", "rent breastplate", "skull face", "spiked helm", "tattered cape"],
#     "gear": ["cape", "crowned helm", "tabard"],
#     "pose": ["boot on a broken tomb slab, greatsword planted, hellfire in the raised hand"],
#     "race": ["death knight"],
#     "role": ["warrior"],
#     "weapons": ["greatsword", "hellfire orb"]}}
#  ]}
# ///
