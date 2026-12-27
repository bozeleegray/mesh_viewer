"""Gremlin, Small, 25 mm base: the machine-wrecking imp of the aviators' folklore sits on the propeller of a crashed
aeroplane and saws through the blade between itself and the hub, grinning at whoever is watching.

Gremlin: pot-bellied and spindly, in the pilot's flying helmet, goggles and scarf; pointed bat ears with ribs and a
scalloped edge, wide eyes, a hooked nose, a crescent grin with two rows of teeth, a tool belt, a looped tail with a
spade. One foot swings free, the other stands on the toolbox; the left hand holds on to the end of the blade.
Machine: a radial engine with seven finned cylinders, rocker boxes, push rods and an exhaust ring, dug into the earth;
a wooden propeller with one whole blade and one snapped off.

Base (earth): soil thrown up round the engine, sawdust under the cut, toolbox, landing wheel, spanner, nuts and bolts.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gremlin", "diam": 25.0, "size": "S", "height": 17.9, "color": (106, 128, 90)}
TAGS = {"category": "monster", "race": "gremlin", "creature_type": "fey", "role": "saboteur",
        "weapons": ["saw", "claws"], "gear": ["flying helmet", "goggles", "scarf", "tool belt", "saw", "toolbox"],
        "armor": "none",
        "features": ["bat ears", "goggles", "grin", "needle teeth", "tail", "claws", "radial engine", "propeller",
                     "wheel"],
        "pose": "sitting on a propeller, sawing off the blade it sits on"}
INFO = {}


def build():
    return rustmodel.build("gremlin", INFO)  # dnd-models/src/models/gremlin.rs


def measure_height(m):
    """Top of the head above the base top (ears excluded)."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gremlin.py",
#  "items": [
#   {"id": "detail:gremlin", "name": "Gremlin", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 17.9, "preview": "dnd-minis/previews/detail/gremlin.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["laboratory"],
#     "features": ["bat ears", "claws", "goggles", "grin", "needle teeth", "propeller", "radial engine", "tail", "wheel"],
#     "gear": ["flying helmet", "goggles", "saw", "scarf", "tool belt", "toolbox"],
#     "origin": ["britannic"],
#     "pose": ["sitting on a propeller, sawing off the blade it sits on"],
#     "race": ["gremlin"],
#     "role": ["saboteur"],
#     "weapons": ["claws", "saw"]}}
#  ]}
# ///
