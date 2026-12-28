"""Giant Centipede, Medium, 25 mm base: the front of its body reared like a cobra's, venom claws spread, over the
skull of an earlier meal.

Detail pass:
- Pose: the body curls in from the front left, round the back, and rears in the middle with its raised legs fanned
  out to both sides. Head, venom claws and legs used to run together.
- Body: built in the frame of its own spine (`_trunk`), with overlapping back plates that have raised hind lips,
  rounded corners and paired furrows, over a softer flank and belly plates.
- Legs: one pair to a segment, arched and jointed, walking in a wave; the last pair trails long and spined.
- Head: a broad shield, eye clusters, long ringed antennae, and two heavy sickle-shaped venom claws.
- Base: a rotten log with split bark, a hollow end and bracket fungi; a skull, leaves and stones on forest earth.

Engraved with the name and hit points. Conventions: millimetres, Z up, faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailed.undead import Tube, spline
from detailkit import rustmodel

META = {"name": "Giant Centipede", "diam": 25.0, "size": "M", "height": 14.7, "color": (156, 84, 44)}
TAGS = {"category": "monster", "race": "giant centipede", "creature_type": "beast", "role": "ambusher",
        "weapons": ["bite"], "gear": ["skull", "rotten log", "fungi", "leaves"], "armor": "none",
        "features": ["many legs", "antennae", "segmented shell"], "pose": "rearing"}
INFO = {}


def build():
    return rustmodel.build("giant_centipede", INFO)  # dnd-models/src/models/giant_centipede.rs


# used by other figures
def _n(v):
    v = np.asarray(v, float)
    return v / (np.linalg.norm(v) + 1e-12)


def _step(a, b, x):
    q = np.clip((x - a) / (b - a), 0, 1)
    return q * q * (3 - 2 * q)


def _limb(pts, rs, n=5):
    Q = np.array(spline([np.asarray(p, float) for p in pts], n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def measure_height(m):
    return INFO["fig_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_centipede.py",
#  "items": [
#   {"id": "detail:giant_centipede", "name": "Giant Centipede", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 14.7, "preview": "dnd-minis/previews/detail/giant_centipede.jpg", "hp": 4, "armor_class": 13, "challenge": 0.25, "stat_block": "Giant Centipede (SRD 5.1)", "engraved": "HP 4",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "ruins", "underdark", "urban"],
#     "features": ["antennae", "many legs", "segmented shell"],
#     "gear": ["fungi", "leaves", "rotten log", "skull"],
#     "pose": ["rearing"],
#     "race": ["giant centipede"],
#     "role": ["ambusher"],
#     "weapons": ["bite"]}}
#  ]}
# ///
