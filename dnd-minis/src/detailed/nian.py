"""Nian, Large, 50 mm base: the beast of Chinese mythology that comes out of its hiding place under the sea
or in the mountains once a year, at the beginning of the Chinese New Year, to feed on crops, livestock and
villagers. It resembles a flat-faced lion with prominent incisors, two long horns and many sharp teeth, and
it fears loud noises, fire and the colour red, so villagers hung red lanterns and set off firecrackers to
drive it away. Here it stalks into a village with a forepaw raised, head turned aside and jaws open, as a
string of firecrackers bursts under that paw and a red lantern lies at the roadside.

Built on the Lion (`lion.py`: the Panther body scaled 1.9x, heavy mane, tufted tail, stalking pose), with:
- Head (`head_ops` here, in place of the lion's): the muzzle shortened and broadened into a flat face, a broad
  flat nose; four prominent chisel incisors in each jaw; a full row of sharp cheek teeth behind the canines;
  two long ringed horns rising from the brow and sweeping back over the mane.
- Pose: the lion's skeleton with the head turned away to its right, flinching from the bursts.
- Ground, in place of the lion's plain rocky top: a string of firecrackers on a cord, bursting in flashes of
  spikes under the raised forepaw and halfway along; torn paper shreds; a ribbed paper lantern on its side,
  with end caps, a carrying ring and a tassel. The lion's boulder, bone and grass tufts stay.

FDM: no growth-ring grooves on the horns and no paper bands on the crackers; fewer, thicker burst spikes,
a thicker lantern ring and paper shreds.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import rustmodel
from detailkit.sdf import FAR, Prim

META = {"name": "Nian", "diam": 50.0, "size": "L", "height": 24.0, "color": (176, 128, 84)}
TAGS = {"category": "monster", "race": "nian", "creature_type": "monstrosity", "role": "devourer",
        "weapons": ["bite", "horns", "claws"], "gear": [], "armor": "none",
        "features": ["two horns", "flat face", "prominent incisors", "mane", "fangs", "firecrackers",
                     "red lantern"],
        "pose": "stalking, paw raised, flinching from firecrackers"}
INFO = {}


class _Bounds(Prim):
    """No geometry: widens the field built from the body ops so the horns, applied later, are not clipped."""

    def __init__(self, lo, hi):
        self.lo, self.hi = np.asarray(lo, float), np.asarray(hi, float)

    def bbox(self):
        return self.lo, self.hi

    def __call__(self, X, Y, Z):
        return np.full(np.broadcast(X, Y, Z).shape, FAR, np.float32)


def build():
    return rustmodel.build("nian", INFO)  # dnd-models/src/models/nian.rs


def measure_height(m):
    """Top of the shoulders above the base top (the horns excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nian.py",
#  "items": [
#   {"id": "detail:nian", "name": "Nian", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/nian.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["mountain", "urban", "water"],
#     "features": ["fangs", "firecrackers", "flat face", "mane", "prominent incisors", "red lantern", "two horns"],
#     "origin": ["chinese"],
#     "pose": ["stalking, paw raised, flinching from firecrackers"],
#     "race": ["nian"],
#     "role": ["devourer"],
#     "weapons": ["bite", "claws", "horns"]}}
#  ]}
# ///
