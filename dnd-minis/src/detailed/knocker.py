"""Knocker, Small, 25 mm base: the mine spirit of Cornish and Devon folklore (the knacker, the bucca of
the tin mines, the Tommyknocker of the miners who took him to America), a wizened little man about two
feet high who lives deep in the workings and is heard tapping in the rock. Miners who heard his knocking
followed it to rich lodes, or took it as a warning of a coming fall; they left him the last crust of their
pasty and never whistled or swore underground, for fear of angering him. He is shown at a lode in the rock
face, hunched over a chisel with a hammer raised to strike, a tallow candle stuck to the front of his hat.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `boot_ops`, `head_ops`),
small, stooped and big-headed.
- Head: big and wizened, a long hooked nose, deep-set eyes under bushy brows, a wide crafty grin, big
  pointed ears, straggling hair under a round felt miner's hat with a lump of clay and a tallow candle
  on the front, and a long forked beard down over his chest.
- Clothes: a smock to mid-thigh, a broad belt with a buckle and a pouch, patched trousers, boots.
- Hands: his left holds a chisel against the lode, his right raises a short hammer (`human.fist_ops`).

Base (rocky): a rugged outcrop of granite with a lode of tin crystals and chisel marks, rubble
and ore chips at its foot, the crust of a pasty left for him on a flat stone, a spare candle stub in
its clay lump, and a pick laid down.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Knocker", "diam": 25.0, "size": "S", "height": 14.0, "color": (118, 104, 88)}
TAGS = {"category": "monster", "race": "knocker", "creature_type": "fey", "role": "trickster",
        "weapons": ["hammer"], "gear": ["chisel", "miner's hat", "tallow candle", "belt pouch", "pick", "pasty"],
        "armor": "none", "features": ["long beard", "hooked nose", "pointed ears", "wizened face"],
        "pose": "hunched, chiselling the rock"}
INFO = {}


def build():
    return rustmodel.build("knocker", INFO)  # dnd-models/src/models/knocker.rs


def measure_height(m):
    """Top of the head (the candle flame) above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/knocker.py",
#  "items": [
#   {"id": "detail:knocker", "name": "Knocker", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 14.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["caves", "hills", "mountain"],
#     "features": ["hooked nose", "long beard", "pointed ears", "wizened face"],
#     "gear": ["belt pouch", "chisel", "miner's hat", "pasty", "pick", "tallow candle"],
#     "origin": ["britannic"],
#     "pose": ["hunched, chiselling the rock"],
#     "race": ["knocker"],
#     "role": ["trickster"],
#     "weapons": ["hammer"]}}
#  ]}
# ///
