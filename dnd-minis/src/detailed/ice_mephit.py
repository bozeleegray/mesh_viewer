"""Ice Mephit, Small, 25 mm base: the show-off among the mephits, figure-skating on a frozen pond. It glides on one blade
of ice, the other leg stretched out behind, arms flung wide and wings thrown up, and laughs at whoever is watching.

Body: cut in flat facets like split ice, with a spine, horns, ears and swept-back crown of six-sided crystals, a long
icicle nose, a beard of icicles, and more of them on the elbows and the wings. The knitted scarf that flies behind it is
stolen; ice sprays up from under the skate.

Base: a pond with the tracks of the skates, snow blown up along the rim. The scarf's owner, an ice fisher, went down the
fishing hole, and the mephit froze it over: two boots stick out of the ice. A snowman wears the fisher's bobble hat and one
mitten, and the catch stands by in a bucket.

Engraved HP 21 (SRD 5.1 Ice Mephit).

Conventions: millimetres, Z up, the mephit faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ice Mephit", "diam": 25.0, "size": "S", "height": 20.0, "color": (168, 196, 214)}
TAGS = {"category": "monster", "race": "mephit", "creature_type": "elemental", "role": "trickster",
        "weapons": ["claws", "frost breath"], "gear": ["ice skates", "scarf"], "armor": "none",
        "features": ["wings", "horns", "icicles", "ice crown", "open jaw", "claws", "snowman", "frozen pond", "boots in the ice",
                     "bucket of fish"],
        "pose": "figure skating"}
INFO = {}


def build():
    return rustmodel.build("ice_mephit", INFO)  # dnd-models/src/models/ice_mephit.rs


def measure_height(m):
    """Top of the head (through the ice crown) above the base top."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ice_mephit.py",
#  "items": [
#   {"id": "detail:ice_mephit", "name": "Ice Mephit", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/ice_mephit.jpg", "hp": 21, "armor_class": 11, "challenge": 0.5, "stat_block": "Ice Mephit (SRD 5.1)", "engraved": "HP 21",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["cold", "slashing"],
#     "environment": ["arctic", "mountain", "plane-of-air", "plane-of-water"],
#     "features": ["boots in the ice", "bucket of fish", "claws", "frozen pond", "horns", "ice crown", "icicles", "open jaw", "snowman", "wings"],
#     "gear": ["ice skates", "scarf"],
#     "immunity": ["cold", "poison"],
#     "pose": ["figure skating"],
#     "race": ["mephit"],
#     "role": ["trickster"],
#     "vulnerability": ["bludgeoning", "fire"],
#     "weapons": ["claws", "frost breath"]}}
#  ]}
# ///
