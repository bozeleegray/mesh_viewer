"""Giant Hyena (#1089), Large beast on a 50 mm base: as long as it laughs, it does not eat. A halfling bard reads to it from a joke
book for dear life.

- Hyena: on its haunches, head thrown back, jaws wide open, tongue out, eyes squeezed shut, tears on its cheeks; one forepaw on its
  aching belly, the other slaps its knee. High withers, bristly mane from the crown to the loins, blotched coat, round ears laid back,
  tufted tail.
- Bard: on a crate with knocking knees, ruff, beret and feather, a grin that is all teeth, a finger raised for the point; his eyes are on
  the hyena. The book has a laughing mask on its cover.
- Cub: does not find him funny. Bib with a bone on it, fork and knife in its fists, eyes half shut, a mouth as straight as a ruler.
- Base: trampled earth, an empty shield for a plate, the skull of the last comedian in its cap and bells, the ribs of something large,
  a bone, stones, grass.

Statistics: name, size and hit points (HP 45) from the SRD 5.1 (Wizards of the Coast, CC-BY-4.0); the SRD 5.2 gives the same. The sculpt
is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Hyena", "diam": 50.0, "size": "L", "height": 40.8, "color": (176, 142, 96)}
TAGS = {"category": "monster", "race": "hyena", "creature_type": "beast", "role": "predator", "armor": "none",
        "weapons": ["bite"], "gear": ["joke book", "crate", "shield", "knife and fork", "jester's cap"],
        "features": ["mane", "open jaws", "rounded ears", "spotted coat", "halfling bard", "cub", "skull"],
        "pose": "sitting with its head thrown back, laughing at a bard who jokes for his life"}
INFO = {}


def build():
    return rustmodel.build("giant_hyena", INFO)  # dnd-models/src/models/giant_hyena.rs


def measure_height(m):
    """Top of the raised nose above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_hyena.py",
#  "items": [
#   {"id": "detail:giant_hyena", "name": "Giant Hyena", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.8, "hp": 45, "armor_class": 12, "challenge": 1.0, "stat_block": "Giant Hyena (SRD 5.1)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["desert", "forest", "grassland", "hills"],
#     "features": ["cub", "halfling bard", "mane", "open jaws", "rounded ears", "skull", "spotted coat"],
#     "gear": ["crate", "jester's cap", "joke book", "knife and fork", "shield"],
#     "pose": ["sitting with its head thrown back, laughing at a bard who jokes for his life"],
#     "race": ["hyena"],
#     "role": ["predator"],
#     "weapons": ["bite"]}}
#  ]}
# ///
