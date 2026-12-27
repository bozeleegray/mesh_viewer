"""Shellycoat, Small, 25 mm base: the bogle of the burns and rivers of Scottish folklore, known also on the
Northumbrian side of the Border, a stream spirit that wears a coat of shells that clatter as it moves. It
was said to cry out from the water like a drowning man, so that travellers searched the bank in the dark
and wandered off the road after it, and then it laughed at them. Here it stands knee-deep in a burn,
hunched under its coat of shells, one hand cupped to its mouth to call and the other beckoning.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`) at a lean, long-armed bogle's
proportions, stooped forward and turned a little to its right.
- Head: a long, gaunt face with a long drooping nose, large round eyes under a heavy brow, hollow cheeks,
  the mouth open wide to call, a pointed chin; strands of lank river weed for hair hang from under the hood.
- The coat: a hooded cape over its back and shoulders, falling past its knees, open at the front over a
  thin, ribbed chest, covered in overlapping scallop and cockle shells (`_Scallop`: a domed fan with radial
  ribs and hinge ears, backed solid into the coat), tilted so their lips stand proud like scales; limpets on the crown of the hood; strings of
  mussel shells hang rattling from the hem and the elbows.
- Hands: the Ghoul's long, bony hands; the right one cupped beside its open mouth, the left held out low
  with the fingers curled, beckoning.
- Legs: thin shanks disappearing into the water, ripple rings round them.

Base (rocky): a burn runs across the base, its surface rippled, with a wake curling round the bogle's legs;
pebbles and a mossy boulder on the banks, rushes on the far bank, a flat stepping stone, and on the near
bank the lantern a traveller dropped while looking for the drowning man.

FDM: thicker shells, mussels, cords, weed strands and lantern bail; shell ribs are coarser.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Shellycoat", "diam": 25.0, "size": "S", "height": 21.0, "color": (150, 138, 118)}
TAGS = {"category": "monster", "race": "shellycoat", "creature_type": "fey", "role": "trickster",
        "weapons": ["claws"], "gear": ["coat of shells", "hood"], "armor": "scale",
        "features": ["coat of shells", "scallop shells", "mussel shells", "limpets", "long nose", "river weed hair",
                     "long fingers", "burn", "dropped lantern"],
        "pose": "knee-deep in a burn, one hand cupped to its mouth calling, the other beckoning"}
INFO = {}


def build():
    return rustmodel.build("shellycoat", INFO)  # dnd-models/src/models/shellycoat.rs


def measure_height(m):
    """Top of the hood above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shellycoat.py",
#  "items": [
#   {"id": "detail:shellycoat", "name": "Shellycoat", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 21.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "hills", "water"],
#     "features": ["burn", "coat of shells", "dropped lantern", "limpets", "long fingers", "long nose", "mussel shells", "river weed hair", "scallop shells"],
#     "gear": ["coat of shells", "hood"],
#     "origin": ["britannic", "scottish"],
#     "pose": ["knee-deep in a burn, one hand cupped to its mouth calling, the other beckoning"],
#     "race": ["shellycoat"],
#     "role": ["trickster"],
#     "weapons": ["claws"]}}
#  ]}
# ///
