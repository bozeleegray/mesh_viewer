"""Jinni of the Brass Jar, Large, 50 mm base: the jinni of Arabian folklore that a fisherman hauls up in his net, sealed in
a brass jar, in the One Thousand and One Nights; here a sea-jinni, loosed with the water he was sunk in.

The jar lies on a rock with the net still round it and its lead stopper, stamped with the seal of Solomon, beside it;
the sea it held pours out of the mouth, turns upward in a waterspout and becomes the jinni from the hips up.
- Head: scowling brow, broad flat nose, webbed ears, a rayed fin from the brow to the nape, a circlet with a pearl, a
  beard and moustache of running water in locks with curled ends.
- Body: heavy chest and belly, overlapping scales on the back, flanks and upper arms, a finned spine, scallop shells
  on the shoulders, a twisted cord with a shell clasp at the waist, bracers with a fin on each forearm.
- Right hand on a ship's anchor carried flukes up as a weapon, a broken chain on its ring; the left holds up a globe of
  water with a fish leaping out of it.
- Below the hips: breaking claws of foam, then a twisting column of ridged water with a fish riding up the back.

FDM: thicker fins, claws, lock tips, chain and net, surfaces grown by 0.12 mm; no strand grooves or pupils.

In the tale he rises as smoke; the water body, fins and anchor are this sculpt's own. No SRD stat block.

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Jinni of the Brass Jar", "diam": 50.0, "size": "L", "height": 48.0, "color": (72, 138, 158)}
TAGS = {"category": "monster", "race": "jinni", "creature_type": "elemental", "role": "freed prisoner",
        "weapons": ["anchor"], "gear": ["circlet", "shell clasp", "shell shoulder plates", "bracers", "brass jar", "fishing net"],
        "armor": "none",
        "features": ["waterspout body", "webbed ears", "head fin", "scales", "water beard", "globe of water", "fish"],
        "pose": "rising from an unsealed jar, right hand on an anchor held flukes up, left hand holding up a globe of water"}
INFO = {}


def build():
    return rustmodel.build("jar_jinni", INFO)  # dnd-models/src/models/jar_jinni.rs


def measure_height(m):
    """Top of the skull above the base top (head fin and anchor excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jar_jinni.py",
#  "items": [
#   {"id": "detail:jar_jinni", "name": "Jinni of the Brass Jar", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 48.0, "preview": "dnd-minis/previews/detail/jar_jinni.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["coast", "water"],
#     "features": ["fish", "globe of water", "head fin", "scales", "water beard", "waterspout body", "webbed ears"],
#     "gear": ["bracers", "brass jar", "circlet", "fishing net", "shell clasp", "shell shoulder plates"],
#     "pose": ["rising from an unsealed jar, right hand on an anchor held flukes up, left hand holding up a globe of water"],
#     "race": ["jinni"],
#     "role": ["freed prisoner"],
#     "weapons": ["anchor"]}}
#  ]}
# ///
