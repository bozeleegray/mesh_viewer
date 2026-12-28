"""Swarm of Insects (#1095), Medium, 25 mm base: scarabs pouring out of a stone pharaoh. The head of a fallen colossus lies
tilted in the desert sand, and something has woken the nest inside it.

- Head: a striped nemes with flared sides and lappets, brow band, broken cobra, long kohl-rimmed eyes, ears and full lips
  round a mouth that is stretched open. One eye is a hollow socket and a crack runs down from the brow.
- Scarabs: each has a domed, grooved pair of wing cases with a seam, a neck shield, a rake-edged head, and six jointed legs
  whose feet are set on whatever is under them. They crawl out of the mouth and the eye, down the chin, over the headcloth
  and out across the sand; one on the crown has thrown its wing cases open and spreads its wings.
- Ground: rippled sand drifted up behind the head, and the skull of the last visitor with a scarab on top.

The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Swarm of Insects", "diam": 25.0, "size": "M", "height": 22.0, "color": (196, 170, 118)}
TAGS = {"category": "monster", "race": "scarab beetle", "creature_type": "beast", "role": "swarm",
        "weapons": ["bite"], "gear": [], "armor": "none",
        "features": ["swarm", "wings", "wing cases", "statue head", "nemes", "skull", "sand"],
        "pose": "pouring out of the mouth of a fallen stone pharaoh"}
INFO = {}


def build():
    return rustmodel.build("swarm_of_insects", INFO)  # dnd-models/src/models/swarm_of_insects.rs


def measure_height(m):
    """Highest point above the base top."""
    return INFO["fig_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swarm_of_insects.py",
#  "items": [
#   {"id": "detail:swarm_of_insects", "name": "Swarm of Insects", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/swarm_of_insects.jpg", "hp": 19, "armor_class": 11, "challenge": 0.5, "stat_block": "Swarm of Insects (SRD 5.2)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["poison"],
#     "environment": ["desert", "ruins", "tomb"],
#     "features": ["nemes", "sand", "skull", "statue head", "swarm", "wing cases", "wings"],
#     "pose": ["pouring out of the mouth of a fallen stone pharaoh"],
#     "race": ["scarab beetle"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "weapons": ["bite"]}}
#  ]}
# ///
