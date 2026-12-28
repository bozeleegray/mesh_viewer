"""Wulver, Medium, 25 mm base: the wolf-headed man of Shetland folklore, a solitary, peaceable creature
with a man's body covered in short brown hair and the head of a wolf. He fishes from a rock in the water, the
Wulver's Stane, and leaves his catch on the windowsills of poor families. He sits on it here with a coalfish on
the line, too busy with it to see the gull robbing his creel.

Detail pass (modelled from scratch; he was a stiff standing figure with a bent wire for a rod):
- Head: long muzzle with a nose pad, a lip line and two fangs, brow ridges over deep eyes, hollow ears, cheek
  locks and a ruff that runs into a mane down the back.
- Body: lean and sinewy, in short hair that lies along each limb, with longer locks at the elbows, chest and
  shins; hands that close round the rod; clawed feet, one braced on a ledge, one trailing its toes in the sea.
- Clothes: torn wool breeches with a patch, a rope belt, a sheathed gutting knife and a coil of spare line.
- Rod: a knotty driftwood pole, bent by the fish that breaks the surface in a crown of spray.
- Base: a layered rock stack with limpets, mussels and bladder wrack, a swell that foams against it, a woven
  creel of fish, and a gull on its rim with one in its beak.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Wulver", "diam": 25.0, "size": "M", "height": 21.0, "color": (146, 116, 88)}
TAGS = {"category": "monster", "race": "wulver", "creature_type": "fey", "role": "hermit",
        "weapons": ["claws"], "gear": ["fishing rod", "fish", "breeches", "creel", "gutting knife"], "armor": "none",
        "features": ["wolf head", "fur", "pointed ears", "clawed feet", "gull"], "pose": "seated on a sea rock, landing a fish"}
INFO = {}


def build():
    return rustmodel.build("wulver", INFO)  # dnd-models/src/models/wulver.rs


def measure_height(m):
    """Top of the skull above the base top (ears excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wulver.py",
#  "items": [
#   {"id": "detail:wulver", "name": "Wulver", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/wulver.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["coast", "water"],
#     "features": ["clawed feet", "fur", "gull", "pointed ears", "wolf head"],
#     "gear": ["breeches", "creel", "fish", "fishing rod", "gutting knife"],
#     "origin": ["scottish"],
#     "pose": ["seated on a sea rock, landing a fish"],
#     "race": ["wulver"],
#     "region": ["shetland"],
#     "role": ["hermit"],
#     "weapons": ["claws"]}}
#  ]}
# ///
