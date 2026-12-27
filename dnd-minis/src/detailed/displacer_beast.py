"""Displacer Beast, Large, 50 mm base: the six-legged hunting cat of the Feywild, never quite where it seems to be.

It has stepped up onto a fallen trunk, head low between its shoulder blades and jaws open. One tentacle is drawn up
over its back to strike, the other reaches out to its left. The arrows in the wood hit the place where it seemed
to stand; the archer's quiver lies spilled in front of the trunk.

- Body: long and gaunt, on six legs: forelegs and a second pair behind them, each with its own shoulder blade, triceps
  and forearm, and coiled hind legs. Ribs, spine knobs and a tucked belly show under a short, sleek coat.
- Tentacles (`_tentacle`): muscular, ringed on the underside, growing out of the shoulders, each ending in a
  leaf-shaped pad with a hooked rim and two rows of horny spikes on its gripping face.
- Head: the big-cat snarl (`lion.head_ops`) with long pointed ears laid flat.

Base (earth): a mossy trunk with furrowed bark, growth rings and a hollow at its broken ends, bracket fungus, a
part of a fairy ring of toadstools, stones, arrows and a quiver.

No SRD stat block: the base carries the name only. The sculpt is an original design.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Displacer Beast", "diam": 50.0, "size": "L", "height": 24.0, "color": (122, 116, 172)}
TAGS = {"category": "monster", "race": "displacer beast", "creature_type": "monstrosity", "role": "predator",
        "weapons": ["tentacles", "bite", "claws"], "gear": [], "armor": "none",
        "features": ["six legs", "shoulder tentacles", "spiked pads", "displacement", "fallen trunk", "toadstools"],
        "pose": "stepping onto a fallen trunk, tentacles raised"}
INFO = {}


def build():
    return rustmodel.build("displacer_beast", INFO)  # dnd-models/src/models/displacer_beast.rs


def measure_height(m):
    """Top of the shoulders above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/displacer_beast.py",
#  "items": [
#   {"id": "detail:displacer_beast", "name": "Displacer Beast", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/displacer_beast.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["feywild", "forest"],
#     "features": ["displacement", "fallen trunk", "shoulder tentacles", "six legs", "spiked pads", "toadstools"],
#     "pose": ["stepping onto a fallen trunk, tentacles raised"],
#     "race": ["displacer beast"],
#     "role": ["predator"],
#     "weapons": ["bite", "claws", "tentacles"]}}
#  ]}
# ///
