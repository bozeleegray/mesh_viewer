"""Bishop (#1724), Medium NPC, 25 mm base: an old bishop blesses the crowd from the altar step, two fingers raised, the
crozier planted beside him. He has to know the words by heart tonight: the cathedral's cat is asleep on the open missal.

Pointed miter with a cleft and two lappets, long beard, cope with jeweled borders, a clasp and a shield-shaped hood, stole
over a lace-hemmed alb. The holy symbol is a plain sun (miter, crook of the crozier). Base: cornerwise marble tiles with
inlays, round altar step, tall candlestick, smoking censer with its chains, kneeling cushion with the missal and the cat.

NPC of the Cathedral (`village:capital_cathedral`); the SRD has no bishop, so the base carries the Priest stand-in (HP 27).
"""
from detailkit import rustmodel

META = {"name": "Bishop", "diam": 25.0, "size": "M", "height": 27.8, "color": (176, 150, 112)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "bishop", "armor": "none",
        "weapons": [], "gear": ["crozier", "missal", "holy symbol", "censer", "candlestick", "cushion"],
        "features": ["miter", "cope with a hood", "stole", "long beard", "sleeping cat", "altar step"],
        "pose": "blessing the crowd with two raised fingers, the crozier in the other hand"}


def build():
    return rustmodel.build("bishop")  # dnd-models/src/models/bishop.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bishop.py",
#  "items": [
#   {"id": "detail:bishop", "name": "Bishop", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 27.8, "hp": 27, "armor_class": 13, "challenge": 2.0, "stat_block": "Priest (SRD 5.1)", "engraved": "HP 27 (Priest)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["temple", "urban"],
#     "features": ["altar step", "cope with a hood", "long beard", "miter", "sleeping cat", "stole"],
#     "gear": ["candlestick", "censer", "crozier", "cushion", "holy symbol", "missal"],
#     "pose": ["blessing the crowd with two raised fingers, the crozier in the other hand"],
#     "race": ["human"],
#     "role": ["bishop"]}}
#  ]}
# ///
