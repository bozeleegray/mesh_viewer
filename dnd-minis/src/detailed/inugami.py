"""Inugami, Medium, 25 mm base: the dog god of Japanese folklore (Shikoku and Kyushu). A dog was buried to the neck with food set just out
of its reach; when it was mad with hunger its head was struck off, and the skull, shut up in a jar and prayed to, bound
the dog's spirit to the family that did it. Here the jar has burst, and the first thing the spirit does is bring its paw
down on the food it was starved in front of.

Body: one loft (`loft.Loft`) that starts as a hound's chest and thins into smoke on its way back into the jar, with ribs,
spine, shoulder blades and hip bones showing; hind legs that fade out below the hock; ridges of smoke wound round the
column and tongues of it rising behind. Ruff, hackles and leg feathering are flat locks (`wisp`). The head is meshed on a finer
grid than the rest and set into it.

Base: the floorboards of the household shrine; smoke boiling over the lip of a hollow glazed jar broken open at the front, with the skull still inside
on its bed of ash; the straw rope with paper streamers that sealed it; a talisman lettered with the name; the splintered
offering tray with a grilled fish, a rice bowl and rice balls; potsherds.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Inugami", "diam": 25.0, "size": "M", "height": 21.0, "color": (190, 180, 160)}
TAGS = {"category": "monster", "race": "inugami", "creature_type": "undead", "role": "familiar spirit",
        "weapons": ["bite", "claws"], "gear": [], "armor": "none",
        "features": ["spectral hound", "starved", "raised hackles", "spirit smoke", "broken jar", "dog skull", "ofuda talisman",
                     "straw rope", "offering tray"],
        "pose": "bursting out of a jar, one paw smashing the offering tray"}
INFO = {}


def build():
    return rustmodel.build("inugami", INFO)  # dnd-models/src/models/inugami.rs


def measure_height(m):
    """Top of the skull above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/inugami.py",
#  "items": [
#   {"id": "detail:inugami", "name": "Inugami", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/inugami.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["temple"],
#     "features": ["broken jar", "dog skull", "offering tray", "ofuda talisman", "raised hackles", "spectral hound", "spirit smoke", "starved", "straw rope"],
#     "origin": ["japanese"],
#     "pose": ["bursting out of a jar, one paw smashing the offering tray"],
#     "race": ["inugami"],
#     "role": ["familiar spirit"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
