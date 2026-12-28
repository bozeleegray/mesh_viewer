"""Sazae-oni, Medium, 25 mm base: the turban-shell demon of Japanese folklore, a horned turban snail (sazae) that has
lived so long it became a monster. She drifts at sea as a drowning woman, waits to be hauled aboard, and then shows the
sailors what they have rescued.

Second detail pass, sculpted from scratch:
- Pose: the disguise is off. She rears out of her shell on a sea rock, one clawed hand thrown up to strike, the other
  holding by its wet hair the woman's face she wore a moment ago.
- Shell: a true turban spiral. A round tube winds down the axis and widens by a constant factor per turn, so the
  whorls, the sutures and the open mouth follow from one curve; spiral cords, growth ridges, and two rows of hollow,
  curved horns that grow with the shell.
- Head: eyes on thick stalks, swept horns, a roaring mouth with tusks and tongue, a beard of feelers, a mane of kelp.
- Body: muscular chest and arms, a belly ringed like a snail's, a frilled foot gripping the rock.
- Base: split sea rock in a breaking swell, with what is left of the boat: an oar snapped in two, a rower's straw hat;
  her cast-off operculum, kelp, barnacles, limpets and a starfish.
Third detail pass (#72): a thin nacre flange just inside the rim of the shell's mouth, the pearly inner lip (resin only).
In FDM the fingers, horns and kelp are thicker, and the growth ridges, horn channels, straw and wood grain are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math
import numpy as np
from scipy.interpolate import CubicSpline

from detailed.canine import _n
from detailed.tengu import Sheet
from detailkit import rustmodel

META = {"name": "Sazae-oni", "diam": 25.0, "size": "M", "height": 21.1, "color": (118, 122, 108)}
TAGS = {"category": "monster", "race": "sazae-oni", "creature_type": "monstrosity", "role": "deceiver",
        "weapons": [], "gear": ["woman's face"], "armor": "none",
        "features": ["turban shell", "spines", "eye stalks", "horns", "fanged mouth", "clawed arms", "kelp mane", "operculum", "broken oar", "straw hat"],
        "pose": "rearing out of its shell on a sea rock, claws raised, holding up the face it wore"}
INFO = {}
A = lambda v: np.asarray(v, float)  # noqa: E731


def _kelp(P, side, w, ruffle, half, ph=0.0):
    """Strap of kelp along the curve P, blade across `side`, with a ruffled edge."""
    P, side = A(P), _n(side)
    k = np.linspace(0, 1, len(P))
    C = CubicSpline(k, P)

    def fn(u, v):
        p, t = C(u), C(u, 1)
        t = t / np.linalg.norm(t, axis=-1, keepdims=True)
        n = np.cross(t, side)
        n = n / (np.linalg.norm(n, axis=-1, keepdims=True) + 1e-9)
        b = (v - 0.5) * 2
        ww = w * np.sin(math.pi * np.clip(0.18 + 0.8 * u, 0, 1)) ** 0.6
        q = p + side * (b * ww)[..., None] + n * (ruffle * np.abs(b) ** 1.5 * np.sin(15 * u + ph + 1.5 * np.sign(b)))[..., None]
        return q[..., 0], q[..., 1], q[..., 2]
    L = float(np.linalg.norm(np.diff(P, axis=0), axis=1).sum())
    return Sheet(fn, half, L * 1.2)


def build():
    return rustmodel.build("sazae_oni", INFO)  # dnd-models/src/models/sazae_oni.rs


def measure_height(m):
    """Crown of the head above the base top (eye stalks, horns, shell and the raised hand excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sazae_oni.py",
#  "items": [
#   {"id": "detail:sazae_oni", "name": "Sazae-oni", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.1, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["coast", "water"],
#     "features": ["broken oar", "clawed arms", "eye stalks", "fanged mouth", "horns", "kelp mane", "operculum", "spines", "straw hat", "turban shell"],
#     "gear": ["woman's face"],
#     "origin": ["japanese"],
#     "pose": ["rearing out of its shell on a sea rock, claws raised, holding up the face it wore"],
#     "race": ["sazae-oni"],
#     "role": ["deceiver"]}}
#  ]}
# ///
