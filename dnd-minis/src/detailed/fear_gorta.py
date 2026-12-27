"""Fear gorta, Medium, 25 mm base: the "man of hunger" of Irish folklore, a phantom of famine who wanders
the roads and the fields in the shape of a starving old man, so thin his bones show through his skin, begging
alms from those he meets. Whoever shares food with him is rewarded with good fortune; whoever turns him away
is cursed with ill luck. Some tellings tie him to the féar gortach, the "hungry grass", a cursed patch of
ground (said to grow where a famine victim lies unburied) that strikes anyone who walks over it with sudden,
crippling hunger. Here he stands at the edge of a blighted potato field, stooped over a blackthorn stick,
holding out an empty hand for a crust.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops` without its face
details), wasted to skin and bone: the back bowed, the head thrust forward on a stringy neck.
- Face: a skull under the skin: deep sockets with staring eyes, hollow temples and cheeks, sharp cheekbones,
  a long thin nose, the mouth hanging open on a few long teeth, big ears standing out from the shrunken head.
  A bald crown with a few lank strands round the back and sides, and a thin straggling beard.
- Body: a torn shirt hanging open on a sunken chest with every rib standing out and a hollow belly; a long,
  tattered frieze coat, out at the elbows, its skirt in rags to the knees, tied at the waist with a hank of
  rope; stringy neck tendons and a jutting collarbone.
- Limbs: stick-thin bare shins with knobbed knees below the coat's rags, bony bare feet; the coat sleeves
  torn off short, the forearms bare and bony.
- Hands: long and skeletal (`ghoul._hand`, short nails). The left is held out, palm up, begging; the right
  is clamped on the knob of a knotted blackthorn stick planted in front of him.

Base (earth): the lazy-bed ridges of a blighted potato field running across the base behind him, the
haulms withered and collapsed, rotten potatoes turned up in the furrow; tufts of the hungry grass at his
feet; an empty, overturned wicker basket (a skib) and a field stone.

FDM: thicker ribs, fingers, stick thorns, hair strands, haulms, grass blades and rag ends.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Fear Gorta", "diam": 25.0, "size": "M", "height": 26.0, "color": (128, 118, 100)}
TAGS = {"category": "monster", "race": "fear gorta", "creature_type": "undead", "role": "famine phantom",
        "weapons": ["blackthorn stick"], "gear": ["blackthorn stick", "frieze coat", "rope belt", "basket"],
        "armor": "none",
        "features": ["emaciated", "ribs", "skull face", "beggar", "bald", "thin beard", "bare feet",
                     "potato blight", "lazy beds", "hungry grass", "basket"],
        "pose": "stooped over a blackthorn stick, holding out an empty hand to beg"}
INFO = {}


def build():
    return rustmodel.build("fear_gorta", INFO)  # dnd-models/src/models/fear_gorta.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fear_gorta.py",
#  "items": [
#   {"id": "detail:fear_gorta", "name": "Fear Gorta", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["grassland", "hills", "shadowfell", "urban"],
#     "features": ["bald", "bare feet", "basket", "beggar", "emaciated", "hungry grass", "lazy beds", "potato blight", "ribs", "skull face", "thin beard"],
#     "gear": ["basket", "blackthorn stick", "frieze coat", "rope belt"],
#     "origin": ["irish"],
#     "pose": ["stooped over a blackthorn stick, holding out an empty hand to beg"],
#     "race": ["fear gorta"],
#     "role": ["famine phantom"],
#     "weapons": ["blackthorn stick"]}}
#  ]}
# ///
