"""Weasel (#1089), Tiny beast on a 25 mm base: pop goes the weasel. It has thrown the clown out of a jack-in-the-box, put on the
clown's cap and ruff and shoots up in front of the open lid, both forepaws flung out for applause.

- Weasel: long slim body in an S out of the box, flat head with small round ears, mouth open in a grin; short pointed locks, shorter on
  throat and belly; pads on the open palms, a hind foot on the rim, the tail over the side of the box.
- Box: POP on the front, a diamond on each other side, a crank, a sunburst inside the lid.
- Clown: a wooden head and trunk on a spring, bald but for one hair, hands on its hips, scowling.
- Ground: worn planks with a toy block, a spinning top and a ball.

The weasel is shown over life size so that it prints.

Statistics: name, size and hit points (HP 1) from the SRD 5.1 (Wizards of the Coast, CC-BY-4.0); the SRD 5.2 gives the same. The sculpt
is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Weasel", "diam": 25.0, "size": "S", "height": 17.2, "color": (150, 106, 70)}
TAGS = {"category": "monster", "race": "weasel", "creature_type": "beast", "role": "trickster", "armor": "none",
        "weapons": ["bite"], "gear": ["jester cap", "ruff", "jack-in-the-box"],
        "features": ["long body", "fur", "clown on a spring", "toy block", "spinning top", "ball"],
        "pose": "springing out of a jack-in-the-box in the clown's cap, forepaws flung out for applause"}
INFO = {}


def build():
    return rustmodel.build("weasel", INFO)  # dnd-models/src/models/weasel.rs


def measure_height(m):
    """Crown of the head above the base top (the horns of the cap are higher)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/weasel.py",
#  "items": [
#   {"id": "detail:weasel", "name": "Weasel", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 17.2, "hp": 1, "armor_class": 13, "challenge": 0.0, "stat_block": "Weasel (SRD 5.1)", "engraved": "HP 1",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["forest", "grassland", "hills", "urban"],
#     "features": ["ball", "clown on a spring", "fur", "long body", "spinning top", "toy block"],
#     "gear": ["jack-in-the-box", "jester cap", "ruff"],
#     "pose": ["springing out of a jack-in-the-box in the clown's cap, forepaws flung out for applause"],
#     "race": ["weasel"],
#     "role": ["trickster"],
#     "weapons": ["bite"]}}
#  ]}
# ///
