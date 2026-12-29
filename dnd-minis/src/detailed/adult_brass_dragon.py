"""Adult Brass Dragon, Huge, 50 mm base: a brass dragon that has walked into a merchant's camp to talk, standing on
all fours, the neck in an S, wings raised, the right forefoot on the locked chest, the head bent to the carpet
where coffee is served. A broad, blade-like head plate flares back from its brow, with swept horns beneath it
and a ridge of fins along its chin.

Pose, trunk, legs and wings come from `kits::great_dragon` in `dnd-models`, which serves adult and ancient
dragons of any color; head, scales, spines, wing skin and tail blade are those of the Young Brass Dragon
(`kits::dragon_heads`, `kits::dragon`, `kits::true_dragon`); the scenery uses `kits::dragon_lairs`. Huge figures
use the 50 mm base, as the Purple Worm and the Tarrasque do; the dragon fills it to the rim and grows upward.

Base: rippled sand with a fringed carpet, a tray with a coffee pot and two cups, a cushion, the slippers the
merchant left behind, three rolled carpets and two jars.

Engraved HP 172 (SRD 5.2 Adult Brass Dragon).

Conventions: millimeters, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Adult Brass Dragon", "diam": 50.0, "size": "L", "height": 33.0, "color": (196, 150, 70)}
TAGS = {"category": "monster",
        "race": "adult brass dragon",
        "creature_type": "dragon",
        "role": "dragon",
        "weapons": [],
        "gear": ["chest", "carpet", "coffee pot", "cushion", "slippers", "amphorae"],
        "armor": "none",
        "features": ["head plate", "chin ridge", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "standing, one forefoot on a chest"}
INFO = {}


def build():
    return rustmodel.build("adult_brass_dragon", INFO)  # dnd-models/src/models/adult_brass_dragon.rs


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/adult_brass_dragon.py",
#  "items": [
#   {"id": "detail:adult_brass_dragon", "name": "Adult Brass Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "hp": 172, "armor_class": 18, "challenge": 13.0, "stat_block": "Adult Brass Dragon (SRD 5.1)", "engraved": "HP 172",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["bludgeoning", "fire", "piercing", "slashing"],
#     "environment": ["any"],
#     "features": ["chin ridge", "claws", "head plate", "open mouth", "scales", "spines", "tail", "wings"],
#     "gear": ["amphorae", "carpet", "chest", "coffee pot", "cushion", "slippers"],
#     "immunity": ["fire"],
#     "pose": ["standing, one forefoot on a chest"],
#     "race": ["adult brass dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///
