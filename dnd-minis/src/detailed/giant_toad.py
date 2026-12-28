"""Giant Toad (#1092), Large, 50 mm base: a fat old marsh toad halfway through swallowing an adventurer.

- Pose: sitting square on its haunches, throat swollen, eyes half shut with contentment. A pair of booted legs kicks out of
  the mouth, one bent up, one dangling; an arm has got out at the corner of the lips and gropes for help. The other hand
  is already on the inside: its palm and fingers push the skin of the right flank outward.
- Skin: warts of mixed sizes with pores, crowded on the back and haunches and absent from the belly; kidney-shaped parotoid
  glands behind the eyes, ringed eardrums, heavy lids, bar pupils, folds at the throat, four-fingered hands, webbed hind feet.
- Base: marsh mud with a rippled puddle; the victim's sword stuck upright in the mud, their round shield under the toad's left
  hand, a cluster of toadstools and the skull of an earlier meal at the back.
"""
from detailkit import rustmodel

META = {"name": "Giant Toad", "diam": 50.0, "size": "L", "height": 25.6, "color": (138, 134, 88)}
TAGS = {"category": "monster", "race": "giant toad", "creature_type": "beast", "role": "animal", "weapons": [],
        "gear": ["swallowed adventurer", "sword", "round shield", "toadstools", "skull"], "armor": "none",
        "features": ["open mouth", "warts", "parotoid glands", "webbed feet", "bulging eyes"],
        "pose": "sitting, swallowing an adventurer whose legs kick out of its mouth"}
INFO = {}


def build():
    return rustmodel.build("giant_toad", INFO)  # dnd-models/src/models/giant_toad.rs


def measure_height(m):
    """Top of the eyes above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_toad.py",
#  "items": [
#   {"id": "detail:giant_toad", "name": "Giant Toad", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 25.6, "preview": "dnd-minis/previews/detail/giant_toad.jpg", "hp": 39, "armor_class": 11, "challenge": 1.0, "stat_block": "Giant Toad (SRD 5.1)", "engraved": "HP 39",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "poison"],
#     "environment": ["forest", "jungle", "swamp", "water"],
#     "features": ["bulging eyes", "open mouth", "parotoid glands", "warts", "webbed feet"],
#     "gear": ["round shield", "skull", "swallowed adventurer", "sword", "toadstools"],
#     "pose": ["sitting, swallowing an adventurer whose legs kick out of its mouth"],
#     "race": ["giant toad"],
#     "role": ["animal"]}}
#  ]}
# ///
