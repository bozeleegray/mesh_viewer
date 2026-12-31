"""Perchta (#2822), Medium, 25 mm base: the spirit of Alpine folklore (Bavaria, Austria) who walks through the houses in the Twelve Nights
between Christmas and Epiphany, has one large goose foot, and punishes whoever has not finished the year's spinning.

The goose foot has to come from somewhere. A goose with one human foot has caught her by the apron and wants to swap back.

- Perchta: looks past the goose, long nose in the air, and holds up the evidence, a distaff so long unspun that a bird has nested in the
  flax. The hem is raised over her goose foot; the other one wears a buckled shoe. The knife is behind her back, its point shows beside
  her waist. Crown of icicles, loose hair, cape of shaggy fur, belt, apron.
- Goose: one webbed foot, one human one in the matching shoe, the corner of the apron in its bill.
- Base: floorboards, the porridge left out for her, a spindle with a single turn of yarn.

FDM: thicker fingers, tips, twigs and yarn, fewer locks, icicles and feathers, wider grooves, no pupils and lids.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, she faces -Y; the distaff is at -X, the goose at +X.
"""
from detailkit import rustmodel

META = {"name": "Perchta", "diam": 25.0, "size": "M", "height": 27.9, "color": (176, 184, 198)}
TAGS = {"category": "monster", "race": "perchta", "creature_type": "fey", "role": "winter spirit", "armor": "none",
        "weapons": ["knife"], "gear": ["distaff", "apron", "fur cape", "crown of icicles", "spindle", "porridge"],
        "features": ["goose foot", "goose with a human foot", "long nose", "bird's nest"],
        "pose": "holding up an unspun distaff, a knife behind her back, while a goose pulls at her apron"}
INFO = {}


def build():
    return rustmodel.build("perchta", INFO)  # dnd-models/src/models/perchta.rs


def measure_height(m):
    """Tip of the longest icicle above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/perchta.py",
#  "items": [
#   {"id": "detail:perchta", "name": "Perchta", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.9, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["arctic", "mountain", "urban"],
#     "features": ["bird's nest", "goose foot", "goose with a human foot", "long nose"],
#     "gear": ["apron", "crown of icicles", "distaff", "fur cape", "porridge", "spindle"],
#     "origin": ["germanic"],
#     "pose": ["holding up an unspun distaff, a knife behind her back, while a goose pulls at her apron"],
#     "race": ["perchta"],
#     "region": ["alpine"],
#     "role": ["winter spirit"],
#     "weapons": ["knife"]}}
#  ]}
# ///
