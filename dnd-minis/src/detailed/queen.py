"""Queen (#1722), Medium human on a 25 mm base, a new NPC: she rises from the throne to end an argument.

Pushing herself up on the lion of the throne's arm, she levels her other arm at the speaker. The speaker is gone; his plumed hat
lies at the foot of the dais. She gets no farther herself: the royal hound is asleep on the train of her mantle, with the scepter
for a bone.

A woman in later life, one eyebrow raised, hair in a net, crown with a velvet cap, ear drops, signet ring; dress with a girdle and
an embroidered front panel, mantle with an ermine border, shoulder cape of ermine with a chain and jewel. Base: tiles, a dais with
a carpet over its step, a carved throne with a pointed back, a crown at its point and arms on the rear. She belongs to the Royal
Palace Keep (`village:capital_palace`).

Engraved HP 9 (Noble), the stand-in named in the issue: the SRD has no queen.

Conventions: millimeters, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Queen", "diam": 25.0, "size": "M", "height": 24.3, "color": (122, 28, 52)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "queen", "armor": "none", "weapons": ["none"],
        "gear": ["crown", "scepter", "signet ring", "throne"],
        "features": ["ermine mantle", "long train", "sleeping hound", "lion throne", "dais with carpet", "dropped hat"],
        "pose": "rising from the throne, one arm levelled at the speaker"}


def build():
    return rustmodel.build("queen")  # dnd-models/src/models/queen.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/queen.py",
#  "items": [
#   {"id": "detail:queen", "name": "Queen", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 24.3, "hp": 9, "armor_class": 15, "challenge": 0.125, "stat_block": "Noble (SRD 5.1)", "engraved": "HP 9 (Noble)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["dais with carpet", "dropped hat", "ermine mantle", "lion throne", "long train", "sleeping hound"],
#     "gear": ["crown", "scepter", "signet ring", "throne"],
#     "pose": ["rising from the throne, one arm levelled at the speaker"],
#     "race": ["human"],
#     "role": ["queen"]}}
#  ]}
# ///
