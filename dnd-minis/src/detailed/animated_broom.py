"""Animated Broom, Small (on a 25 mm base): a besom that was told to fetch water and never told to stop.

Detail pass, sculpted from scratch after Goethe's ballad "Der Zauberlehrling" (1797), in which the broom is given a head
and two legs and carries water until the house is flooded, and the apprentice, who has forgotten the word, splits it with
an axe and gets two brooms:
- Broom: striding down the cellar steps on two legs, into which its twigs have parted; a crooked ash handle with grain,
  knots and a scowl of knotholes in its burl; two arms of twisted twigs heave a stave bucket over and empty it.
- Hatchet: still stuck in the back of the handle, for all the good it did.
- The chip it struck off: a second, knee-high broom, already on its way down with a cup of water.
- Apprentice: a gnome up to his chest in the flood, one hand up against the water, looking for the word in the book.

Base: two worn stone steps running down into the flood, rings of ripples and a splash where the water lands, a mouse
in a floating bowl and a bobbing flask.

Sources: Small construct (animated object), habitat urban, as listed for the 2024 Monster Manual by aidedd.org.
The sculpt is original. No stat block in SRD 5.1 or SRD 5.2, so the base carries the name only.

Conventions: millimetres, z = 0 at the base top, the broom walks toward -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Animated Broom", "diam": 25.0, "size": "S", "height": 29.1, "color": (176, 146, 108)}
TAGS = {"category": "monster", "race": "animated broom", "creature_type": "construct", "role": "guardian",
        "weapons": ["broomstick"], "gear": ["bucket", "hatchet", "spellbook"], "armor": "none",
        "features": ["animated object", "twigs", "twig arms", "knothole face", "flood", "gnome apprentice", "second broom",
                     "mouse"],
        "pose": "striding down cellar steps, emptying a bucket over the sorcerer's apprentice"}
INFO = {}


def build():
    return rustmodel.build("animated_broom", INFO)  # dnd-models/src/models/animated_broom.rs


def measure_height(m):
    """Top of the handle above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/animated_broom.py",
#  "items": [
#   {"id": "detail:animated_broom", "name": "Animated Broom", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 29.1, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["urban"],
#     "features": ["animated object", "flood", "gnome apprentice", "knothole face", "mouse", "second broom", "twig arms", "twigs"],
#     "gear": ["bucket", "hatchet", "spellbook"],
#     "pose": ["striding down cellar steps, emptying a bucket over the sorcerer's apprentice"],
#     "race": ["animated broom"],
#     "role": ["guardian"],
#     "weapons": ["broomstick"]}}
#  ]}
# ///
