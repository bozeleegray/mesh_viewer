"""Lamassu, Large, 50 mm base: the winged, human-headed bull that guards the gates of Assyria, standing on its
inscribed plinth.

Detail pass: a figure of its own after the gate statues of Khorsabad, no longer the Horse kit with a bare neck, a
small head and the Gynosphinx's wings.
- Body: a heavy bull with shoulder, forearm and thigh muscles, engraved ribs, cloven hooves with dewclaws, and
  the statues' five legs: two forelegs side by side from the front, a third behind them, so that it strides
  when seen from its left.
- Fleece: rows of spiral curls on the breast, along the belly, the spine and the haunches; a plaited, tufted tail.
- Wings: upright and swept back, three tiers of separate feathers with quills and barbs, scales over the shoulder.
- Head: joined brows, lidded almond eyes, a curved nose, a moustache and a faint smile; a squared beard of plaits
  and curl rows; hair falling to a roll of curls on each shoulder; bull's ears with pendants; a tall crown with
  three pairs of horns, a band of rosettes and a row of feathers on top.

Base (flagstone): a plinth with a line of cuneiform round it and one broken corner, a clay tablet, an offering
bowl and a fallen block carved with a rosette.

Mythological guardian (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailed.canine import _basis
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Ellipsoid, Func, smax

META = {"name": "Lamassu", "diam": 50.0, "size": "L", "height": 44.0, "color": (196, 176, 136)}
TAGS = {"category": "monster", "race": "lamassu", "creature_type": "celestial", "role": "guardian",
        "weapons": ["hooves"], "gear": ["horned crown"], "armor": "none",
        "features": ["feathered wings", "human head", "curled beard", "horned crown", "five legs", "cuneiform plinth"],
        "pose": "standing guard"}
INFO = {}


def build():
    return rustmodel.build("lamassu", INFO)  # dnd-models/src/models/lamassu.rs


# used by other figures
class Curl(Func):
    """A flattened boss with a spiral cut into it: one curl of hair or fleece. n: outward direction."""

    def __init__(self, c, n, r, turn=1, phase=0.0, flat=0.62):
        c, M = np.asarray(c, float), _basis(n, (0.05, 0.1, 1.0))
        core = Ellipsoid(c, (r, r, r * flat), M)
        amp, pitch = config.fdm_pick(0.17, 0.1) * min(1.0, r / 0.7), r * 0.72

        def fn(X, Y, Z):
            d = [X - c[0], Y - c[1], Z - c[2]]
            a, b, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
            rho = np.sqrt(a * a + b * b)
            s = np.cos(2 * np.pi * rho / pitch + turn * np.arctan2(b, a) + phase)
            return (core(X, Y, Z) + amp * (0.5 - 0.5 * s) * np.clip(rho / (0.25 * r), 0, 1) * (w > -0.1 * r)) * 0.8
        lo, hi = core.bbox()
        super().__init__(fn, lo, hi)


def _hoof(c, r=1.5, ht=2.1):
    """Cloven hoof standing at c (sole centre), toes toward -Y."""
    c = np.asarray(c, float)

    def fn(X, Y, Z):
        x, z = X - c[0], Z - c[2]
        q = np.clip(z / ht, 0, 1)
        y = Y - c[1] - 0.55 * q
        k = np.sqrt((x / (r * (1 - 0.2 * q))) ** 2 + (y / (r * (1.18 - 0.36 * q))) ** 2)
        d = smax((k - 1) * r * 0.85, np.maximum(z - ht, -z - 0.3), 0.35)
        ring = 0.03 * np.cos(2 * np.pi * z / 0.62)
        slit = np.maximum(np.abs(x) - (0.13 + 0.12 * (1 - q)), y + 0.1)
        return smax(d + ring, -slit, 0.15) * 0.85
    e = np.array([r * 1.1, r * 1.5, 0])
    return Func(fn, c - e - (0, 0, 0.3), c + e + (0, 0.6, ht))


def _rosette(c, n, r, up=(0, 0, 1), petals=8, h=0.34):
    """Raised daisy rosette of the Assyrian palaces."""
    c, M = np.asarray(c, float), _basis(n, up)

    def fn(X, Y, Z):
        d = [X - c[0], Y - c[1], Z - c[2]]
        a, b, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        rho, th = np.sqrt(a * a + b * b), np.arctan2(b, a)
        p = np.abs(np.cos(petals * th / 2))
        top = h * np.where(rho < 0.27 * r, 1.15, (0.35 + 0.65 * np.sqrt(p)) * np.clip((rho - 0.27 * r) / 0.12, 0.2, 1))
        return smax(rho - r * (0.88 + 0.12 * p), np.maximum(w - top, -w - 0.5), 0.1) * 0.7
    e = np.abs(M) @ np.array([r, r, h * 1.2 + 0.5])
    return Func(fn, c - e, c + e)


def measure_height(m):
    """Top of the head above the base top (crown and wings excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lamassu.py",
#  "items": [
#   {"id": "detail:lamassu", "name": "Lamassu", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/lamassu.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["temple", "urban"],
#     "features": ["cuneiform plinth", "curled beard", "feathered wings", "five legs", "horned crown", "human head"],
#     "gear": ["horned crown"],
#     "origin": ["mesopotamian"],
#     "pose": ["standing guard"],
#     "race": ["lamassu"],
#     "role": ["guardian"],
#     "weapons": ["hooves"]}}
#  ]}
# ///
