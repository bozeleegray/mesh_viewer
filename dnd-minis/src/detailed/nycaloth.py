"""Nycaloth, Large, 50 mm base: a four-armed, bat-winged fiend for hire dropping onto a castle wall, greataxe overhead.

Body: a hulking, hunched trunk in pebbled scales, with belly plates and a row of spines from nape to tail. The upper
arms swing the axe over the head in both fists; the lower pair, set on the ribs under them, reach out with open claws.
Digitigrade legs: the right talons hook over the edge of a broken merlon, the left ones stand on the wall walk.
Head: a broad, short-muzzled hound's skull with a dropped, fanged jaw, deep eyes under a knotted brow, ragged ears and
horns that sweep out and forward.
Wings: `imp` panels between a heavy arm and three fingers, thrown up to brake the landing.
Axe: a double-bitted head with bevelled, crescent blades, a riveted socket, a spike, a wrapped haft and a spiked butt.

Base (flagstone): the wall walk, the merlon with its mortar courses, fallen blocks, and the defenders' standard,
snapped, its torn cloth lying over the rubble beside a dented shield.

No SRD stat block, so the base is engraved with the name only. The pose and scene are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Nycaloth", "diam": 50.0, "size": "L", "height": 46.0, "color": (98, 128, 84)}
TAGS = {"category": "monster", "race": "nycaloth", "creature_type": "fiend", "role": "mercenary shock trooper",
        "weapons": ["greataxe", "claws"], "gear": ["greataxe", "fallen standard", "shield", "broken merlon"], "armor": "none",
        "features": ["four arms", "bat wings", "horns", "fangs", "scales", "spines", "tail", "digitigrade"],
        "pose": "landing on a broken battlement, axe swung overhead"}
INFO = {}


def build():
    return rustmodel.build("nycaloth", INFO)  # dnd-models/src/models/nycaloth.rs


def measure_height(m):
    """Top of the skull, without the horns, wings or axe, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nycaloth.py",
#  "items": [
#   {"id": "detail:nycaloth", "name": "Nycaloth", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 46.0, "preview": "dnd-minis/previews/detail/nycaloth.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss", "nine-hells"],
#     "features": ["bat wings", "digitigrade", "fangs", "four arms", "horns", "scales", "spines", "tail"],
#     "gear": ["broken merlon", "fallen standard", "greataxe", "shield"],
#     "pose": ["landing on a broken battlement, axe swung overhead"],
#     "race": ["nycaloth"],
#     "role": ["mercenary shock trooper"],
#     "weapons": ["claws", "greataxe"]}}
#  ]}
# ///
