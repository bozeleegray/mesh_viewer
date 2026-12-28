"""Dragon Turtle, Gargantuan, on the 50 mm Large base: it surfaces under a ship and breaks its back.

The shell heaves out of the sea, front rim high and tail rim awash. The neck rears up in front of it, the beaked jaws
gape, the right forepaw presses the snapped-off bow of the ship under and the left one slaps down on the swell. The
tail breaks the surface along its left side and lifts a finned tip.

Shell: one field of scutes (5 along the back, 4 pairs beside them, a ring round the flared rim), each a low pyramid
with growth rings (resin) and a back-raked spike, parted by deep seams; barnacles near the rim. Head: a broad skull
with a hooked beak, serrated jaw edges, heavy brows, ringed horns, cheek spikes and a beard of barbels. Neck, limbs
and tail are scaled; a sail of low fins runs down the nape and the tail.

Base: the sea, with wavelets and a line of foam that follows whatever breaks the surface (`_sea` reads the outline
of the finished creature at the waterline); the bow with planking, deck, rail and bowsprit; a broken mast with its
yard and torn sail, a barrel and loose planks.

Name, size and hit points (356) are from SRD 5.2 (CC-BY-4.0). The sculpt and the scene are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Dragon Turtle", "diam": 50.0, "size": "L", "height": 32.0, "color": (70, 112, 104)}
TAGS = {"category": "monster", "race": "dragon turtle", "creature_type": "dragon", "role": "ship breaker",
        "weapons": ["bite", "claws", "steam breath"], "gear": ["shipwreck", "mast", "barrel"], "armor": "none",
        "features": ["spiked shell", "hooked beak", "horns", "barbels", "webbed claws", "finned tail", "scales"],
        "pose": "surfacing through a broken ship, head reared, one forepaw on the bow"}
INFO = {}


def build():
    return rustmodel.build("dragon_turtle", INFO)  # dnd-models/src/models/dragon_turtle.rs


def measure_height(m):
    """Crown of the skull, without the horns, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dragon_turtle.py",
#  "items": [
#   {"id": "detail:dragon_turtle", "name": "Dragon Turtle", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/dragon_turtle.jpg", "hp": 356, "armor_class": 20, "challenge": 17.0, "stat_block": "Dragon Turtle (SRD 5.2)", "engraved": "HP 356",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["bludgeoning", "fire", "piercing"],
#     "environment": ["coast", "water"],
#     "features": ["barbels", "finned tail", "hooked beak", "horns", "scales", "spiked shell", "webbed claws"],
#     "gear": ["barrel", "mast", "shipwreck"],
#     "pose": ["surfacing through a broken ship, head reared, one forepaw on the bow"],
#     "race": ["dragon turtle"],
#     "resistance": ["fire"],
#     "role": ["ship breaker"],
#     "weapons": ["bite", "claws", "steam breath"]}}
#  ]}
# ///
