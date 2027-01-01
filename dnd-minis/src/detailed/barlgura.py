"""Barlgura, Large, 50 mm base (#1103): a six-fingered ape demon of the Abyss coming over a fallen tree.

It has just landed from a leap. The left hand is clamped on the trunk, claws through the bark; the right arm is flung
up and back for a blow, all six fingers spread. The head is thrust forward between the shoulders, roaring.

Head: low skull with a crest of hair, a heavy scowling brow over small deep eyes, broad cheek pads, a flat nose with
flared nostrils, wrinkles up the muzzle, and a gaping mouth with two boar-like tusks, fangs, a tooth row and a tongue.
Body: barrel chest with bare pectorals and belly, arms longer than the legs, short bowed legs with grasping feet. Every
hand has five fingers and a thumb, every foot five toes and a thumb-like big toe.
Fur: overlapping locks combed down the back, shoulders, arms, flanks and thighs, longest on the forearms and nape.

Base (earth): the trunk with furrowed bark, a splintered end, a broken branch and claw furrows; an adventurer's
stoved-in kettle hat, a snapped spear, stones and toadstools.

No SRD stat block, so the base is engraved with the name only. Size (Large), type and home plane (Abyss), climbing and
the leap are from the summary at https://www.aidedd.org/monster/barlgura; the pose and scene are original.

FDM: surfaces grow by 0.12 mm, lock tips, claws and teeth are blunter, the claw furrows are wider, the splinters of
the trunk are shorter, and the tendons and pupils are left out.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Barlgura", "diam": 50.0, "size": "L", "height": 33.0, "color": (186, 112, 74)}
TAGS = {"category": "monster", "race": "barlgura", "creature_type": "fiend", "role": "brute",
        "weapons": ["claws", "tusks"], "gear": ["kettle hat", "broken spear"], "armor": "none",
        "features": ["shaggy fur", "tusks", "six fingers", "long arms", "claws", "roaring", "fallen tree"],
        "pose": "one hand clamped on a fallen tree, the other arm flung up to strike"}
INFO = {}


def build():
    return rustmodel.build("barlgura", INFO)  # dnd-models/src/models/barlgura.rs


def measure_height(m):
    """Top of the crest of hair on the head above the base top; the raised hand is higher."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/barlgura.py",
#  "items": [
#   {"id": "detail:barlgura", "name": "Barlgura", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 33.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss"],
#     "features": ["claws", "fallen tree", "long arms", "roaring", "shaggy fur", "six fingers", "tusks"],
#     "gear": ["broken spear", "kettle hat"],
#     "pose": ["one hand clamped on a fallen tree, the other arm flung up to strike"],
#     "race": ["barlgura"],
#     "role": ["brute"],
#     "weapons": ["claws", "tusks"]}}
#  ]}
# ///
