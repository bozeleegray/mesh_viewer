"""Grindylow, Small, 25 mm base: the water demon of English folklore, from Yorkshire and Lancashire, a
bogeyman that lurks in ponds, meres and marsh pools and seizes children who come too close to the edge,
dragging them under with its long arms. Like Jenny Greenteeth and Peg Powler it was a nursery bogey, told of
to keep children away from deep water. It is shown risen to the waist out of a weedy pond, one long arm
stretched out over the water toward the viewer with its clawed fingers trailing in the surface, the other
clawing at the water by a stone on the bank, its wide mouth open on rows of needle teeth.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`), gaunt, hunched and long-armed; the legs
are under the water and are not built.
- Head: big and round-skulled, bulging round eyes under a heavy brow, a flat slit-nosed snout, a wide gaping
  mouth with needle teeth in both jaws, finned ears swept back, and long lank hair like pondweed hanging
  down the back and over the shoulders into the water.
- Body: a starved ribcage (rib grooves, a spine ridge of knobs), clammy skin noise, a dorsal fin-crest of
  spines down the nape, and pondweed draped over one shoulder.
- Hands: the ghoul's long knuckled hands with hooked talons (`ghoul._hand`): the right reaching forward,
  palm down, fingers dipping into the water; the left clawing down at the edge of the bank.

Base (rocky): a pond: the water surface with ripples spreading from its waist and from its trailing
fingers, a stony bank behind it with reeds and a bulrush, lily pads with a flower, and a child's wooden toy
boat with a sail drifting just out of reach, the lure.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Grindylow", "diam": 25.0, "size": "S", "height": 13.0, "color": (92, 116, 98)}
TAGS = {"category": "monster", "race": "grindylow", "creature_type": "fey", "role": "ambusher",
        "weapons": ["claws", "bite"], "gear": ["toy boat"], "armor": "none",
        "features": ["long arms", "needle teeth", "bulging eyes", "weed hair", "fin ears", "gaunt"],
        "pose": "rising from a pond, reaching"}
INFO = {}


def build():
    return rustmodel.build("grindylow", INFO)  # dnd-models/src/models/grindylow.rs


def measure_height(m):
    """Top of the skull or ear fins above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/grindylow.py",
#  "items": [
#   {"id": "detail:grindylow", "name": "Grindylow", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 13.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["hills", "swamp", "water"],
#     "features": ["bulging eyes", "fin ears", "gaunt", "long arms", "needle teeth", "weed hair"],
#     "gear": ["toy boat"],
#     "origin": ["britannic"],
#     "pose": ["rising from a pond, reaching"],
#     "race": ["grindylow"],
#     "role": ["ambusher"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
