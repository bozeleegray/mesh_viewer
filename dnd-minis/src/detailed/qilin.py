"""Qilin, Large, 50 mm base: the auspicious beast of Chinese legend, which appears when a sage is born and is so
gentle that it walks on clouds rather than bend a blade of grass. It steps out of a bank of cloud over a meadow, one
fore hoof raised, head turned, beside the jade book it brought to the house of Confucius.

Body: lofted sections (`Loft`) for a deer's barrel and arched neck, with separate muscles over the shoulder, haunch
and gaskin, slender legs and cloven hooves with dewclaws.
Scales (`_scales`): centres spread evenly over the skin by repulsion, each a tilted fish scale lying along a flow
field (down the neck, back along the body, down the limbs), so they overlap and follow every muscle. Broad plates run
down the throat and under the belly.
Head: a dragon's, short and broad: open jaws with fangs and a curled tongue, a bulbous nose, flaming brows, spiral
curls on the cheeks, long whiskers, a beard and branching antlers. It is meshed on a finer grid and set into the rest.
Fire: every tongue is a flat, S-curved blade (`_lock`): the mane, the plumes at shoulder, stifle and hock, and the
tail, carried high and ending in a fan of separate flames.

Base: ruyi clouds, each a coiled volute (`_volute`), linked by streamers into one bank under the hooves; round it a
meadow of upright grass, flowers, lingzhi mushrooms and the book of jade slips.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Qilin", "diam": 50.0, "size": "L", "height": 33.9, "color": (196, 162, 84)}
TAGS = {"category": "monster", "race": "qilin", "creature_type": "celestial", "role": "omen",
        "weapons": ["antlers", "hooves", "fire"], "gear": ["jade book"], "armor": "none",
        "features": ["antlers", "dragon head", "scales", "whiskers", "beard", "flames", "cloven hooves", "clouds", "lingzhi"],
        "pose": "stepping over clouds, fore hoof raised, head turned"}
INFO = {}


def build():
    return rustmodel.build("qilin", INFO)  # dnd-models/src/models/qilin.rs


def measure_height(m):
    """Top of the skull above the base top (antlers and mane excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/qilin.py",
#  "items": [
#   {"id": "detail:qilin", "name": "Qilin", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.9, "preview": "dnd-minis/previews/detail/qilin.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["grassland"],
#     "features": ["antlers", "beard", "clouds", "cloven hooves", "dragon head", "flames", "lingzhi", "scales", "whiskers"],
#     "gear": ["jade book"],
#     "origin": ["chinese"],
#     "pose": ["stepping over clouds, fore hoof raised, head turned"],
#     "race": ["qilin"],
#     "role": ["omen"],
#     "weapons": ["antlers", "fire", "hooves"]}}
#  ]}
# ///
