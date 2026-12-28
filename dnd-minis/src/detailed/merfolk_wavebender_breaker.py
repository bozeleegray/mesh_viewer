"""Merfolk Wavebender (Breaker), Medium, 25 mm base: a merfolk mystic reared up on her coiled tail on a reef, calling the sea.
Her right hand is flung up and a breaker rises behind her at the gesture, curling over in foam claws; her left arm is
thrust out, palm first, and a waterspout twists up under it, ready to throw an enemy back.

A second pose beside `merfolk_wavebender.py` (ribbon of water). Sculpted from scratch, not a variant of the Merfolk (`merfolk.py`), who is a warrior with a trident:
- Tail: a scaled tail that drops from the hips, coils once round the reef and lifts a forked, rayed fluke at the
  front; overlapping scales in staggered rows, a rayed dorsal fin, and a pair of fins at the hips.
- Body: scallop-shell top with ribs, pearl necklace, girdle of kelp cord, shells and pearls, armlets, webbed fins on the forearms.
- Head: level stare under stern brows, rayed fin ears, a crown of branching coral with a pearl, and wet locks that the
  wind carries back to her left.
- Water: the breaker is a row of strands over a sheet, each with its own crest, so the grooves follow the flow; the
  waterspout is five strands wound round a swaying core. Both stand on the base and carry themselves.

Base: a rock in a running swell, foam round it, with barnacles, a starfish and a spiral shell.

Engraved HP 97 (2024 Monster Manual Merfolk Wavebender, Medium, CR 6).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import numpy as np

from detailkit import rustmodel
from detailkit.sdf import Prim
from detailed.thunderbird import _limb

META = {"name": "Merfolk Wavebender (Breaker)", "diam": 25.0, "size": "M", "height": 24.0, "color": (92, 146, 158)}
TAGS = {"category": "monster", "race": "merfolk", "creature_type": "elemental", "role": "caster",
        "weapons": ["water magic"], "gear": ["coral crown", "pearl necklace", "shell top", "armlets"], "armor": "none",
        "features": ["fish tail", "scales", "fin ears", "forearm fins", "fluke", "long hair", "breaking wave", "waterspout"],
        "pose": "reared on a coiled tail, one hand raising a wave, the other thrust out over a waterspout"}
INFO = {}


class Tri(Prim):
    """Triangle a, b, c thickened to radius r: a web between two fin rays."""

    def __init__(self, a, b, c, r):
        self.v, self.r = [np.asarray(q, float) for q in (a, b, c)], float(r)

    def bbox(self):
        return np.min(self.v, 0) - self.r, np.max(self.v, 0) + self.r

    def __call__(self, X, Y, Z):
        P = np.stack(np.broadcast_arrays(X, Y, Z), -1).astype(float)
        a, b, c = self.v
        n = np.cross(b - a, c - a)
        edge, inside = None, True
        for p, q in ((a, b), (b, c), (c, a)):
            e, w = q - p, P - p
            t = np.clip(w @ e / (e @ e), 0, 1)
            d2 = ((w - t[..., None] * e) ** 2).sum(-1)
            edge = d2 if edge is None else np.minimum(edge, d2)
            inside = inside & (w @ np.cross(n, e) >= 0)
        return np.sqrt(np.where(inside, (P - a) @ n * ((P - a) @ n) / (n @ n), edge)) - self.r


def _fin(roots, tips, r_ray, r_web, scallop=0.78, k=0.05):
    """A rayed fin: rays from roots to tips, webbed; the web's free edge dips between the rays."""
    ops = []
    for i, (a, b) in enumerate(zip(roots, tips)):
        ops.append(("add", _limb([a, (a + b) / 2, b], [r_ray * 1.25, r_ray * 1.05, r_ray], 2), k))
        if i + 1 < len(roots):
            a2, b2 = roots[i + 1], tips[i + 1]
            m = (a + a2) / 2 * (1 - scallop) + (b + b2) / 2 * scallop
            for t in ((a, a2, m), (a, m, a + (b - a) * 0.93), (a2, m, a2 + (b2 - a2) * 0.93)):
                if np.linalg.norm(np.cross(t[1] - t[0], t[2] - t[0])) > 1e-3:
                    ops.append(("add", Tri(*t, r_web), k))
    return ops


def build():
    return rustmodel.build("merfolk_wavebender_breaker", INFO)  # dnd-models/src/models/merfolk_wavebender_breaker.rs


def measure_height(m):
    """Top of the head above the base top (crown, hand and wave excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/merfolk_wavebender_breaker.py",
#  "items": [
#   {"id": "detail:merfolk_wavebender_breaker", "name": "Merfolk Wavebender (Breaker)", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/merfolk_wavebender_breaker.jpg", "hp": 97, "armor_class": 14, "challenge": 6.0, "stat_block": "Merfolk Wavebender (Monster Manual 2024)", "engraved": "HP 97",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["cold"],
#     "environment": ["coast", "water"],
#     "features": ["breaking wave", "fin ears", "fish tail", "fluke", "forearm fins", "long hair", "scales", "waterspout"],
#     "gear": ["armlets", "coral crown", "pearl necklace", "shell top"],
#     "pose": ["reared on a coiled tail, one hand raising a wave, the other thrust out over a waterspout"],
#     "race": ["merfolk"],
#     "resistance": ["cold"],
#     "role": ["caster"],
#     "weapons": ["water magic"]}}
#  ]}
# ///
