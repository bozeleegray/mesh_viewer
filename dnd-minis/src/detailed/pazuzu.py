"""Pazuzu, Medium, 25 mm base: the king of the wind demons of Mesopotamian myth (Assyria and Babylonia), who brings the
burning wind and the locusts, and whose image was hung up to drive off the demoness Lamashtu. He stands as the bronze
statuette in the Louvre does: right hand raised, left hand down, two pairs of wings spread, the scorpion's tail up.

Detail pass: sculpted from scratch (it was the shared human figure with paddle wings and horns like strings of beads).
- Head: a snarling, square-muzzled dog's face with bulging eyes under flaring brows, wrinkled cheeks, human ears, a
  beard of locks, and two ridged gazelle horns.
- Body: starved and sinewy, ribs and belly muscles showing, with overlapping scales on the back, flanks and limbs; a
  rolled girdle with a fringed cloth blown to one side.
- Wings: two pairs, the arm under real plumage: flight feathers with shaft and barbs under coverts on both faces.
- Feet: an eagle's, scaled shanks and hooked talons closed on the bricks.
- Tail: a scorpion's, six keeled segments and a sting.

Base: a ruined mud-brick wall drowning in rippled sand, with locusts and a clay amulet tablet.

The feathers are the Thunderbird's (`thunderbird._feather`).

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Pazuzu", "diam": 25.0, "size": "M", "height": 29.0, "color": (150, 112, 70)}
TAGS = {"category": "monster", "race": "pazuzu", "creature_type": "fiend", "role": "king of the wind demons",
        "weapons": ["claws", "bite", "sting"], "gear": ["girdle", "amulet tablet"], "armor": "scale",
        "features": ["gazelle horns", "dog muzzle", "bulging eyes", "beard", "four wings", "talons", "scorpion tail", "scales",
                     "locusts", "ruined wall"],
        "pose": "standing on a ruined wall, right hand raised, left hand down, wings spread"}
INFO = {}


def build():
    return rustmodel.build("pazuzu", INFO)  # dnd-models/src/models/pazuzu.rs


def measure_height(m):
    """Top of the skull above the base top (horns excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pazuzu.py",
#  "items": [
#   {"id": "detail:pazuzu", "name": "Pazuzu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/pazuzu.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["fiend"],
#     "environment": ["desert"],
#     "features": ["beard", "bulging eyes", "dog muzzle", "four wings", "gazelle horns", "locusts", "ruined wall", "scales", "scorpion tail", "talons"],
#     "gear": ["amulet tablet", "girdle"],
#     "origin": ["mesopotamian"],
#     "pose": ["standing on a ruined wall, right hand raised, left hand down, wings spread"],
#     "race": ["pazuzu"],
#     "role": ["king of the wind demons"],
#     "weapons": ["bite", "claws", "sting"]}}
#  ]}
# ///
