"""Curupira, Small, 25 mm base: the flame-haired guardian of the forest, storming down off a felled tree with the
woodcutter's axe snapped in two in its fists. Tupi-Guarani (Brazilian, Latin American) folklore.

Detail pass, sculpted from scratch:
- Feet: turned backwards, as in the tales: heels to the front, toes behind. One foot grips the log, the other has
  landed in front of it, and the tracks behind the log point back the way it came.
- Pose: lunging down off the trunk, one fist raised with the head of the axe, the other low with the splintered haft.
- Head: a mane of flames blown up and back, long pointed ears, a glare under a heavy brow, a broad nose and a wide grin
  of pointed teeth (to paint green or blue).
- Body: small and wiry, with shaggy forearms and calves, a skirt of overlapping leaves on a vine belt, a necklace of seeds
  and jaguar teeth, and macaw feathers tied round the arm.
- Base: the felled trunk with bark, growth rings and the axe's notch, bracket fungi, a liana and a fern, a tortoise,
  and the offerings hunters leave: a bottle of cachaca and a coil of rope tobacco.
In FDM the flames, fingers, teeth, leaves and feathers are thicker and fewer, and the small beads and veins are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Curupira", "diam": 25.0, "size": "S", "height": 19.8, "color": (150, 92, 62)}
TAGS = {"category": "monster", "race": "curupira", "creature_type": "fey", "role": "forest guardian",
        "weapons": ["broken axe"], "gear": ["leaf skirt", "tooth necklace", "feather armband"], "armor": "none",
        "features": ["backward feet", "flaming hair", "red hair", "pointed ears", "pointed teeth", "felled log", "axe",
                     "tortoise", "tobacco", "bottle", "footprints", "fern"],
        "pose": "lunging off a felled tree, snapped axe in both fists"}
INFO = {}


def build():
    return rustmodel.build("curupira", INFO)  # dnd-models/src/models/curupira.rs


def measure_height(m):
    """Top of the skull above the base top (flames excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/curupira.py",
#  "items": [
#   {"id": "detail:curupira", "name": "Curupira", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.8, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "jungle"],
#     "features": ["axe", "backward feet", "bottle", "felled log", "fern", "flaming hair", "footprints", "pointed ears", "pointed teeth", "red hair", "tobacco", "tortoise"],
#     "gear": ["feather armband", "leaf skirt", "tooth necklace"],
#     "origin": ["latin american"],
#     "pose": ["lunging off a felled tree, snapped axe in both fists"],
#     "race": ["curupira"],
#     "role": ["forest guardian"],
#     "weapons": ["broken axe"]}}
#  ]}
# ///
