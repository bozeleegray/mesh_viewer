"""Sobek, Medium, 25 mm base: the crocodile-headed god of the Nile in Egyptian myth, crowned with ram
horns, a sun disc and tall ostrich plumes. He strides along the reedy bank of the river, the was-sceptre
planted in his right hand and an ankh held out by its loop in his left, a sacred crocodile at his side.

Detail pass: his own body instead of the Anubis's (`anubis.god_build`), which was a smooth mannequin.
- Body: broad chest and shoulders with pectorals, a six-part belly, flanks, shoulder blades and a spine furrow;
  deltoids, biceps and forearms; thighs, kneecaps, shins and calves.
- Head: a long, heavy crocodile head with raised eyes and nostrils, a waved lip line, teeth that interlock outside
  it, and rows of keeled scutes from the brow to the nape. It rises out of a striped, three-part wig.
- Crown: a drum with a rearing cobra, waved and twisted ram horns, a rimmed sun disc and two feathered plumes.
- Dress: a broad collar of bead rows, a finely pleated kilt with a banded apron, arm bands and wristlets.

Base (earth): the river bank. Water laps at the front in ripples with a lily pad; papyrus grows behind; a small
crocodile has hauled itself out beside him.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import rustmodel
from detailkit import config
from detailkit.sdf import Func, Noise3, smax
from detailed.undead import Tube, spline

META = {"name": "Sobek", "diam": 25.0, "size": "M", "height": 34.0, "color": (96, 110, 80)}
TAGS = {"category": "monster", "race": "sobek", "creature_type": "celestial", "role": "river god",
        "weapons": ["was-sceptre", "bite"], "gear": ["ankh", "crown", "kilt", "broad collar"], "armor": "none",
        "features": ["crocodile head", "teeth", "ram horns", "sun disc", "plumes"], "pose": "striding, sceptre planted, ankh held out"}
INFO = {}


def _limb(pts, rs, n=6):
    Q = np.array(spline(pts, n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def build():
    return rustmodel.build("sobek", INFO)  # dnd-models/src/models/sobek.rs


def measure_height(m):
    """Top of the skull above the base top (crown excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sobek.py",
#  "items": [
#   {"id": "detail:sobek", "name": "Sobek", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 34.0, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["temple", "water"],
#     "features": ["crocodile head", "plumes", "ram horns", "sun disc", "teeth"],
#     "gear": ["ankh", "broad collar", "crown", "kilt"],
#     "origin": ["egyptian"],
#     "pose": ["striding, sceptre planted, ankh held out"],
#     "race": ["sobek"],
#     "role": ["river god"],
#     "weapons": ["bite", "was-sceptre"]}}
#  ]}
# ///
