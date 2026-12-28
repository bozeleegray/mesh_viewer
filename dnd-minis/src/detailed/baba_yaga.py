"""Baba Yaga, Medium, 25 mm base: the bony-legged witch of Slavic folklore, a hideous old woman who lives
deep in the forest in a hut that stands on chicken legs, behind a fence of bones topped with skulls whose eye
sockets glow. She flies through the woods standing in a great wooden mortar, rowing the air with its pestle
and sweeping away her tracks behind her with a broom. Here her mortar lurches up to the gate of the bone
fence: she leans out over its rim, hunched and grinning with her iron teeth, the pestle swung up over her
head in her right fist, the broom trailing from her left and brushing out the trail behind her.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops` without its face details),
waist-deep in the mortar, the back bowed and the head thrust forward.
- Face: deep-set eyes under heavy brows, a long hooked nose with a wart, sunken cheeks, a jutting chin turned
  up toward the nose, and a wide grin showing a row of iron teeth.
- Kerchief: a peasant headscarf over her head, framing the face, knotted under the chin with two short
  tails; wisps of lank hair escaping over the brow. A shawl with a knotted fringe over the shoulders and a
  string of beads on the breast.
- Mortar: a hollowed log, wider at the mouth, with a rolled lip, the wood's grain running up its sides, a
  split and a knot hole; tilted forward as it comes to a stop. The pestle has a club-like grinding end.
- Broom: a besom of birch twigs bound with two withies to a crooked handle; the twigs splay over the ground
  behind the mortar.

Base (earth): a fence post of lashed bones topped with a skull, toadstools at its foot, and the three-toed
footprints of her hut's great chicken legs pressed into a patch of mud.

FDM: thicker twigs, fringe, teeth and bead string; the whole figure grows 0.1 mm.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Baba Yaga", "diam": 25.0, "size": "M", "height": 31.0, "color": (120, 96, 78)}
TAGS = {"category": "monster", "race": "baba yaga", "creature_type": "fey", "role": "forest witch",
        "weapons": ["pestle"], "gear": ["mortar", "broom", "kerchief", "shawl", "beads"], "armor": "none",
        "features": ["iron teeth", "hooked nose", "wart", "bone fence", "skull", "chicken-leg footprints",
                     "toadstools"],
        "pose": "riding her mortar, pestle swung overhead, sweeping her tracks with a broom"}
INFO = {}


def build():
    return rustmodel.build("baba_yaga", INFO)  # dnd-models/src/models/baba_yaga.rs


def measure_height(m):
    """Top of the raised pestle above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/baba_yaga.py",
#  "items": [
#   {"id": "detail:baba_yaga", "name": "Baba Yaga", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "forest", "shadowfell"],
#     "features": ["bone fence", "chicken-leg footprints", "hooked nose", "iron teeth", "skull", "toadstools", "wart"],
#     "gear": ["beads", "broom", "kerchief", "mortar", "shawl"],
#     "origin": ["slavic"],
#     "pose": ["riding her mortar, pestle swung overhead, sweeping her tracks with a broom"],
#     "race": ["baba yaga"],
#     "role": ["forest witch"],
#     "weapons": ["pestle"]}}
#  ]}
# ///
