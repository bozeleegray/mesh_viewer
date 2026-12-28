"""Bean-nighe, Medium, 25 mm base: the washer at the ford of Scottish Highland folklore, a small, stooped
crone who kneels at a lonely stream washing the grave-clothes of those about to die. She has one nostril, one
long front tooth and the webbed feet of a duck. She looks up here from her wringing, at whoever has come to ask
whose shroud it is.

Detail pass (modelled from scratch; she was a bald egg of a head on a bell of a skirt):
- Head: hooked nose with its single nostril, sunken cheeks, bagged eyes under a heavy brow, a thin mouth with the
  one tooth over its lip, a jutting chin, wet hair hanging out of the hood.
- Clothes: a hooded plaid with a woven check and a torn hem; pushed-up sleeves; a heavy
  skirt that spreads in folds over her knees and the rock.
- Hands and feet: bony fists closed round the shroud; webbed feet behind her, soles up.
- Shroud: wrung into a rope between the fists, water running out of it; one end hangs in pleats into the stream
  and drifts on the current.
- Base: a bedded rock bank over running water, a washing stone with a dead man's shirt on it (the sword cut over
  the heart), the washing beetle, a coopered tub of laundry, and rushes.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Bean-nighe", "diam": 25.0, "size": "M", "height": 17.0, "color": (120, 132, 116)}
TAGS = {"category": "monster", "race": "bean-nighe", "creature_type": "fey", "role": "omen",
        "weapons": [], "gear": ["shroud", "hooded plaid", "washing beetle", "wash tub", "shirt"], "armor": "none",
        "features": ["hood", "hooked nose", "single tooth", "webbed feet", "lank hair", "stream"],
        "pose": "kneeling at a stream, wringing a shroud"}
INFO = {}


def build():
    return rustmodel.build("bean_nighe", INFO)  # dnd-models/src/models/bean_nighe.rs


def measure_height(m):
    """Top of the hood above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bean_nighe.py",
#  "items": [
#   {"id": "detail:bean_nighe", "name": "Bean-nighe", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/bean_nighe.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["water"],
#     "features": ["hood", "hooked nose", "lank hair", "single tooth", "stream", "webbed feet"],
#     "gear": ["hooded plaid", "shirt", "shroud", "wash tub", "washing beetle"],
#     "origin": ["scottish"],
#     "pose": ["kneeling at a stream, wringing a shroud"],
#     "race": ["bean-nighe"],
#     "role": ["omen"]}}
#  ]}
# ///
