"""Cailleach, Medium, 25 mm base: the divine hag of winter in Scottish and Irish (and Manx) folklore, the
Cailleach Bheur or Cailleach Bhéarra, a giant old woman with a blue-grey face, one eye in the middle of her
forehead, rust-red teeth and hair white as frost. She rules from Samhain to Bealltainn; with her staff (the
slachdan) she strikes the ground and freezes it, and the hills of Scotland and Ireland are the stones that fell
from her apron as she strode over the land. Here she stands on a frozen hilltop in a plaid shawl drawn over her
head, the slachdan driven into the ground with frost spreading from its foot, and the lap of her apron held up
in her other hand, heavy with boulders.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops` without its face details), tall,
the back bowed and the head thrust forward.
- Face: one large eye in the middle of the brow under a heavy lid, a long hooked nose, sunken cheeks, a jutting
  chin and two long teeth standing up over the upper lip.
- Hair: long, stiff, frost-matted locks falling from under the hood over her shoulders and breast.
- Clothing: a plaid shawl over her head and shoulders (its sett left to the painter), finished
  with a knotted fringe; a long, heavy skirt in deep folds to the ground; the apron gathered up in her
  left fist into a sling holding five boulders.
- The slachdan: a knotted blackthorn staff with a burl at its head, gripped in her right fist, its foot driven
  into the ground; frost radiates from it as a star of ridges and a ring of leaning ice crystals.

Base (rocky): a hilltop with a small cairn behind her, two boulders fallen from the apron at her feet and two
tufts of frosted heather.

FDM: thicker crystals, fringe and heather stems.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Cailleach", "diam": 25.0, "size": "M", "height": 27.0, "color": (150, 160, 178)}
TAGS = {"category": "monster", "race": "cailleach", "creature_type": "fey", "role": "winter hag",
        "weapons": ["staff"], "gear": ["slachdan", "plaid shawl", "apron of stones"], "armor": "none",
        "features": ["one eye", "blue face", "red teeth", "frost-white hair", "hooked nose", "frost", "cairn"],
        "pose": "striking the ground with her staff, frost spreading, apron of boulders held up"}
INFO = {}


def build():
    return rustmodel.build("cailleach", INFO)  # dnd-models/src/models/cailleach.rs


def measure_height(m):
    """Top of the hood above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cailleach.py",
#  "items": [
#   {"id": "detail:cailleach", "name": "Cailleach", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/cailleach.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["arctic", "hills", "mountain"],
#     "features": ["blue face", "cairn", "frost", "frost-white hair", "hooked nose", "one eye", "red teeth"],
#     "gear": ["apron of stones", "plaid shawl", "slachdan"],
#     "origin": ["irish", "scottish"],
#     "pose": ["striking the ground with her staff, frost spreading, apron of boulders held up"],
#     "race": ["cailleach"],
#     "role": ["winter hag"],
#     "weapons": ["staff"]}}
#  ]}
# ///
