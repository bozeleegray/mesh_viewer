"""Tarrasque (#1168), Gargantuan in the SRD, on the 50 mm Large base like the other giants of this set: the beast
wading through a walled town. The town is modelled far below the 28 mm figure scale, so the monster reads at its
true size beside houses that reach only to its shins.

- Body: a hunched biped on two pillar legs, the spine running in one curve from the tail over the hips and chest to
  the neck. Broad belly plates cross the throat, chest and belly; a mosaic of scales covers the rest.
- Carapace: a high domed shell from the nape to the hips, divided into keeled scutes. Three rows of long spikes and
  two of shorter ones stand on it, and a row of outward spines edges its thick rim.
- Head: a broad, blunt skull with two horns that sweep out and forward, heavy brows, cheek spines, and gaping jaws
  with two rows of tusk-like teeth and a tongue.
- Arms and legs: the left hand is closed over the top of a wall tower, the right one is raised with its claws
  spread; the right foot comes down on a house. The spiked tail sweeps round through the streets.
- Ground: cobbled streets, a battlemented town wall with a breach, gabled houses (whole, tilted and crushed), rubble.

Statistics: name, size and hit points (HP 697) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Tarrasque", "diam": 50.0, "size": "L", "height": 30.0, "color": (134, 112, 92)}
TAGS = {"category": "monster", "race": "tarrasque", "creature_type": "monstrosity", "role": "titanic destroyer",
        "weapons": ["bite", "claws", "horns", "tail"], "gear": [], "armor": "none",
        "features": ["spiked carapace", "forward-curving horns", "gaping jaws", "tusk-like teeth", "belly plates",
                     "scaly hide", "spiked tail", "ruined town", "town wall", "tower", "crushed houses", "rubble"],
        "pose": "striding through a walled town, jaws agape, one hand on a tower, the other raised to strike"}
INFO = {}


def build():
    return rustmodel.build("tarrasque", INFO)  # dnd-models/src/models/tarrasque.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and carapace spikes excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tarrasque.py",
#  "items": [
#   {"id": "detail:tarrasque", "name": "Tarrasque", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/tarrasque.jpg", "hp": 697, "armor_class": 25, "challenge": 30.0, "stat_block": "Tarrasque (SRD 5.2)", "engraved": "HP 697",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["bludgeoning", "piercing", "slashing", "thunder"],
#     "environment": ["urban"],
#     "features": ["belly plates", "crushed houses", "forward-curving horns", "gaping jaws", "rubble", "ruined town", "scaly hide", "spiked carapace", "spiked tail", "tower", "town wall", "tusk-like teeth"],
#     "immunity": ["fire", "poison"],
#     "pose": ["striding through a walled town, jaws agape, one hand on a tower, the other raised to strike"],
#     "race": ["tarrasque"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["titanic destroyer"],
#     "weapons": ["bite", "claws", "horns", "tail"]}}
#  ]}
# ///
