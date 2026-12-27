"""Siren, Medium, 25 mm base: the singer of Greek myth, a woman to the waist and a bird below, as the sirens of Attic
grave monuments show her. She stands on a reef over the ship that her song has just wrecked, head thrown back,
playing a tortoiseshell lyre.

Detail pass: sculpted from scratch (it was a smooth egg hovering over a ball, with a lyre balanced on its toes).
- Figure: an upright body feathered from the collar down, bird's thighs, scaled shanks, and toes that grip the rock.
- Head: singing with the mouth open, eyes closed under browed lids, a pointed diadem, and hair parted in the middle
  that streams down her back in waves.
- Lyre: a tortoise's shell with its scutes, horn arms, a yoke with pegs, and strings; the left hand damps them from
  behind and the right one draws a plectrum across. Bare arms with bracelets.
- Wings: half raised, the arm under primaries and secondaries with shafts and barbs, and coverts on both faces.
- Tail: a fan of long feathers that comes down on the rock behind her.

Base: a sea that breaks white round the reef, the bow of a Greek ship going down with its painted eye and curled stem
post, a sailor's hand still reaching for her, a skull on a ledge, and a broken oar.

The feathers and rock are the Thunderbird's (`thunderbird._feather`, `thunderbird._shard`).

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import config, rustmodel
from detailkit.sdf import Ellipsoid
from detailed.canine import _n
from detailed.thunderbird import _limb

META = {"name": "Siren", "diam": 25.0, "size": "M", "height": 21.0, "color": (176, 160, 140)}
TAGS = {"category": "monster", "race": "siren", "creature_type": "monstrosity", "role": "lure",
        "weapons": ["talons", "song"], "gear": ["lyre", "plectrum", "diadem", "bracelets"], "armor": "none",
        "features": ["feathered wings", "human head", "bird body", "long hair", "talons", "fanned tail", "shipwreck"],
        "pose": "standing on a reef, head back in song, playing a lyre, wings half raised"}
INFO = {}


def _hand(ops, wrist, d, palm, thumb, curl, spread=1.0, s=1.0):
    """A hand: d along the fingers, palm the way the palm faces, thumb the side the thumb is on."""
    d = _n(d)
    palm = _n(np.asarray(palm, float) - d * float(np.dot(palm, d)))
    t = np.cross(d, palm)
    t = t if float(np.dot(t, thumb)) > 0 else -t
    c = wrist + d * 0.75 * s
    ops.append(("add", Ellipsoid(c, np.array([0.72, 0.42, 0.9]) * s, np.stack([t, palm, d], 1)), 0.2))
    r = config.r_feature(0.3)
    ls = config.fdm_pick((1.25, 1.4, 1.3, 1.05), (1.25, 1.45, 1.15))  # room for a gap between thicker fingers
    for i, l_ in enumerate(ls):
        k = 0.6 - 1.2 * i / (len(ls) - 1)
        a = c + (d * 0.55 + t * k) * s
        b = a + (d * l_ * 0.55 + t * k * 0.5 * spread + palm * curl * 0.35) * s
        e = b + (d * l_ * 0.5 * (1 - 0.5 * curl) + t * k * 0.45 * spread + palm * curl * 0.7) * s
        ops.append(("add", _limb([a, b, e], [r * 1.05, r, r * 0.95], 4), 0.06))
    a = c + (t * 0.45 - d * 0.4) * s
    ops.append(("add", _limb([a, a + (t * 0.6 + d * 0.45 + palm * 0.3) * s, a + (t * 0.75 + d * 1.0 + palm * 0.6) * s], [r * 1.15, r * 1.05, r], 4), 0.08))
    return c


def build():
    return rustmodel.build("siren", INFO)  # dnd-models/src/models/siren.rs


def measure_height(m):
    """Top of the head above the base top (diadem excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/siren.py",
#  "items": [
#   {"id": "detail:siren", "name": "Siren", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/siren.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["coast", "water"],
#     "features": ["bird body", "fanned tail", "feathered wings", "human head", "long hair", "shipwreck", "talons"],
#     "gear": ["bracelets", "diadem", "lyre", "plectrum"],
#     "origin": ["greek", "roman"],
#     "pose": ["standing on a reef, head back in song, playing a lyre, wings half raised"],
#     "race": ["siren"],
#     "role": ["lure"],
#     "weapons": ["song", "talons"]}}
#  ]}
# ///
