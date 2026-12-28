"""Ankylosaurus (#1091), Huge in the SRD, on the 50 mm Large base like the other Huge figures: a living fortress at the
end of its swing, the tail club buried in a dead tree that it has just snapped in two.

- Body: very broad and low, a flattened barrel on four short, bent, wide-set legs.
- Armour: rows of keeled oval plates across the back (`plate`), growing toward the flanks, where they become flat
  triangular spikes; two half-rings of larger keeled plates over the neck; pairs of spikes down the tail.
- Head: broad and triangular, tiled with bony plates, with two horns at the back corners of the skull and two at the
  cheeks, hooded eyes, nostrils at the sides and a blunt, toothless beak; it is turned toward its left.
- Tail: thick at the root, then a stiff handle grooved by tendons, ending in a club of two great lobes and a
  smaller end knob. The club leans on the tree, which also holds it up in the print.
- Ground: the splintered stump, the top of the trunk where it fell, wood chips, ferns and a predator's tracks.

Statistics: name, size and hit points (HP 68) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ankylosaurus", "diam": 50.0, "size": "L", "height": 17.0, "color": (134, 112, 84)}
TAGS = {"category": "monster", "race": "ankylosaurus", "creature_type": "beast", "role": "armored grazer",
        "weapons": ["tail club"], "gear": [], "armor": "none",
        "features": ["tail club", "keeled armor plates", "flank spikes", "horned skull", "beak", "scaly hide",
                     "snapped tree", "fallen log", "ferns", "predator tracks"],
        "pose": "low and braced, head turned to its left, tail club smashed into a dead tree"}
INFO = {}


def build():
    return rustmodel.build("ankylosaurus", INFO)  # dnd-models/src/models/ankylosaurus.rs


def measure_height(m):
    """Top of the armour over the hips above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ankylosaurus.py",
#  "items": [
#   {"id": "detail:ankylosaurus", "name": "Ankylosaurus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 17.0, "hp": 68, "armor_class": 15, "challenge": 3.0, "stat_block": "Ankylosaurus (SRD 5.2)", "engraved": "HP 68",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest", "jungle"],
#     "features": ["beak", "fallen log", "ferns", "flank spikes", "horned skull", "keeled armor plates", "predator tracks", "scaly hide", "snapped tree", "tail club"],
#     "pose": ["low and braced, head turned to its left, tail club smashed into a dead tree"],
#     "race": ["ankylosaurus"],
#     "role": ["armored grazer"],
#     "weapons": ["tail club"]}}
#  ]}
# ///
