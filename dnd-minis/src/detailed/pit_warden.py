"""Pit Warden (#1839), Medium drow on a 25 mm base, a new NPC: she lets the bucket down to where the fingers do not
quite reach, and enjoys it. She has not felt that one arm down there went for something else: her keys.

- Warden: bent over the grate, one boot on the curb; mail to the thighs, half cloak over the left shoulder, bracers,
  white hair drawn up into a tail, a hand crossbow at the right hip; both hands on the hooked staff.
- Bucket: bread, a bone and a fish that is only head and comb.
- Base: damp flagstones, the pit with its curb of dressed stones and iron grate, four arms of prisoners, a chain with a
  padlock, an empty bowl.

She belongs to the Prison Pits (`village:ud_prison_pits`). Engraved HP 11 (Guard), the stand-in named in the issue: SRD
5.1 says that guards "include members of a city watch, sentries in a citadel or fortified town".

Conventions: millimeters, Z up, the base faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Pit Warden", "diam": 25.0, "size": "M", "height": 20.9, "color": (104, 98, 122)}
TAGS = {"category": "npc", "race": "drow", "creature_type": "humanoid", "role": "jailer", "armor": "mail", "weapons":
        ["hooked staff", "hand crossbow"], "gear": ["bucket", "keys", "half cloak", "bracers"], "features":
        ["pit grate", "reaching hands", "stolen keys", "chain", "pointed ears", "ponytail"], "pose":
        "bent over a grate, holding a bucket out of reach"}
INFO = {}


def build():
    return rustmodel.build("pit_warden", INFO)  # dnd-models/src/models/pit_warden.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pit_warden.py",
#  "items": [
#   {"id": "detail:pit_warden", "name": "Pit Warden", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 20.9, "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["mail"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["underdark", "urban"],
#     "features": ["chain", "pit grate", "pointed ears", "ponytail", "reaching hands", "stolen keys"],
#     "gear": ["bracers", "bucket", "half cloak", "keys"],
#     "pose": ["bent over a grate, holding a bucket out of reach"],
#     "race": ["drow"],
#     "role": ["jailer"],
#     "weapons": ["hand crossbow", "hooked staff"]}}
#  ]}
# ///
