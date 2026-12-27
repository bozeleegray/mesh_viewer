"""Shadow Demon, Medium, 25 mm base: a winged demon of living darkness, crouched on a broken column and reaching
down to pinch out the last lantern.

It squats on the jagged stump, talons hooked over its edge, ragged wings raised. The right arm, too long for the body,
reaches down past the knees to the lantern's flame, which is dragged upward toward the claws; the left claw is lifted
high and open. Smoke peels off its back and heels and coils down the column, and the tail hangs behind it.

Head: a long, narrow skull with a split grin of needle teeth, hollow sockets with an ember in each, long horns swept
back and a pair of small ones under them.
Body: starved, with a ribbed chest, a pinched waist, a knobbed spine and digitigrade legs.
Wings: `imp.Panel` webs between an arm and three fingers, the free edges deeply torn.

Base (flagstone): the fluted column stump with its fallen capital and a drum, the lantern standing on a low block, and
the broken sword of whoever carried it.

No SRD stat block, so the base is engraved with the name only. The pose and scene are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Shadow Demon", "diam": 25.0, "size": "M", "height": 24.0, "color": (92, 80, 116)}
TAGS = {"category": "monster", "race": "shadow demon", "creature_type": "fiend", "role": "ambusher",
        "weapons": ["claws", "fangs"], "gear": ["lantern", "broken column", "broken sword"], "armor": "none",
        "features": ["wings", "horns", "tail", "smoke", "wisps", "eye embers", "claws", "digitigrade"],
        "pose": "crouched on a broken column, reaching down to snuff a lantern"}
INFO = {}


def build():
    return rustmodel.build("shadow_demon", INFO)  # dnd-models/src/models/shadow_demon.rs


def measure_height(m):
    """Top of the skull, without the horns or wings, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shadow_demon.py",
#  "items": [
#   {"id": "detail:shadow_demon", "name": "Shadow Demon", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss"],
#     "features": ["claws", "digitigrade", "eye embers", "horns", "smoke", "tail", "wings", "wisps"],
#     "gear": ["broken column", "broken sword", "lantern"],
#     "pose": ["crouched on a broken column, reaching down to snuff a lantern"],
#     "race": ["shadow demon"],
#     "role": ["ambusher"],
#     "weapons": ["claws", "fangs"]}}
#  ]}
# ///
