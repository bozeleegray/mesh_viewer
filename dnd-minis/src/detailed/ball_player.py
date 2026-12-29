"""Ball Player (#1820), human, Medium NPC, 25 mm base: he slides in low, throws up the hip and drives the ball at the stone
ring. Nobody has hit it for a long time: a bird has built its nest in it.

- Pose: on the padded right knee, the left leg stretched out ahead, the trunk leaning far back over the right hand, which
  props him up on a hand stone; the left arm flies up for balance. The ball is still on the hip.
- Clothes: thick carved hip yoke, loincloth, knee pad, sandals, wristbands, ear spools, quilted helmet with a fan of plumes.
- Base: court paving that rises toward the wall, with the scuff mark of the slide; a broken section of the wall with carved
  signs, the ring and the nest with its chicks.

NPC of the Ball Court (`village:jungle_ball_court`); the SRD has no ball player, so the base carries the Tribal Warrior
stand-in (HP 11).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Ball Player", "diam": 25.0, "size": "M", "height": 20.8, "color": (172, 104, 64)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "ball player", "armor": "none",
        "weapons": [], "gear": ["rubber ball", "hip yoke", "hand stone", "knee pad", "plumed helmet"],
        "features": ["stone ring", "bird's nest", "court wall", "scuff mark", "ear spools", "carved signs"],
        "pose": "sliding low on one knee, striking the ball with the hip"}
INFO = {}


def build():
    return rustmodel.build("ball_player", INFO)  # dnd-models/src/models/ball_player.rs


def measure_height(m):
    """Top of the headgear above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ball_player.py",
#  "items": [
#   {"id": "detail:ball_player", "name": "Ball Player", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 20.8, "hp": 11, "armor_class": 12, "challenge": 0.125, "stat_block": "Tribal Warrior (SRD 5.1)", "engraved": "HP 11 (Tribal Warrior)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["jungle", "urban"],
#     "features": ["bird's nest", "carved signs", "court wall", "ear spools", "scuff mark", "stone ring"],
#     "gear": ["hand stone", "hip yoke", "knee pad", "plumed helmet", "rubber ball"],
#     "pose": ["sliding low on one knee, striking the ball with the hip"],
#     "race": ["human"],
#     "role": ["ball player"]}}
#  ]}
# ///
