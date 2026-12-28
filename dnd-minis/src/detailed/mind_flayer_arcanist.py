"""Mind Flayer Arcanist, Medium, 25 mm base: an illithid that has taken up wizardry, to the disgust of its kin.

It stands on a low step of rock in a trailing robe. The left hand is raised with a rune ring turning round its three
fingers; the right holds a staff whose claws grip a preserved brain.

Head: a long, swollen skull with brain-like furrows, blank tilted eyes in heavy sockets, and four tentacles: the inner
pair hang over the chest and curl outward, the outer pair lift and coil.
Dress: a folded robe with a bordered panel of glyphs, crossed lapels, a medallion, a cloak with a high three-pointed
collar, shoulder plates, a sash with a sealed scroll and a purse, and wide sleeves with rolled cuffs.

Base (rocky): the step, stacks of stolen spellbooks, a candle, an open book, a skull with the crown gone, stalagmites.

No SRD stat block, so the base is engraved with the name only. Size (Medium), the Underdark and the mix of psionics and
wizardry are from the summary at https://www.aidedd.org/monster/mind-flayer-arcanist; the staff, dress, pose and scene
are original. The plain mind flayer is `mind_flayer`.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Mind Flayer Arcanist", "diam": 25.0, "size": "M", "height": 34.0, "color": (118, 92, 132)}
TAGS = {"category": "monster", "race": "mind flayer", "creature_type": "aberration", "role": "wizard",
        "weapons": ["staff", "tentacles"], "gear": ["robe", "cloak", "scroll", "purse", "spellbooks", "candle"], "armor": "none",
        "features": ["face tentacles", "swollen skull", "blank eyes", "high collar", "rune ring", "caged brain"],
        "pose": "standing on a rock step, casting with a raised hand, staff in the other"}
INFO = {}


def build():
    return rustmodel.build("mind_flayer_arcanist", INFO)  # dnd-models/src/models/mind_flayer_arcanist.rs


def measure_height(m):
    """Top of the skull, without the collar, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mind_flayer_arcanist.py",
#  "items": [
#   {"id": "detail:mind_flayer_arcanist", "name": "Mind Flayer Arcanist", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/mind_flayer_arcanist.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark"],
#     "features": ["blank eyes", "caged brain", "face tentacles", "high collar", "rune ring", "swollen skull"],
#     "gear": ["candle", "cloak", "purse", "robe", "scroll", "spellbooks"],
#     "pose": ["standing on a rock step, casting with a raised hand, staff in the other"],
#     "race": ["mind flayer"],
#     "role": ["wizard"],
#     "weapons": ["staff", "tentacles"]}}
#  ]}
# ///
