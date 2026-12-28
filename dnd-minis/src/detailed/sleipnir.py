"""Sleipnir, Large, 50 mm base: the eight-legged grey horse of Odin in Norse mythology, as the Gotlandic picture
stones show him: striding out at a fast walk on eight legs, four under the chest and four under the
hindquarters, saddled and bridled for his rider, his mane and tail flying. The Sigrdrífumál tells of runes cut on
Sleipnir's teeth.

Built here:
- Body, neck and head on the Horse kit (`horse.horse_ops`); its four legs are replaced by eight built from the
  same leg ops (`horse.hoof_ops`), two side by side at each corner: four hooves planted, two forelegs lifted
  with the hoof cocked back, two hind legs stepping forward.
- Tack: a saddle cloth with a rolled edge, a saddle with pommel and cantle, girth, stirrup leathers and
  D-ring stirrups (strap laying from `biped.strap`), and a bridle with browband, noseband, bit and reins.
- Parted lips showing the incisors, cut with runes, and a long mane and tail streaming back.

Base (rocky): grass tufts and a few stones.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Sleipnir", "diam": 50.0, "size": "L", "height": 30.0, "color": (150, 150, 148)}
TAGS = {"category": "monster", "race": "sleipnir", "creature_type": "celestial", "role": "steed of odin",
        "weapons": ["hooves"], "gear": ["saddle", "bridle", "saddle cloth"], "armor": "none",
        "features": ["eight legs", "grey horse", "flying mane", "runes on teeth"],
        "pose": "striding at a fast walk on eight legs"}
INFO = {}


def build():
    return rustmodel.build("sleipnir", INFO)  # dnd-models/src/models/sleipnir.rs


def measure_height(m):
    """Ear tips above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sleipnir.py",
#  "items": [
#   {"id": "detail:sleipnir", "name": "Sleipnir", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/sleipnir.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["grassland", "mountain"],
#     "features": ["eight legs", "flying mane", "grey horse", "runes on teeth"],
#     "gear": ["bridle", "saddle", "saddle cloth"],
#     "origin": ["norse"],
#     "pose": ["striding at a fast walk on eight legs"],
#     "race": ["sleipnir"],
#     "role": ["steed of odin"],
#     "weapons": ["hooves"]}}
#  ]}
# ///
