"""Guildmaster (#1726), Medium dwarf on a 25 mm base, a new NPC: one blow and the contract is sealed; wax flies and the
candle jumps. She holds up the top of the second one. The rest of it, the small print, runs off the desk and down to the
floor.

- Guildmaster: thrown forward over the desk, right fist round the seal, the second contract in the left hand; fur-
  trimmed gown, chain of office with a medallion, braids with gold rings.
- Desk: the corner with a twisted pillar, a carved edge and the arms of the guild; on it the wax with its crown of
  drops, a coin purse, coins, a candlestick on one edge of its foot.
- Base: floor slabs, a strongbox with iron bands, the shield of the guild against the end of the desk.

She belongs to the Guildhall (`village:capital_guildhall`). Engraved HP 9 (Noble), the stand-in named in the issue: SRD
5.1 says that nobles "wield great authority and influence".

Conventions: millimeters, Z up, the base faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Guildmaster", "diam": 25.0, "size": "M", "height": 19.1, "color": (134, 52, 62)}
TAGS = {"category": "npc", "race": "dwarf", "creature_type": "humanoid", "role": "guildmaster", "armor": "none",
        "weapons": ["none"], "gear": ["guild seal", "contracts", "coin purse", "guild chain", "fur-trimmed gown"],
        "features": ["carved desk", "candle", "strongbox", "guild shield", "braids", "gold hair rings"], "pose":
        "leaning over a desk, sealing a contract with a blow of the fist"}
INFO = {}


def build():
    return rustmodel.build("guildmaster", INFO)  # dnd-models/src/models/guildmaster.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/guildmaster.py",
#  "items": [
#   {"id": "detail:guildmaster", "name": "Guildmaster", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 19.1, "hp": 9, "armor_class": 15, "challenge": 0.125, "stat_block": "Noble (SRD 5.1)", "engraved": "HP 9 (Noble)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["braids", "candle", "carved desk", "gold hair rings", "guild shield", "strongbox"],
#     "gear": ["coin purse", "contracts", "fur-trimmed gown", "guild chain", "guild seal"],
#     "pose": ["leaning over a desk, sealing a contract with a blow of the fist"],
#     "race": ["dwarf"],
#     "role": ["guildmaster"]}}
#  ]}
# ///
