"""Shojo, Medium, 25 mm base: the red-haired sea sprites of Japanese folklore and Noh theatre, ape-like beings with
bright red faces and long flowing red hair who live in the sea and love sake above all; an honest man's bottomless
sake jar is their gift. A shojo dances on a wave-washed rock beside a great sake jar, red hair streaming down its
back, a ladle raised to its laughing lips, its other hand fanning, the waves curling round the rock.

Built directly as one signed-distance field in the 25 mm frame: a rock in a low sea swell, ringed by Hokusai-style
crests (sheets that rise, roll over a deep hollow and curl down, their lips breaking into claw-like fingers of foam,
with beads of spray); the shojo: an ape-like figure with a furred rim round its red face, a heavy brow and muzzle,
laughing eyes and a broad smile, long shaggy arms and legs with gripping feet, in a short kimono with an obi and wide
hanging sleeves, patterned in the Noh karaori manner with raised roundels and lozenges and gold-banded sleeves; the
ladle is lifted to the corner of its mouth so the smile reads from the front, a fan held high in the other hand; the
mane parts into three broad wind-swept tresses that stream back and out to its right and pool over the rock; a big
glazed sake jar with a lid and a rope tie.

Base (rocky): a wave-washed shore rock.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Shojo", "diam": 25.0, "size": "M", "height": 15.0, "color": (190, 70, 60)}
TAGS = {"category": "monster", "race": "shojo", "creature_type": "fey", "role": "sea sprite",
        "weapons": [], "gear": ["sake ladle", "fan", "sake jar"], "armor": "none",
        "features": ["long red hair", "wind-swept mane", "ape-like", "furred face", "long arms", "karaori kimono", "sake", "curling waves"],
        "pose": "dancing on a rock with a sake ladle"}
INFO = {}


def build():
    return rustmodel.build("shojo", INFO)  # dnd-models/src/models/shojo.rs


def measure_height(m):
    """Top of its head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shojo.py",
#  "items": [
#   {"id": "detail:shojo", "name": "Shojo", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["coast", "water"],
#     "features": ["ape-like", "curling waves", "furred face", "karaori kimono", "long arms", "long red hair", "sake", "wind-swept mane"],
#     "gear": ["fan", "sake jar", "sake ladle"],
#     "origin": ["japanese"],
#     "pose": ["dancing on a rock with a sake ladle"],
#     "race": ["shojo"],
#     "role": ["sea sprite"]}}
#  ]}
# ///
