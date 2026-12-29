"""Ice Shaman (#1783), Medium human on a 25 mm base, a new NPC: she sings to the drum, and the breath freezes on its way
down, sets four paws on the snow and turns its head to see who called.

- Shaman: stamping, one foot in the air, mouth wide open; frame drum with a bear's track raised in the left hand, the
  beater drawn back; cap with reindeer antlers and strings of beads, hide robe with a painted hem and fringes, belt and
  necklace of bone charms, two plaits.
- Bear: sharp in front, its hind legs and back still smoke.
- Base: wind-packed snow with the ring she has danced into it, a pole carved with walrus, bear and raven, long bones and
  ribs.

She belongs to the Shaman's Lodge (`village:arctic_shaman_lodge`). Engraved HP 27 (Druid), the stand-in named in the
issue: SRD 5.1 names "tribal shamans who heal the sick, pray to animal spirits, and provide spiritual guidance" among
its druids.

Conventions: millimeters, Z up, the base faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Ice Shaman", "diam": 25.0, "size": "M", "height": 23.6, "color": (196, 204, 214)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "shaman", "armor": "none", "weapons":
        ["none"], "gear": ["frame drum", "beater", "bone charms", "hide robe", "antlered headdress"], "features":
        ["bear of frozen breath", "carved pole", "fringe", "antlers", "plaits", "bones", "fur trim"], "pose":
        "stamping and singing with a raised drum"}
INFO = {}


def build():
    return rustmodel.build("ice_shaman", INFO)  # dnd-models/src/models/ice_shaman.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ice_shaman.py",
#  "items": [
#   {"id": "detail:ice_shaman", "name": "Ice Shaman", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.6, "hp": 27, "armor_class": 11, "challenge": 2.0, "stat_block": "Druid (SRD 5.1)", "engraved": "HP 27 (Druid)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["arctic"],
#     "features": ["antlers", "bear of frozen breath", "bones", "carved pole", "fringe", "fur trim", "plaits"],
#     "gear": ["antlered headdress", "beater", "bone charms", "frame drum", "hide robe"],
#     "pose": ["stamping and singing with a raised drum"],
#     "race": ["human"],
#     "role": ["shaman"]}}
#  ]}
# ///
