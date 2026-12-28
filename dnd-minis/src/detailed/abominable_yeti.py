"""Abominable Yeti, Huge, on the 50 mm Large base like the other Huge figures: the giant of the yetis, wading forward
over an ice shelf with a block torn from the glacier hoisted over one shoulder, its breath frozen in spikes before it.

Kept distinct from the Yeti (an ape-faced beast rearing to roar on a snowfield): twice the bulk, stooped so the head hangs
in front of the shoulders, walking on the knuckles of the left fist, horned, and about to throw.

Body: lofts and muscles (`loft.Loft`, `loft.muscle`), a barrel chest over a narrow rump, long arms and short legs.
Coat: flat overlapping locks (`loft.lock`), a cape over the shoulders, fringes under the forearms, breeches, a beard;
the face, chest, hands and feet are bare and creased. Icicles hang from the forearms and the beard.
Head: heavy brow with two ram-like horns ringed with growth ridges, small deep eyes, a flat nose, a wide gape with four
tusks and a tongue. Hands: four thick fingers with hooked claws (`_hand`), closed round the block and knuckled under.

Base: a shelf of split ice with a crack through it, a fan of ice spikes leaning away from the mouth, and, caught in
them, a helmet and an upright sword.

No SRD stat block, so the base carries the name only. The size (Huge) is as listed on aidedd.org for
the 2024 rules; it was not checked against the book.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Abominable Yeti", "diam": 50.0, "size": "L", "height": 46.0, "color": (214, 220, 228)}
TAGS = {"category": "monster", "race": "yeti", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["claws", "cold breath", "ice block"], "gear": [], "armor": "none",
        "features": ["shaggy fur", "horns", "tusks", "claws", "icicles", "frozen breath", "ice shelf", "helmet", "sword"],
        "pose": "stooped on one fist, an ice block raised to throw"}
INFO = {}


def build():
    return rustmodel.build("abominable_yeti", INFO)  # dnd-models/src/models/abominable_yeti.rs


def measure_height(m):
    """Top of the skull between the horns above the base top (raised arm and block excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/abominable_yeti.py",
#  "items": [
#   {"id": "detail:abominable_yeti", "name": "Abominable Yeti", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 46.0, "preview": "dnd-minis/previews/detail/abominable_yeti.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["arctic", "mountain"],
#     "features": ["claws", "frozen breath", "helmet", "horns", "ice shelf", "icicles", "shaggy fur", "sword", "tusks"],
#     "pose": ["stooped on one fist, an ice block raised to throw"],
#     "race": ["yeti"],
#     "role": ["brute"],
#     "weapons": ["claws", "cold breath", "ice block"]}}
#  ]}
# ///
