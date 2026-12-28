"""Redcap, Small, 25 mm base: the murderous goblin of the ruined peel towers of the Scottish Borders, who keeps his cap
red by dipping it in the blood of travellers.

Detail pass, sculpted from scratch after the old descriptions (a short, thickset old man with long prominent teeth, skinny
fingers armed with talons like an eagle's, large eyes, grisly hair streaming down his shoulders, iron boots, a pikestaff
in his left hand and a red cap on his head):
- Pose: hunched, one iron boot stamped down on the helmet of his last victim, the pikestaff planted beside him and his
  free hand reaching out with its talons spread.
- Head: hooked nose, big sunken eyes under a knotted brow, a wide gape of long teeth, a jutting bearded chin, long ears,
  and stringy hair to the shoulders. The tall wool cap slumps to one side over a rolled brim, dripping down his brow.
- Clothes: a laced, ragged leather jerkin with split skirts, rolled shirt sleeves, creased breeches, a broad belt with
  a sheathed dirk and a ring of dungeon keys, and riveted iron boots of overlapping plates.
- Base: the threshold of the tower: cracked flagstones, a corner of coursed wall with a gun loop, a thistle, bones, and
  the skull of a Border reiver grinning out of his steel bonnet in a pool of blood.
In FDM the fingers, hair, teeth, keys and thistle are thicker and fewer.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Redcap", "diam": 25.0, "size": "S", "height": 17.0, "color": (150, 60, 52)}
TAGS = {"category": "monster", "race": "redcap", "creature_type": "fey", "role": "brute",
        "weapons": ["pike", "claws"], "gear": ["pointed cap", "iron boots", "jerkin", "dagger", "keys", "belt"], "armor": "leather",
        "features": ["pointed ears", "hooked nose", "long teeth", "talons", "long hair", "beard", "skull", "ruined wall"],
        "pose": "boot on a victim's helmet, pike planted, talons reaching"}
INFO = {}


def build():
    return rustmodel.build("redcap", INFO)  # dnd-models/src/models/redcap.rs


def measure_height(m):
    """Top of the skull above the base top (cap and pike excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/redcap.py",
#  "items": [
#   {"id": "detail:redcap", "name": "Redcap", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/redcap.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["fey"],
#     "environment": ["ruins"],
#     "features": ["beard", "hooked nose", "long hair", "long teeth", "pointed ears", "ruined wall", "skull", "talons"],
#     "gear": ["belt", "dagger", "iron boots", "jerkin", "keys", "pointed cap"],
#     "origin": ["britannic", "scottish"],
#     "pose": ["boot on a victim's helmet, pike planted, talons reaching"],
#     "race": ["redcap"],
#     "role": ["brute"],
#     "weapons": ["claws", "pike"]}}
#  ]}
# ///
