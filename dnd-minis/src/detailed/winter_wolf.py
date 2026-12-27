"""Winter Wolf, Large, 50 mm base: a huge, shaggy, frost-white wolf of the frozen north stalking over a
snowfield, its breath a billowing cone of freezing mist pouring from its jaws and spreading over the snow,
icicles hanging thick from its ruff, jaw and belly, its eyes glowing ice, the snow around it crusted with
jagged ice and the bones of an earlier kill.

Body: the Wolf (`wolf.build(body_only=True)`: its torso, legs, paws, tail, head, ears and its full
directional lock fur), with a longer, shaggier winter coat and a bigger ruff and mane (its `coat` and
`ruff` multipliers), built in the 25 mm frame and scaled x1.9 onto the 50 mm base, like the Androsphinx.
Eyes: the sockets deepened into the skull, with a bead of glowing ice set in each. The upper fangs are
enlarged. Frost: large icicles hanging off the ruff, bib, jaw and belly fur, with frost clumping the fur
tips. The freezing breath is a billowing cone of mist (a `Func` cone flaring as it falls, churned by noise,
wound with soft swirls and studded with frost crystals) pouring from the jaws onto the snow, where it
pools and throws out frost spears.

Base: a layer of wind-crusted snow over the base, trodden with paw prints, with soft drifts, jagged ice
shards, frozen ribs and the skull of a kill.

Engraved HP 75 (SRD 5.1 Winter Wolf).

Conventions: millimetres, Z up, the wolf faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Winter Wolf", "diam": 50.0, "size": "L", "height": 34.0, "color": (226, 232, 238)}
TAGS = {"category": "monster", "race": "winter wolf", "creature_type": "monstrosity", "role": "hunter",
        "weapons": ["bite", "cold breath"], "gear": [], "armor": "none",
        "features": ["shaggy fur", "icicles", "frost breath", "fangs"], "pose": "stalking, breathing frost"}
INFO = {}


def build():
    return rustmodel.build("winter_wolf", INFO)  # dnd-models/src/models/winter_wolf.rs


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/winter_wolf.py",
#  "items": [
#   {"id": "detail:winter_wolf", "name": "Winter Wolf", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/winter_wolf.jpg", "hp": 75, "armor_class": 13, "challenge": 3.0, "stat_block": "Winter Wolf (SRD 5.1)", "engraved": "HP 75",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["cold", "piercing"],
#     "environment": ["arctic"],
#     "features": ["fangs", "frost breath", "icicles", "shaggy fur"],
#     "immunity": ["cold"],
#     "pose": ["stalking, breathing frost"],
#     "race": ["winter wolf"],
#     "role": ["hunter"],
#     "weapons": ["bite", "cold breath"]}}
#  ]}
# ///
