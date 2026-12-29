"""Silk Spinner (#1831), Medium drow on a 25 mm base, a new NPC: he draws the thread straight from the spider and has
eyes only for the spindle. The spider is patient. It has passed the time by spinning his legs in.

- Spinner: spindle held high in the left hand, the thread running over the hooks on his right fingertips; sleeveless
  robe crossed on the breast, sash with spools, white hair in a knot held by bone hairpins.
- Spider: the size of a cat, on a cushion, its back to him, both forefeet raised with the end of the thread.
- Base: cave floor with the spider's ledge, five cocoons, a bowl of moths, toadstools.

He belongs to the Spider-Silk Weaver (`village:ud_silk_weaver`). Engraved HP 4 (Commoner), the stand-in named in the
issue: SRD 5.1 says that commoners "include peasants, serfs, slaves, servants, pilgrims, merchants, artisans, and
hermits".

Conventions: millimeters, Z up, the base faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Silk Spinner", "diam": 25.0, "size": "M", "height": 23.6, "color": (112, 104, 138)}
TAGS = {"category": "npc", "race": "drow", "creature_type": "humanoid", "role": "silk spinner", "armor": "none",
        "weapons": ["none"], "gear": ["spindle", "finger hooks", "spools", "robe", "sash"], "features": ["spider",
        "cocoons", "bone hairpins", "legs wound in silk", "toadstools", "pointed ears"], "pose": "holding a spindle
        high and drawing thread from a spider"}
INFO = {}


def build():
    return rustmodel.build("silk_spinner", INFO)  # dnd-models/src/models/silk_spinner.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]
