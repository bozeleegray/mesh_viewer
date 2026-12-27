"""Hook Horror, Large, 50 mm base: a beetle-shelled, vulture-headed climber of the Underdark whose arms end in
great hooks instead of hands.

It stalks forward, hunched, beak open in the clacking call it hunts by. The right hook is raised to strike; the
left has bitten into the top of a stalagmite.

Head: a long skull with bony plates and a swept-back crest, a heavy hooked beak over a gaping lower beak with a
tongue, and bulging faceted eyes. Neck: overlapping rings.
Body: a carapace of overlapping lames (`_lames`, an ellipsoid whose surface steps outward at each plate edge) with a
row of spines, over a segmented belly. Limbs: plated segments with knobbed, spiked joints; three-toed clawed feet.
Hooks: tapered sickles with a raised keel, growth rings (resin) and a knuckled socket.

Base (rocky): the gouged stalagmite, smaller ones, cave mushrooms, loose stones, and a gnawed skull and bones.

No SRD stat block, so the base is engraved with the name only. Size (Large) and habitat (Underdark) are from the
stat block summary at https://www.aidedd.org/monster/hook-horror; the pose and the scene are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hook Horror", "diam": 50.0, "size": "L", "height": 40.0, "color": (142, 134, 116)}
TAGS = {"category": "monster", "race": "hook horror", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["hooks", "beak"], "gear": [], "armor": "none",
        "features": ["hooked arms", "vulture beak", "beetle carapace", "back spines", "faceted eyes", "clawed feet"],
        "pose": "stalking forward, one hook raised, the other sunk in a stalagmite"}
INFO = {}


def build():
    return rustmodel.build("hook_horror", INFO)  # dnd-models/src/models/hook_horror.rs


def measure_height(m):
    """Top of the skull, without the crest or the raised hook, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hook_horror.py",
#  "items": [
#   {"id": "detail:hook_horror", "name": "Hook Horror", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.0, "preview": "dnd-minis/previews/detail/hook_horror.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves", "underdark"],
#     "features": ["back spines", "beetle carapace", "clawed feet", "faceted eyes", "hooked arms", "vulture beak"],
#     "pose": ["stalking forward, one hook raised, the other sunk in a stalagmite"],
#     "race": ["hook horror"],
#     "role": ["ambusher"],
#     "weapons": ["beak", "hooks"]}}
#  ]}
# ///
