"""Anzû, Large, 50 mm base: the storm bird of Mesopotamian myth (Sumerian Imdugud), a giant eagle with the head of
a lion, which stole the Tablet of Destinies from Enlil and fled to the mountains. It stands on its crag as on the
copper relief from Tell al-'Ubaid (British Museum, museum number 114308): front on, wings spread, each foot clamped on the
haunches of a stag.

Detail pass: rebuilt at full size (it was a small ringed barrel of a body, scaled up from the 25 mm frame).
- Head: roaring, with an angled brow, folds of a snarl over the muzzle, teeth and tongue, round ears, and a mane of
  swept locks in rings that runs down into the hackles of the breast.
- Wings: spread wide and hanging, the arm under real plumage: primaries, secondaries and tertials, each with a shaft
  and barbs, under three rows of coverts on both faces.
- Body: a deep breast shingled with feathers that follow its form, feathered thighs, a tail fanned down the rock behind.
- Feet: scutes on the shank, toes that follow the stags' haunches, hooked talons.
- Stags: two, back to back, brought down with their legs folded, heads up, with branching antlers and a neck ruff.
- Tablet: the Tablet of Destinies, ruled in columns and pressed with wedges, propped against the crag.

Base (rocky): a crag of split, ledged blocks, and scree.

The feathers are the Thunderbird's (`thunderbird._feather`); the rock is its shard, stretched for the ledge.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Anzû", "diam": 50.0, "size": "L", "height": 34.0, "color": (150, 118, 78)}
TAGS = {"category": "monster", "race": "anzu", "creature_type": "monstrosity", "role": "storm bird",
        "weapons": ["bite", "talons"], "gear": ["tablet of destinies"], "armor": "none",
        "features": ["lion head", "eagle body", "wings", "mane", "talons", "fan tail", "stags", "crag"],
        "pose": "standing on two stags, wings spread, roaring"}
INFO = {}


def build():
    return rustmodel.build("anzu", INFO)  # dnd-models/src/models/anzu.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/anzu.py",
#  "items": [
#   {"id": "detail:anzu", "name": "Anzû", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/anzu.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["mountain"],
#     "features": ["crag", "eagle body", "fan tail", "lion head", "mane", "stags", "talons", "wings"],
#     "gear": ["tablet of destinies"],
#     "origin": ["mesopotamian"],
#     "pose": ["standing on two stags, wings spread, roaring"],
#     "race": ["anzu"],
#     "role": ["storm bird"],
#     "weapons": ["bite", "talons"]}}
#  ]}
# ///
