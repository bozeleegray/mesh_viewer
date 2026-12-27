"""Cockatrice Regent, Large, 50 mm base: the crowned elder of its kind, one foot on the warrior it has turned to stone.

The bird strides up onto its victim: the left leg is planted on the ground, the right foot is clamped over the
stone breastplate, and the head bends down on an S-curved neck with the beak agape. A triple comb stands up like
a crown over a heavy brow, with long wattles under the beak and a mantle of lanceolate hackles over the neck and
shoulders. Broad contour feathers are shingled over the body and thighs. Two leathery wings are raised high, each
with a muscled arm, a hooked thumb claw, four finger bones and two rows of covert feathers. Sickle feathers arch
over the root of a long scaled serpent tail, which sweeps round the left side of the base and ends in a raised
leaf-shaped barb. The tarsi have scutes, a long spur and jointed, clawed toes.

Base (earth): the petrified warrior has fallen backward and snapped at the thighs. The boots still stand where the
gaze met them, the torso lies in breastplate and open helmet with a crack across it, one hand thrown up to ward
off the beast, the shield fallen beside the other arm; broken stones lie about.

The Cockatrice Regent has no SRD stat block, so the base carries the name only. The sculpt is original; the feather,
scale and tube helpers come from `cockatrice`.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Cockatrice Regent", "diam": 50.0, "size": "L", "height": 44.0, "color": (150, 118, 84)}
TAGS = {"category": "monster", "race": "cockatrice", "creature_type": "monstrosity", "role": "monster",
        "weapons": ["beak", "talons"], "gear": ["petrified warrior", "shield"], "armor": "none",
        "features": ["beak", "crown comb", "wattles", "wings", "feathers", "serpent tail", "scales", "claws", "spurs"],
        "pose": "one foot on a petrified warrior, wings raised, beak agape"}
INFO = {}


def build():
    return rustmodel.build("cockatrice_regent", INFO)  # dnd-models/src/models/cockatrice_regent.rs


def measure_height(m):
    """Top of the comb above the base (the raised wings are higher)."""
    return INFO["fig_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cockatrice_regent.py",
#  "items": [
#   {"id": "detail:cockatrice_regent", "name": "Cockatrice Regent", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/cockatrice_regent.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "swamp"],
#     "features": ["beak", "claws", "crown comb", "feathers", "scales", "serpent tail", "spurs", "wattles", "wings"],
#     "gear": ["petrified warrior", "shield"],
#     "pose": ["one foot on a petrified warrior, wings raised, beak agape"],
#     "race": ["cockatrice"],
#     "role": ["monster"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///
