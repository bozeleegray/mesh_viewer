"""Baobhan sith, Medium, 25 mm base: the blood-drinking fairy woman of the Scottish Highlands, a female
spirit of Scottish folklore who appears to hunters in the hills as a beautiful woman in a long green dress.
She dances with them through the night and drains their blood with her long fingernails; the trailing
gown hides the deer's hooves she has in place of feet. She is caught mid-dance outside a hunters' shieling
fire, turning, her right arm raised over her head and her left hand held out to beckon the next partner,
the swirl of the skirt lifting its front hem just enough to show the cloven hooves.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`), slender and tall.
- Gown: a fitted bodice laced down the front, a girdle cord at the waist with a hanging end, and a long
  skirt in deep folds that twist round her as she turns; the front hem lifted, the back trailing on the
  ground. Long fitted sleeves ending in bell cuffs.
- Hooves: two deer legs below the hem, slender pasterns with fetlock tufts, dewclaws and cloven hooves;
  the right planted, the left raised on its tip behind it in the turn.
- Head: a fine face with a half smile, a slim circlet, and long loose hair swinging out with the turn.
- Hands: slender (`ghoul._hand`) with long, pointed fingernails.

Base (rocky): the moor at night, with heather tufts, the shieling's fire in a ring of stones, the hunter's
dropped bonnet with its toorie, his dirk lying in the heather, and her own cloven hoofprints in a patch of
peat.

FDM: the whole figure grows 0.12 mm; the hair locks, fingernails, girdle cord, flames and heather are
thicker.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Baobhan Sith", "diam": 25.0, "size": "M", "height": 26.0, "color": (96, 140, 104)}
TAGS = {"category": "monster", "race": "baobhan sith", "creature_type": "fey", "role": "seductress",
        "weapons": ["fingernails"], "gear": ["green gown", "circlet", "girdle"], "armor": "none",
        "features": ["deer hooves", "long hair", "long fingernails", "hoofprints", "campfire", "heather"],
        "pose": "dancing, arm raised, beckoning"}
INFO = {}


def build():
    return rustmodel.build("baobhan_sith", INFO)  # dnd-models/src/models/baobhan_sith.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/baobhan_sith.py",
#  "items": [
#   {"id": "detail:baobhan_sith", "name": "Baobhan Sith", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "preview": "dnd-minis/previews/detail/baobhan_sith.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "hills", "mountain"],
#     "features": ["campfire", "deer hooves", "heather", "hoofprints", "long fingernails", "long hair"],
#     "gear": ["circlet", "girdle", "green gown"],
#     "origin": ["scottish"],
#     "pose": ["dancing, arm raised, beckoning"],
#     "race": ["baobhan sith"],
#     "role": ["seductress"],
#     "weapons": ["fingernails"]}}
#  ]}
# ///
