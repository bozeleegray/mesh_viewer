"""Glabrezu, Large, 50 mm base: a towering four-armed demon of the Abyss, its two huge arms ending in
great serrated pincers raised wide and open, its two smaller arms held low before its chest weaving a
spell, its horned, dog-like head lowered in a fanged snarl.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`) scaled to Large: a massive barrel
chest with pectorals and a ridged six-pack, hunched shoulders, demon hide plates staggered over the back.
Legs are goat-like and digitigrade: a muscled thigh forward to the knee, a calf back to a raised hock,
a cannon down to the fetlock, shaggy fur at the fetlocks and behind the hocks, cloven clawed hooves.
The great arms rise from the top of the shoulders: thick and knobbed, in plated segments (a raised
joint ring and an overlapping plate per segment), ending in the Giant Crab's pincers
(`giant_crab._chela`) scaled up, with saw teeth along each cutting edge. The small arms (deltoids, biceps,
forearms) come from under the great ones, with clawed hands (`ghoul._hand`) round an orb wrapped in
crackle and throwing jagged bolts, three arcing to the fingers. Head, enlarged 1.4x: a long canine muzzle
wrinkled in a snarl, the lip drawn back off long fangs, flared nostrils, brows knotted in a scowl, small
eyes, a dropped jaw, two thick ridged curving horns. Hide: a rough, warty texture; a ridge of spines
down the back.

Base (rocky): a ritual circle (two raised rings, twenty runes between them, a five-pointed star within)
on the floor, clusters of jagged, leaning Abyssal stone shards at the rim, bones and a skull.

Engraved HP 157 (SRD 5.1 Glabrezu).

Conventions: millimetres, Z up, the glabrezu faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Glabrezu", "diam": 50.0, "size": "L", "height": 50.0, "color": (140, 80, 70)}
TAGS = {"category": "monster", "race": "glabrezu", "creature_type": "fiend", "role": "brute",
        "weapons": ["pincers", "claws", "spells"], "gear": [], "armor": "none",
        "features": ["four arms", "serrated pincers", "horns", "canine head", "fangs", "spines", "hide plates", "digitigrade legs"], "pose": "pincers raised, small hands casting"}
INFO = {}


def build():
    return rustmodel.build("glabrezu", INFO)  # dnd-models/src/models/glabrezu.rs


def measure_height(m):
    """Top of the head above the base top (horns and pincers excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/glabrezu.py",
#  "items": [
#   {"id": "detail:glabrezu", "name": "Glabrezu", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "hp": 157, "armor_class": 17, "challenge": 9.0, "stat_block": "Glabrezu (SRD 5.1)", "engraved": "HP 157",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["bludgeoning"],
#     "environment": ["abyss"],
#     "features": ["canine head", "digitigrade legs", "fangs", "four arms", "hide plates", "horns", "serrated pincers", "spines"],
#     "immunity": ["poison"],
#     "pose": ["pincers raised, small hands casting"],
#     "race": ["glabrezu"],
#     "resistance": ["bludgeoning", "cold", "fire", "lightning", "piercing", "slashing"],
#     "role": ["brute"],
#     "weapons": ["claws", "pincers", "spells"]}}
#  ]}
# ///
