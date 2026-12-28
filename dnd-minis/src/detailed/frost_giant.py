"""Frost Giant, Huge, on the 50 mm Large base (#1130): a raider of the frozen mountains, one boot up on a boulder
of the pass, greataxe hefted beside his head, looking down at whoever left a shield and a sword in the snow.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), broad, long-armed and small-headed.
- Head: heavy brow, deep eyes, broken nose; a riveted, banded helm with a nasal and two great horns; moustache, a
  beard in three thick braids with metal rings, and hair falling behind.
- Armour: a coat of overlapping scales (relief in body coordinates), belt with a boss, a kilt of overlapping
  hide lappets, riveted iron bracers, bare muscular upper arms.
- Furs: a shaggy mantle over both shoulders and a pelt cloak to the calves (`bugbear.LockFur` plus free locks);
  fur boots bound with crossed thongs.
- A war horn on the belt. Greataxe: two crescent bits with bevelled edges, runes (resin), langets, a bound grip.

Base (rock under snow): a faceted boulder, a stand of ice crystals, snow drifts with rounded edges, a split round
shield and a human-sized sword, for scale.

FDM: thicker blades, lock tips and ice points; the finest grooves left out.

Name, size and hit points from SRD 5.2 (CC-BY-4.0); original sculpt.

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Frost Giant", "diam": 50.0, "size": "L", "height": 44.0, "color": (112, 134, 156)}
TAGS = {"category": "monster", "race": "frost giant", "creature_type": "giant", "role": "raider",
        "weapons": ["greataxe"], "gear": ["horned helm", "war horn", "fur cloak", "belt", "bracers"], "armor": "scale",
        "features": ["braided beard", "fur mantle", "fur boots", "ice crystals", "snow", "broken shield", "sword"],
        "pose": "one boot on a boulder, greataxe raised at his right side, left fist clenched"}
INFO = {}


def build():
    return rustmodel.build("frost_giant", INFO)  # dnd-models/src/models/frost_giant.rs


def measure_height(m):
    """Top of the helm above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/frost_giant.py",
#  "items": [
#   {"id": "detail:frost_giant", "name": "Frost Giant", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/frost_giant.jpg", "hp": 149, "armor_class": 15, "challenge": 8.0, "stat_block": "Frost Giant (SRD 5.2)", "engraved": "HP 149",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["giant"],
#     "damage": ["cold", "piercing", "slashing"],
#     "environment": ["arctic", "mountain"],
#     "features": ["braided beard", "broken shield", "fur boots", "fur mantle", "ice crystals", "snow", "sword"],
#     "gear": ["belt", "bracers", "fur cloak", "horned helm", "war horn"],
#     "immunity": ["cold"],
#     "pose": ["one boot on a boulder, greataxe raised at his right side, left fist clenched"],
#     "race": ["frost giant"],
#     "role": ["raider"],
#     "weapons": ["greataxe"]}}
#  ]}
# ///
