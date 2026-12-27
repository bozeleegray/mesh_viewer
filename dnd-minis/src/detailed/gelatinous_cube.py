"""Gelatinous Cube (new monster), Large, 50 mm base. A ten-foot cube of transparent jelly sliding
down a dungeon corridor; on a solid print the transparency is told by what it has swallowed, which
shows where it breaks the faces.

Body: a cube about 33 mm on a side with softly rounded edges and a smooth, slightly domed top. Its faces wobble:
a bulge at the lower third and a few broad sag lobes on each (`Sag`), over a slumped foot. Wide, low blisters of
trapped air, singly and in clusters, two burst craters on top, and a dozen slime rivulets of uneven length, each one
smooth tapering tube that swells into its drop (`_drip`).

Engulfed, the jelly drawn up round each in a raised lip (`_ring`) or a concave flare (`_cusp`): a human skull in the
front face; a longsword driven in from the top and a dead torch; a goblin's round shield and a dagger in the left
face; a great helm in the back face; a femur, and a spine and ribs dimly raising the skin of the right face, their
lowest ribs breaking it; coins.

Base: flagstone (a dungeon corridor), a slime sheet with a beaded edge round the cube and a dissolving boot in it, and
behind the cube a pitted channel etched into the stones with strings of slime in it. Engraved HP 84 (SRD 5.1
Gelatinous Cube).

Scale: a ten-foot cube is two squares, 50.8 mm, on the 1 in grid. This one is under-scale on purpose: 33 mm leaves
room for the slime and the protruding items inside the round 50 mm base that the other Large monsters use. At 34 mm
above the base it still tops a 28-32 mm figure. A full-size cube would need a 2x2 square base, which the kit does not have.

Conventions: millimetres, Z up, the cube advances toward -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gelatinous Cube", "diam": 50.0, "size": "L", "height": 38.0, "color": (150, 178, 160)}
TAGS = {"category": "monster", "race": "gelatinous cube", "creature_type": "ooze", "role": "monster",
        "weapons": ["sword"], "gear": ["skull", "shield", "helmet", "dagger", "torch", "femur", "ribs", "coins", "boot"], "armor": "none",
        "features": ["engulfed items", "drips", "bubbles", "slime puddle", "acid-etched trail"], "pose": "sliding"}
INFO = {}


def build():
    return rustmodel.build("gelatinous_cube", INFO)  # dnd-models/src/models/gelatinous_cube.rs


def measure_height(m):
    """Top of the jelly above the base top (sword hilt excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gelatinous_cube.py",
#  "items": [
#   {"id": "detail:gelatinous_cube", "name": "Gelatinous Cube", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 38.0, "preview": "dnd-minis/previews/detail/gelatinous_cube.jpg", "hp": 84, "armor_class": 6, "challenge": 2.0, "stat_block": "Gelatinous Cube (SRD 5.1)", "engraved": "HP 84",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "damage": ["acid"],
#     "environment": ["caves", "plane-of-water", "ruins", "sewer", "underdark", "water"],
#     "features": ["acid-etched trail", "bubbles", "drips", "engulfed items", "slime puddle"],
#     "gear": ["boot", "coins", "dagger", "femur", "helmet", "ribs", "shield", "skull", "torch"],
#     "pose": ["sliding"],
#     "race": ["gelatinous cube"],
#     "role": ["monster"],
#     "weapons": ["sword"]}}
#  ]}
# ///
