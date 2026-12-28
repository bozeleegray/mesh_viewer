"""Piercer, Medium, 25 mm base: a roper's young, which hides on cave ceilings in a shell with the look of a stalactite,
waits for something to walk beneath it and lets go.

Detail pass, sculpted from scratch:
- Pose: it has just landed on a goblin. The point has gone through the shield slung on the goblin's back and broken it in
  two; the goblin lies flat on its face underneath, tongue out, fingers dug into the floor, one leg kicked up.
- Shell: flowstone. Tiers of drips run down it and part into free points, over a fluted, pitted core.
- Face: the stone has split open round one big eye under a heavy brow and a gaping maw with rows of fangs and a long
  tongue that is already tasting the goblin's shield.
- Foot: the soft foot that held it to the ceiling has come away and unfurled: a ruffled skirt that hangs over the rim, a
  wrinkled sole and six arms with suckers, groping for a hold. One has taken the goblin's spear.
- Base: cave floor cracked and thrown up by the blow, stalagmites, and a smaller piercer that dropped too and missed.
In FDM there are fewer drips, fangs and suckers, and the arms and cloth are thicker.

No SRD stat block, so the base is engraved with the name only. Size, ceiling-climbing and the drop attack are from
the stat block summary at https://www.aidedd.org/monster/piercer.

Conventions: millimetres, Z up, the eye faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Piercer", "diam": 25.0, "size": "M", "height": 20.8, "color": (186, 176, 160)}
TAGS = {"category": "monster", "race": "piercer", "creature_type": "aberration", "role": "ambusher",
        "weapons": ["bite", "drop"], "gear": ["shield", "spear"], "armor": "none",
        "features": ["stalactite shell", "single eye", "fanged mouth", "tentacles", "crushed goblin", "cave base"],
        "pose": "driven point-first through a goblin's shield, arms groping for a hold"}
INFO = {}


def build():
    return rustmodel.build("piercer", INFO)  # dnd-models/src/models/piercer.rs


def measure_height(m):
    """Sole of the foot above the base top (arms and spear excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/piercer.py",
#  "items": [
#   {"id": "detail:piercer", "name": "Piercer", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.8, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark"],
#     "features": ["cave base", "crushed goblin", "fanged mouth", "single eye", "stalactite shell", "tentacles"],
#     "gear": ["shield", "spear"],
#     "pose": ["driven point-first through a goblin's shield, arms groping for a hold"],
#     "race": ["piercer"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "drop"]}}
#  ]}
# ///
