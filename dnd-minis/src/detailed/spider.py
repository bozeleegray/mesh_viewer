"""Spider (#1094), Tiny beast on a 25 mm base: it knits its own socks. Six feet are done, the seventh sock is on the needles.

- Spider: sits on a cotton reel wound with its own silk, in spectacles that rest on its jaws. Two large eyes look down at the work, four
  small ones behind them; palps steady the knitting; chevrons on the abdomen, spinnerets with the thread running down to the reel.
- Socks: six on its feet, no pair alike (rows, bands, diamonds); the seventh, knitted from the toe up, on two dressmaker's pins.
- Fly: tied up to the chest in yarn, it has to hold the skein between its forelegs. It has given up.
- Ground: floorboards, the ball of yarn with a button leaning on it, two spiderlings in knitted caps.

The spider is shown well over life size so that its legs print.

Statistics: name, size and hit points (HP 1) from the SRD 5.1 and 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an original
design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Spider", "diam": 25.0, "size": "S", "height": 12.7, "color": (120, 92, 74)}
TAGS = {"category": "monster", "race": "spider", "creature_type": "beast", "role": "vermin", "armor": "none",
        "weapons": ["bite"], "gear": ["knitting needles", "spectacles", "socks", "yarn", "cotton reel", "button"],
        "features": ["eight legs", "fangs", "spinnerets", "fly", "spiderlings"],
        "pose": "sitting on a cotton reel, knitting its seventh sock while a tied-up fly holds the yarn"}
INFO = {}


def build():
    return rustmodel.build("spider", INFO)  # dnd-models/src/models/spider.rs


def measure_height(m):
    """Crown of the head between the eyes above the base top (the knees of the raised legs excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/spider.py",
#  "items": [
#   {"id": "detail:spider", "name": "Spider", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 12.7, "hp": 1, "armor_class": 12, "challenge": 0.0, "stat_block": "Spider (SRD 5.1)", "engraved": "HP 1",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["forest", "ruins", "underdark", "urban"],
#     "features": ["eight legs", "fangs", "fly", "spiderlings", "spinnerets"],
#     "gear": ["button", "cotton reel", "knitting needles", "socks", "spectacles", "yarn"],
#     "pose": ["sitting on a cotton reel, knitting its seventh sock while a tied-up fly holds the yarn"],
#     "race": ["spider"],
#     "role": ["vermin"],
#     "weapons": ["bite"]}}
#  ]}
# ///
