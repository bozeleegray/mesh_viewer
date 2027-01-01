"""Balor, Huge in the SRD, on the 50 mm Large base like the other Huge figures (#1102): the demon general of the
Abyss striding over a field of split basalt, wings thrown up, a blade of forked lightning raised in the right fist
and a whip of fire trailing from the left across the ground in front.

The key is `balor_demon`: `balor` is the Fomorian king of Irish mythology, a different creature.

Built here:
- Body: own anatomy from muscle masses (`body`): a deep hunched chest, heavy trapezius, long arms, goat-jointed legs
  on cloven hooves. The hide is cooled lava: `crust` splits it into irregular plates with sunken seams between.
- Head: a horned beast skull with a dropped, roaring jaw, two tooth rows and tusks, a scowling brow over slanted
  eyes, cheek spines and two great ringed horns sweeping out and up.
- Fire: tongues of flame (`flame`) from the crown down the spine, on the shoulders, along the whip and at the hooves.
- Wings: arm, three bowed fingers and a claw each, with billowing scalloped membranes (`membrane.membrane_ops`).
- Lightning blade: one zigzag plate with bevelled edges and a barb thrown off at each kink (`lightning_blade`).
- Base: tilted basalt plates with deep cracks (`basalt`), a broken fluted column under the left hoof, a skull.

FDM: thicker blade, membranes, flame tips and claws; shallower, wider seams.

Statistics: name, size and hit points (HP 287) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Balor", "diam": 50.0, "size": "L", "height": 39.0, "color": (150, 62, 40)}
TAGS = {"category": "monster", "race": "balor", "creature_type": "fiend", "role": "demon general",
        "weapons": ["lightning blade", "flame whip"], "gear": ["sword", "whip"], "armor": "none",
        "features": ["bat wings", "horns", "hooves", "tail", "flames", "cracked lava hide", "fangs"],
        "pose": "striding, wings raised, blade high, whip trailing across the ground"}
INFO = {}


def build():
    return rustmodel.build("balor_demon", INFO)  # dnd-models/src/models/balor_demon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns, fire, wings and blade excluded)."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/balor_demon.py",
#  "items": [
#   {"id": "detail:balor_demon", "name": "Balor", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 39.0, "hp": 287, "armor_class": 19, "challenge": 19.0, "stat_block": "Balor (SRD 5.2)", "engraved": "HP 287",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["fire", "force", "lightning"],
#     "environment": ["abyss"],
#     "features": ["bat wings", "cracked lava hide", "fangs", "flames", "hooves", "horns", "tail"],
#     "gear": ["sword", "whip"],
#     "immunity": ["fire", "poison"],
#     "origin": ["irish"],
#     "pose": ["striding, wings raised, blade high, whip trailing across the ground"],
#     "race": ["balor"],
#     "resistance": ["cold", "lightning"],
#     "role": ["demon general"],
#     "weapons": ["flame whip", "lightning blade"]}}
#  ]}
# ///
