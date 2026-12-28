"""Akashita, Medium, 25 mm base: the red tongue of Japanese folklore (Toriyama Sekien), a hairy, clawed beast that
looms out of a black cloud over the sluice gate of a rice field. The tale tells of a quarrel over irrigation water, and
of the akashita that came to guard the gate.

Second detail pass, sculpted from scratch. The storm cloud boils up behind the gate as a stack of scroll-carved billows,
and the beast bursts out of it: a huge shaggy head with its jaws wide open, one clawed hand raised to strike, the other
clamped on the top beam of the gate. The long, broad tongue rolls out over the gate, down to the channel, and laps up
the water, its tip curled. A lightning bolt strikes the paddy on its right. On its left the farmer who came to steal the
water has fled, and has left his straw hat and his hoe on the bank.

Built as one signed-distance field; z = 0 is the top of the base.

Base: two flooded rice paddies with earth banks, either side of a stone-lined channel.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Akashita", "diam": 25.0, "size": "M", "height": 25.9, "color": (128, 118, 134)}
TAGS = {"category": "monster", "race": "akashita", "creature_type": "fey", "role": "sluice guardian",
        "weapons": ["claws"], "gear": [], "armor": "none",
        "features": ["storm cloud", "thundercloud swirls", "lightning bolt", "red tongue", "shaggy face",
                     "matted mane", "sluice gate", "flooded rice paddies", "rice seedlings", "straw hat", "hoe"],
        "pose": "bursting from a cloud over a sluice gate, claws raised, tongue lapping the channel"}
INFO = {}


def build():
    return rustmodel.build("akashita", INFO)  # dnd-models/src/models/akashita.rs


def measure_height(m):
    """Top of the storm cloud above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/akashita.py",
#  "items": [
#   {"id": "detail:akashita", "name": "Akashita", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.9, "preview": "dnd-minis/previews/detail/akashita.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["grassland", "water"],
#     "features": ["flooded rice paddies", "hoe", "lightning bolt", "matted mane", "red tongue", "rice seedlings", "shaggy face", "sluice gate", "storm cloud", "straw hat", "thundercloud swirls"],
#     "origin": ["japanese"],
#     "pose": ["bursting from a cloud over a sluice gate, claws raised, tongue lapping the channel"],
#     "race": ["akashita"],
#     "role": ["sluice guardian"],
#     "weapons": ["claws"]}}
#  ]}
# ///
