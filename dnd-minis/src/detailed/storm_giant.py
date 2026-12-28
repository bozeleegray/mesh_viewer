"""Storm Giant, Huge, on the 50 mm Large base (#1163): a sea-king standing on a rock in the surf, calling down the
lightning he is about to throw, his greatsword planted beside him and a fishing boat tossed at his feet.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), broad, heavily muscled.
- Head: stern brow, crown of wave-shaped points, long hair and beard streaming downwind (to his left) in locks.
- Bare muscled chest and arms, stepped shoulder plates, a belt with a round clasp,
  two rows of studded straps over a pleated kilt, bracers, greaves with knee caps.
- Cape held by two brooches, filled by the same wind as the hair.
- Right hand raised round a jagged thunderbolt with side forks; left hand on the grip of a planted greatsword with a
  fuller.

Base: ledged rock, a choppy sea, a wave curling over behind his right leg with claws of foam, and the lapstrake boat
of `umibozu` with its boatman, for scale.

FDM: thicker bolt, blade, cape and lock tips, surfaces grown by 0.12 mm, fewer foam claws; strand grooves left out.

Name, size, hit points, sword and thunderbolt from SRD 5.2 (CC-BY-4.0); original sculpt.

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Storm Giant", "diam": 50.0, "size": "L", "height": 46.0, "color": (96, 122, 150)}
TAGS = {"category": "monster", "race": "storm giant", "creature_type": "giant", "role": "sea king",
        "weapons": ["greatsword", "thunderbolt"], "gear": ["crown", "cape", "belt", "shoulder plates", "bracers", "greaves"],
        "armor": "mixed",
        "features": ["streaming beard", "streaming hair", "lightning", "breaking wave", "sea rock", "fishing boat"],
        "pose": "standing on a rock, thunderbolt raised in the right hand, left hand on a planted greatsword"}
INFO = {}


def build():
    return rustmodel.build("storm_giant", INFO)  # dnd-models/src/models/storm_giant.rs


def measure_height(m):
    """Top of the crown above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/storm_giant.py",
#  "items": [
#   {"id": "detail:storm_giant", "name": "Storm Giant", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 46.0, "hp": 230, "armor_class": 16, "challenge": 13.0, "stat_block": "Storm Giant (SRD 5.1)", "engraved": "HP 230",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["giant"],
#     "damage": ["bludgeoning", "lightning", "slashing"],
#     "environment": ["coast", "water"],
#     "features": ["breaking wave", "fishing boat", "lightning", "sea rock", "streaming beard", "streaming hair"],
#     "gear": ["belt", "bracers", "cape", "crown", "greaves", "shoulder plates"],
#     "immunity": ["lightning", "thunder"],
#     "pose": ["standing on a rock, thunderbolt raised in the right hand, left hand on a planted greatsword"],
#     "race": ["storm giant"],
#     "resistance": ["cold"],
#     "role": ["sea king"],
#     "weapons": ["greatsword", "thunderbolt"]}}
#  ]}
# ///
