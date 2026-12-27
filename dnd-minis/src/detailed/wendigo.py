"""Wendigo, Medium, 25 mm base: the starved winter hunter of Algonquian folklore, leaning out from behind a dead tree
over the snow where its last victim went under.

Detail pass: a starved body in place of a smooth mannequin.
- Trunk: a rib cage of separate ribs meeting a breastbone under tight skin, a belly drawn in to the spine, sharp hip
  bones and shoulder blades, and a ridge of vertebrae down the stooped back.
- Limbs: over-long, stringy arms and legs with bony joints and sinew; digitigrade legs on cloven hooves. The right hand
  reaches with hooked claws (`_open_hand`), the left is wrapped round the tree (`_grip_hand`).
- Head: a bare deer skull with ringed orbits, cheekbones, a long nasal opening, grinding teeth and a hanging jaw, under
  branching antlers with burrs (`_skull`, `_antler`).
- Coat: a shaggy mane round the neck and shoulders, ragged locks at the elbows, hips and hocks.

Base: wind-packed snow as one height field (`_snow`) with cloven tracks, a dead tree with bark and broken boughs, a
snowshoe standing in a drift and a frozen hand reaching out of the snow.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Wendigo", "diam": 25.0, "size": "M", "height": 28.0, "color": (150, 142, 128)}
TAGS = {"category": "monster", "race": "wendigo", "creature_type": "monstrosity", "role": "hunter",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["deer skull", "antlers", "emaciated", "ribs", "claws", "hooves", "digitigrade", "mane", "dead tree",
                     "snow", "snowshoe"], "pose": "leaning out from behind a dead tree, one clawed hand reaching"}
INFO = {}


def build():
    return rustmodel.build("wendigo", INFO)  # dnd-models/src/models/wendigo.rs


def measure_height(m):
    """Top of the skull above the base top (antlers excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wendigo.py",
#  "items": [
#   {"id": "detail:wendigo", "name": "Wendigo", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/wendigo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["arctic", "forest"],
#     "features": ["antlers", "claws", "dead tree", "deer skull", "digitigrade", "emaciated", "hooves", "mane", "ribs", "snow", "snowshoe"],
#     "origin": ["native american"],
#     "pose": ["leaning out from behind a dead tree, one clawed hand reaching"],
#     "race": ["wendigo"],
#     "role": ["hunter"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
