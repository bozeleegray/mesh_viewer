"""Green Ooze (#72): viscous blob with pseudopods and drips, bubbles and craters,
a partially dissolved skull, ribs and femur, a sword sunk in it, and a puddle on a flagstone base.

Realism pass: the mound slumps under its own weight, its lower flanks bulging out in sag lobes over a wide
meniscus skirt on the puddle; each pseudopod is one seamless tube that necks before its tip, where the slime
gathers into a heavy drooping drop; a strand hangs from the raised pseudopod into a drop; drips are rivulets
that follow the surface down the flanks and end in a drop; bubbles are low blisters still under a skin of
slime, and burst craters have a rolled rim."""
from detailkit import rustmodel

META = {"name": "Green Ooze", "diam": 25.0, "size": "M", "height": 17.0, "color": (128, 160, 104)}
TAGS = {"category": "monster", "race": "green ooze", "creature_type": "ooze", "role": "monster",
        "weapons": ["sword"], "gear": ["skull", "ribs", "femur"], "armor": "none", "features": ["pseudopods", "drips",
        "bubbles"], "pose": "blob"}
INFO = {}


def build():
    return rustmodel.build("ooze", INFO)  # dnd-models/src/models/ooze.rs


def measure_height(m):
    """Height of the ooze itself above the base top (the sword hilt may extend above)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ooze.py",
#  "items": [
#   {"id": "detail:ooze", "name": "Green Ooze", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/ooze.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["ooze"],
#     "environment": ["ruins"],
#     "features": ["bubbles", "drips", "pseudopods"],
#     "gear": ["femur", "ribs", "skull"],
#     "pose": ["blob"],
#     "race": ["green ooze"],
#     "role": ["monster"],
#     "weapons": ["sword"]}}
#  ]}
# ///
