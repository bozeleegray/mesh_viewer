"""Water Weird, Large, 50 mm base: a thief has waded into a temple fountain for the offerings, and the water has risen
behind them. One coil closes round their chest and hauls them back, the head comes down from above. They cling to the rim
with one hand; the other will not let go of the purse.

Weird: one stream that breaks out of the pool in a ring of spray and bends over the thief. Its body is made of sheets of
water wound round it, each lapping over the next (`Stream`), with breaking waves down the back whose lips are torn into
fingers of foam. Head: jaws wide open with icicle teeth and a jet for a tongue, a bead of light deep in each socket, brow
crests and a mane of water torn back from the crown, water running off the lower jaw. The tail comes up beside the thief,
goes once round them and dives again on the other side.
Thief: screaming, hair on end, jerkin with lapels and shoulder leathers, hood fallen back, bracers, a purse so full that
its seam has burst.

Base (flagstone): a round fountain on a step, running waves carved round its wall, joints and chips in the lip; brimming
water with a whirl round the column and rings round whatever breaks the surface; at the front it runs over, down the stone
into a puddle. Votive candles and coins on the lip, more coins on the floor, and the thief's boots, taken off to wade.

Engraved HP 58 (Water Weird, Monster Manual 2014).

Conventions: millimetres, Z up, the weird faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Water Weird", "diam": 50.0, "size": "L", "height": 46.6, "color": (120, 170, 196)}
TAGS = {"category": "monster", "race": "water weird", "creature_type": "elemental", "role": "guardian",
        "weapons": ["constrict"], "gear": ["fountain"], "armor": "none",
        "features": ["water body", "serpent form", "breaking waves", "coils", "fountain", "thief", "purse", "coins",
                     "votive candles", "boots"],
        "pose": "rearing from a fountain, a thief in its coil"}
INFO = {}


def build():
    return rustmodel.build("water_weird", INFO)  # dnd-models/src/models/water_weird.rs


def measure_height(m):
    """Top of the crests on the head above the base top."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/water_weird.py",
#  "items": [
#   {"id": "detail:water_weird", "name": "Water Weird", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 46.6, "hp": 58, "armor_class": 13, "challenge": 3.0, "stat_block": "Water Weird (Monster Manual 2014)", "engraved": "HP 58",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning"],
#     "environment": ["temple", "water"],
#     "features": ["boots", "breaking waves", "coils", "coins", "fountain", "purse", "serpent form", "thief", "votive candles", "water body"],
#     "gear": ["fountain"],
#     "immunity": ["poison"],
#     "pose": ["rearing from a fountain, a thief in its coil"],
#     "race": ["water weird"],
#     "resistance": ["bludgeoning", "fire", "piercing", "slashing"],
#     "role": ["guardian"],
#     "weapons": ["constrict"]}}
#  ]}
# ///
