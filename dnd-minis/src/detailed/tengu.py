"""Tengu, Medium, 25 mm base: the crow-headed mountain spirit (karasu-tengu) of Japanese folklore, in the dress of the
yamabushi, the ascetics of the mountains. It raises storms with a feather fan and humbles the proud.

Second detail pass, sculpted from scratch:
- Pose: striding up onto a crag, one tall clog on its top and one on the ledge behind, leaning into the wind. The ringed
  staff is planted at its right; the left hand sweeps the fan forward, and a gust curls off the rock below it.
- Head: a crow's, with a heavy arched beak wide open, tongue out, glaring eyes under feathered brows, a throat ruff and
  a crest blown back; the small black cap (tokin) sits on the forehead, tied under the chin.
- Wings: raised behind the shoulders, each with an arm, primaries, secondaries, tertials and two rows of coverts on both
  faces, every feather with its own shaft.
- Dress: crossed collars, the pompom stole (yuigesa), wide sleeves blown back, a knotted sash with flying ends, baggy
  breeches gathered under the knee, wrapped gaiters, one-toothed clogs gripped by clawed toes; a conch-shell trumpet at
  the right hip and a short sword at the left.
- Base: a split crag bound with a sacred rope and folded paper streamers, a wind-bent pine, curls of wind and maple leaves.
In FDM the feathers are fewer and thicker, and the barbs, the bindings and the small wrinkles are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from scipy.spatial import cKDTree
import numpy as np

from detailkit import rustmodel
from detailkit.sdf import Prim

META = {"name": "Tengu", "diam": 25.0, "size": "M", "height": 26.5, "color": (136, 140, 162)}
TAGS = {"category": "monster", "race": "tengu", "creature_type": "fey", "role": "trickster",
        "weapons": ["ringed staff", "feather fan", "short sword"], "gear": ["robes", "geta", "cap", "conch shell", "pompom stole"],
        "armor": "padded",
        "features": ["crow head", "beak", "feathered wings", "clawed bird feet", "wind", "pine tree", "sacred rope"],
        "pose": "striding onto a crag, wings raised, fan sweeping up a gust, staff planted"}
INFO = {}


def build():
    return rustmodel.build("tengu", INFO)  # dnd-models/src/models/tengu.rs


# used by other figures
class Sheet(Prim):
    """Cloth: the surface fn(u, v) -> (x, y, z), u and v in 0..1, given the half thickness `half`."""

    def __init__(self, fn, half, size=8.0):
        n = int(size / 0.07)
        u, v = np.meshgrid(np.linspace(0, 1, n), np.linspace(0, 1, n), indexing="ij")
        self.P = np.stack(np.broadcast_arrays(*fn(u, v)), -1).reshape(-1, 3)
        self.half = half
        self.tree = cKDTree(self.P)

    def bbox(self):
        return self.P.min(0) - self.half, self.P.max(0) + self.half

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d, _ = self.tree.query(np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1), distance_upper_bound=self.half + 1.2, workers=-1)
        return np.minimum(d, self.half + 1.2).reshape(X.shape) - self.half


def measure_height(m):
    """Crown of the head above the base top (cap, wings and staff excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tengu.py",
#  "items": [
#   {"id": "detail:tengu", "name": "Tengu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.5, "preview": "dnd-minis/previews/detail/tengu.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["padded"],
#     "creature_type": ["fey"],
#     "environment": ["mountain"],
#     "features": ["beak", "clawed bird feet", "crow head", "feathered wings", "pine tree", "sacred rope", "wind"],
#     "gear": ["cap", "conch shell", "geta", "pompom stole", "robes"],
#     "origin": ["japanese"],
#     "pose": ["striding onto a crag, wings raised, fan sweeping up a gust, staff planted"],
#     "race": ["tengu"],
#     "role": ["trickster"],
#     "weapons": ["feather fan", "ringed staff", "short sword"]}}
#  ]}
# ///
