"""Tiger (new monster, #1089), Large, 50 mm base: a tiger stalking down off a fallen temple column, belly low, one forepaw
lifted in mid-step, straight at whoever is looking.

- Pose: the right hind paw still on the column, the left one behind it, the right forepaw on the paving, the left one
  reaching. The shoulder blades stand above the back line, the head hangs low between them, the tail rises in an S.
- Coat: short directional fur with the stripes cut into it. Every stripe is measured along the limb it crosses: bands that
  start at the spine and thin out toward the belly, rings round the legs and the tail, bars over the brow and the cheeks.
- Head meshed on a finer grid: the big-cat skull of the Panther at twice its size, a broad nose, a snarl that shows the
  canines, round ears with the pale spot on the back, a cheek ruff and a chin tuft.
- Base: jungle-temple paving, broken open by roots; the fluted column with its capital and a snapped end, creeper leaves,
  ferns, and what is left of the last visitor: a crested helmet and a snapped spear.
In FDM the stripes are wider, the fur is shallower, and the fluting, the leaves and the ferns are coarser.

Engraved HP 37 (SRD 5.1 Tiger; SRD 5.2 has HP 30).

Conventions: millimeters, Z up, z = 0 at the base top, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Tiger", "diam": 50.0, "size": "L", "height": 18.0, "color": (206, 132, 60)}
TAGS = {"category": "monster", "race": "tiger", "creature_type": "beast", "role": "ambusher",
        "weapons": ["bite", "claws"], "gear": ["helmet", "broken spear"], "armor": "none",
        "features": ["stripes", "snarl", "cheek ruff", "long tail", "fallen column", "ferns"],
        "pose": "stalking down off a fallen temple column, one forepaw lifted"}
TOP = None


def build():
    global TOP
    info = {}
    m = rustmodel.build("tiger", info)  # dnd-models/src/models/tiger.rs
    TOP = info["height"]
    return m


def measure_height(m):
    """Top of the shoulder blades above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tiger.py",
#  "items": [
#   {"id": "detail:tiger", "name": "Tiger", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/tiger.jpg", "hp": 37, "armor_class": 12, "challenge": 1.0, "stat_block": "Tiger (SRD 5.1)", "engraved": "HP 37",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["forest", "grassland", "jungle"],
#     "features": ["cheek ruff", "fallen column", "ferns", "long tail", "snarl", "stripes"],
#     "gear": ["broken spear", "helmet"],
#     "pose": ["stalking down off a fallen temple column, one forepaw lifted"],
#     "race": ["tiger"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
