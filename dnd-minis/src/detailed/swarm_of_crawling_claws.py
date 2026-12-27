"""Swarm of Crawling Claws, Medium, 25 mm base: severed hands boiling out of a robbed grave.

Swarm: twelve hands. They scuttle on arched fingers down a heap of broken earth and up both faces of the headstone behind it. One
stands on the stone's crown on its wrist stump, fingers hooked at the viewer; one breaks out of the ground with a
dagger in its fist; one shins up the grave robber's shovel. Two have rotted down to the bones.
All come from one parametric hand (`hand`), in a crawling, clawing or gripping pose, left or right, fleshed or bare.

Base (earth): the leaning headstone with a carved winged skull, the heap, the shovel and a dropped purse of coins.

The hands are about twice the size true to scale, so that each finger prints. The scene is original.

Conventions: millimetres, Z up, the swarm comes toward -Y. In a hand's own frame the fingers point to -y and the back
of the hand to +z; the floor it crawls on is z = 0.
"""
from detailkit import rustmodel

META = {"name": "Swarm of Crawling Claws", "diam": 25.0, "size": "M", "height": 25.5, "color": (150, 156, 138)}
TAGS = {"category": "monster", "race": "swarm of crawling claws", "creature_type": "undead", "role": "swarm",
        "weapons": ["claws", "dagger"], "gear": ["headstone", "shovel", "purse"], "armor": "none",
        "features": ["swarm", "severed hands", "wrist stumps", "exposed bone", "climbing"],
        "pose": "pouring out of a robbed grave and up its headstone"}


def build():
    return rustmodel.build("swarm_of_crawling_claws")  # dnd-models/src/models/swarm_of_crawling_claws.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swarm_of_crawling_claws.py",
#  "items": [
#   {"id": "detail:swarm_of_crawling_claws", "name": "Swarm of Crawling Claws", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.5, "preview": "dnd-minis/previews/detail/swarm_of_crawling_claws.jpg", "hp": 49, "armor_class": 12, "challenge": 3.0, "stat_block": "Swarm of Crawling Claws (SRD 5.2)", "engraved": "HP 49",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic"],
#     "environment": ["laboratory", "ruins", "shadowfell", "tomb", "urban"],
#     "features": ["climbing", "exposed bone", "severed hands", "swarm", "wrist stumps"],
#     "gear": ["headstone", "purse", "shovel"],
#     "immunity": ["necrotic", "poison"],
#     "pose": ["pouring out of a robbed grave and up its headstone"],
#     "race": ["swarm of crawling claws"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "weapons": ["claws", "dagger"]}}
#  ]}
# ///
