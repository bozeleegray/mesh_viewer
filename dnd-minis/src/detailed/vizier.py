"""Vizier (#1752), Medium human on a 25 mm base, a new NPC: he plays chess in a whisper.

Stooping behind his raised left hand he tells his move to a cobra, which has risen from its basket to listen. Its tail comes over
the rim, across the floor and up the side of the table, and makes the move: the queen stands in its coil, the other king lies on
the board. His right hand hides a sealed scroll behind his back.

Lean face with a long narrow beard, tall turban with a jewel and a plume, robe with a train, embroidered hem and sash, slippers
with curled toes, signet ring. The jeweled staff leans on his shoulder. Base: palace tiles with eight-pointed stars, wicker
basket, low table with a chessboard. He belongs to the Governor's Palace of the desert town (`village:desert_palace`).

Engraved HP 9 (Noble), the stand-in named in the issue: the SRD has no vizier.

Conventions: millimeters, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Vizier", "diam": 25.0, "size": "M", "height": 24.7, "color": (92, 70, 128)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "vizier", "armor": "none",
        "weapons": ["staff"],
        "gear": ["jeweled staff", "scroll", "signet ring", "chessboard", "snake basket"],
        "features": ["tall turban", "long beard", "robe with a train", "cobra", "curled slippers", "palace tiles"],
        "pose": "whispering behind a raised hand, a scroll hidden behind his back"}


def build():
    return rustmodel.build("vizier")  # dnd-models/src/models/vizier.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/vizier.py",
#  "items": [
#   {"id": "detail:vizier", "name": "Vizier", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 24.7, "hp": 9, "armor_class": 15, "challenge": 0.125, "stat_block": "Noble (SRD 5.1)", "engraved": "HP 9 (Noble)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["desert", "urban"],
#     "features": ["cobra", "curled slippers", "long beard", "palace tiles", "robe with a train", "tall turban"],
#     "gear": ["chessboard", "jeweled staff", "scroll", "signet ring", "snake basket"],
#     "pose": ["whispering behind a raised hand, a scroll hidden behind his back"],
#     "race": ["human"],
#     "role": ["vizier"],
#     "weapons": ["staff"]}}
#  ]}
# ///
