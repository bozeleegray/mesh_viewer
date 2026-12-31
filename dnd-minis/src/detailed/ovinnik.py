"""Ovinnik (#2801), Large, 50 mm base: the spirit of the threshing barn in Slavic folklore, a big shaggy black cat with burning eyes that
sets fire to the grain unless it is kept happy with blini. On New Year's Eve its touch told the future: a warm paw promised a good year, a
cold one a bad year. Here a peasant has come to ask, and the cat cheats.

- Ovinnik: sits in its long coat, heavy-lidded eyes with flames at the corners, a blin hanging out of its mouth. One paw lies on the
  stack of blini, the other touches the peasant's palm with an icicle.
- Peasant at its right side, with the back toward it: eyes squeezed shut, teeth clenched, fur hat and scarf, the fingers of the right hand
  crossed, the left hand held out behind.
- Pail of snow in front, with more icicles for the next customers.
- Tail round the back and up to a sheaf; its tip burns, and the sheaf with it. Two more sheaves stand behind.
- Base: threshing floor with loose straw and a flail.

FDM: thicker straw, whiskers, claws and fingers, fewer stalks, tufts, toes and blini, wider joints on the pail.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y; the cat sits at +X, the peasant stands at -X.
"""
from detailkit import rustmodel

META = {"name": "Ovinnik", "diam": 50.0, "size": "L", "height": 25.8, "color": (62, 58, 66)}
TAGS = {"category": "monster", "race": "ovinnik", "creature_type": "fey", "role": "barn spirit", "armor": "none",
        "weapons": ["claws", "fire"], "gear": ["icicle", "stack of blini", "pail of icicles", "sheaves", "flail"],
        "features": ["burning eyes", "burning tail", "shaggy black coat", "cat", "peasant with crossed fingers", "blin in its mouth"],
        "pose": "sitting, touching a peasant's palm with an icicle"}
INFO = {}


def build():
    return rustmodel.build("ovinnik", INFO)  # dnd-models/src/models/ovinnik.rs


def measure_height(m):
    """Tip of the higher ear above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ovinnik.py",
#  "items": [
#   {"id": "detail:ovinnik", "name": "Ovinnik", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 25.8, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["grassland", "urban"],
#     "features": ["blin in its mouth", "burning eyes", "burning tail", "cat", "peasant with crossed fingers", "shaggy black coat"],
#     "gear": ["flail", "icicle", "pail of icicles", "sheaves", "stack of blini"],
#     "origin": ["slavic"],
#     "pose": ["sitting, touching a peasant's palm with an icicle"],
#     "race": ["ovinnik"],
#     "role": ["barn spirit"],
#     "weapons": ["claws", "fire"]}}
#  ]}
# ///
