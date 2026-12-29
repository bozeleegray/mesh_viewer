"""Wyvern, Large, 50 mm base: a two-legged dragon kin rearing on a rocky ledge, its great wings (its
only forelimbs) half spread, one raised, the claw of the other hooked over the boulder, jaws open in a hiss, and its long tail arched high over its back
like a scorpion's, the venomous stinger poised forward over its head, a bead of venom at the point.
A broken lance is jammed into the boulder in front of it.

Built on the Young Dragon kit (`young_dragon.py`: seamless spine tube, dragon head with horns, crest
and frills, digitigrade hind legs, wings on four finger bones with billowing membranes and fold
creases, overlapping-scale pass, dorsal spines), with no forelegs: the wings are the arms, each with a
clawed thumb at the wrist. The spine is re-laid so the tail rises from the hips in a high arc over the
back; the dorsal direction along the arc points away from its centre, so the scales and spines follow
it. The tail ends in a curved stinger: a swollen venom bulb, a long hooked barb and a venom drop.

Base (rocky): the Young Dragon's boulder and stones, a broken lance with a pennon jammed into the boulder.

Engraved HP 110 (SRD 5.1 Wyvern).

Conventions: millimetres, Z up, the wyvern faces -Y, x > 0 is its left side.

Detail pass: a plainer head than the dragon's (the webbed frills and skull-crest fins left off); the
lance laid across the top of the boulder, snapped, with its vamplate, a splintered break and the torn
pennon draped over the rock (it read as a pole stuck in the rock); voxel 0.13 -> 0.14 (866k
triangles and 43 MB, near both caps).

Second detail pass (#62): the head turns 22 degrees toward its left, to the viewer. The kit's horn
growth rings were full discs cut across each horn, which severed the tip once the head was off the
voxel grid; here they are replaced by shallow ring grooves (tori, resin only) cut into the horn's
surface, and the turned head is a single body with nothing dropped.

Third detail pass (#62): the right wing reaches down as a forelimb and hooks its thumb claw over the
boulder beside the lance, its fingers folded up and back (`WingPose` in `kits/true_dragon.rs`); the
head is narrower, longer in the snout and flatter than the dragon's and has lost the bare rays of the
fan frill (`Trim` in `kits/dragon.rs`).
"""
from detailkit import rustmodel

META = {"name": "Wyvern", "diam": 50.0, "size": "L", "height": 40.0, "color": (110, 118, 92)}
TAGS = {"category": "monster", "race": "wyvern", "creature_type": "dragon", "role": "flying predator",
        "weapons": ["bite", "stinger"], "gear": ["broken lance", "boulder"], "armor": "none",
        "features": ["wings", "stinger", "horns", "open mouth", "scales", "spines", "claws"],
        "pose": "rearing, one wing claw on the boulder, tail arched to sting"}
INFO = {}


def build():
    return rustmodel.build("wyvern", INFO)  # dnd-models/src/models/wyvern.rs


def measure_height(m):
    """Crown of the skull above the base top (horns, crest and tail excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wyvern.py",
#  "items": [
#   {"id": "detail:wyvern", "name": "Wyvern", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.0, "hp": 110, "armor_class": 13, "challenge": 6.0, "stat_block": "Wyvern (SRD 5.1)", "engraved": "HP 110",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["hills", "mountain"],
#     "features": ["claws", "horns", "open mouth", "scales", "spines", "stinger", "wings"],
#     "gear": ["boulder", "broken lance"],
#     "origin": ["britannic"],
#     "pose": ["rearing, one wing claw on the boulder, tail arched to sting"],
#     "race": ["wyvern"],
#     "role": ["flying predator"],
#     "weapons": ["bite", "stinger"]}}
#  ]}
# ///
