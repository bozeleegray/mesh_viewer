"""Cù-sìth, Large, 50 mm base: the fairy hound of Scottish folklore, dark green and shaggy, as big as a young bull,
with paws as broad as a man's hand and a long tail coiled or plaited over its back. It hunts in silence and then bays
three times; whoever is not safe by the third is overtaken by terror. Nursing women it drives off to the fairy mound,
to give milk to the children there. Here it stands with its forepaws up on the lintel of the mound's door, head
thrown back, at the third bay; the milkmaid's pail and stool lie where she dropped them.

Detail pass (modelled from scratch; it stood stiffly on a bare base, on the Dire Wolf's kit):
- Body: lofted barrel, neck and skull climbing the mound, with separate muscles over the shoulder, forearm, thigh and
  gaskin. The face is meshed on a finer grid: open jaws with a full set of teeth, a curling tongue, beard and brows.
- Coat: every lock is a flat, S-curved blade (`loft.lock`): ruff, throat, shoulders, saddle, belly fringe, breeches.
- Tail: a true three-strand plait, each strand of three cords, in a flat coil over the loins, tied off with a tuft.
- Base: a turf mound (sìthean) with a drystone front and an open door of two jambs and a carved lintel; a leaning
  stone with a triple spiral; the staved pail on its side in its spilled milk; the milking stool; heather; the
  hound's own broad tracks.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Cu-sith", "diam": 50.0, "size": "L", "height": 39.0, "color": (74, 108, 80)}
TAGS = {"category": "monster", "race": "cu-sith", "creature_type": "fey", "role": "fairy hound",
        "weapons": ["bite", "claws"], "gear": [], "armor": "none",
        "features": ["giant hound", "shaggy coat", "coiled tail", "plaited tail", "huge paws", "fangs", "claws", "fur",
                     "fairy mound", "standing stone", "milk pail"],
        "pose": "forepaws up on the door of a fairy mound, head thrown back, baying"}
INFO = {}


def build():
    return rustmodel.build("cu_sith", INFO)  # dnd-models/src/models/cu_sith.rs


def measure_height(m):
    """Top of the skull above the base top (forelock, ears and nose excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cu_sith.py",
#  "items": [
#   {"id": "detail:cu_sith", "name": "Cu-sith", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 39.0, "preview": "dnd-minis/previews/detail/cu_sith.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "hills"],
#     "features": ["claws", "coiled tail", "fairy mound", "fangs", "fur", "giant hound", "huge paws", "milk pail", "plaited tail", "shaggy coat", "standing stone"],
#     "origin": ["irish", "scottish"],
#     "pose": ["forepaws up on the door of a fairy mound, head thrown back, baying"],
#     "race": ["cu-sith"],
#     "role": ["fairy hound"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
