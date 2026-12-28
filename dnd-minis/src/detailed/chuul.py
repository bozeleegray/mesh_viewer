"""Chuul, Large, 50 mm base: it senses magic, and it has found some. Reared up in a drowned temple, it lifts a gnome wizard to
its feelers by the waist, his wand still in his hand.

Detail pass, sculpted from scratch:
- Pose: the shell reared almost upright on six long legs, one of them planted on a fallen column. The slender pincer holds the
  gnome up and out to the front; the heavy crusher gapes on the other side. The tail comes down behind and curls round to its fan.
- Shell: a broad carapace with a keel, a neck groove and gill grooves, spines along its rim, warts and barnacles; a plated
  breast with the hips set into it; legs in five joints with collars, crests and spines; blunt molars in the crusher, saw teeth in the cutter.
- Head: a hooked beak of shell over two stalked eyes, side-working jaws, and a beard of feelers. One has the gnome by the ankle.
- Gnome: pointed hat bent back, beard, nose and open mouth, robe, one hand shoving at the pincer, boots kicking.
- Base: flagstones under shallow water with rings round the feet, a fallen fluted column and the stump it broke from, weed, the
  gnome's open spellbook and an older skull, and under the body a helmet, a sword and coins.
In FDM the feelers, teeth and spines are thicker and fewer.

Engraved HP 93 (SRD 5.1 Chuul).

Conventions: millimetres, Z up, the chuul faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import numpy as np

from detailkit import rustmodel
from detailkit.sdf import Cone

META = {"name": "Chuul", "diam": 50.0, "size": "L", "height": 33.4, "color": (96, 116, 92)}
TAGS = {"category": "monster", "race": "chuul", "creature_type": "aberration", "role": "brute",
        "weapons": ["pincers", "tentacles"], "gear": [], "armor": "none",
        "features": ["carapace", "pincers", "tentacles", "segmented tail", "many legs", "captive gnome wizard"],
        "pose": "reared up in a drowned temple, lifting a gnome wizard in one pincer"}
INFO = {}


def build():
    return rustmodel.build("chuul", INFO)  # dnd-models/src/models/chuul.rs


# used by other figures
class Cyl(Cone):
    """Flat-ended cylinder (a frustum) from a (radius ra) to b (radius rb); `Cone` is round-ended."""

    def __call__(self, X, Y, Z):
        ba = self.b - self.a
        L = float(np.linalg.norm(ba)) + 1e-12
        n = ba / L
        px, py, pz = X - self.a[0], Y - self.a[1], Z - self.a[2]
        t = px * n[0] + py * n[1] + pz * n[2]
        radial = np.sqrt(np.maximum(px * px + py * py + pz * pz - t * t, 0.0))
        dr = radial - (self.ra + (self.rb - self.ra) * np.clip(t / L, 0.0, 1.0))
        dz = np.abs(t - 0.5 * L) - 0.5 * L
        return np.minimum(np.maximum(dr, dz), 0.0) + np.sqrt(np.maximum(dr, 0.0) ** 2 + np.maximum(dz, 0.0) ** 2)


def measure_height(m):
    """Top of the brow above the base top (horns, pincers and the gnome excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/chuul.py",
#  "items": [
#   {"id": "detail:chuul", "name": "Chuul", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.4, "preview": "dnd-minis/previews/detail/chuul.jpg", "hp": 93, "armor_class": 16, "challenge": 4.0, "stat_block": "Chuul (SRD 5.1)", "engraved": "HP 93",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["bludgeoning"],
#     "environment": ["caves", "plane-of-water", "underdark", "water"],
#     "features": ["captive gnome wizard", "carapace", "many legs", "pincers", "segmented tail", "tentacles"],
#     "immunity": ["poison"],
#     "pose": ["reared up in a drowned temple, lifting a gnome wizard in one pincer"],
#     "race": ["chuul"],
#     "role": ["brute"],
#     "weapons": ["pincers", "tentacles"]}}
#  ]}
# ///
