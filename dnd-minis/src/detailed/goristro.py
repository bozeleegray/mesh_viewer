"""Goristro, Huge, on the 50 mm Large base like the other Huge figures (#1134): the living siege engine of the Abyss
coming through the breach it has just made in a castle wall, knuckles on the broken rampart, right fist up for the next blow.

Built here:
- Body: hunched, the head slung low in front of a great hump; own anatomy from muscle masses, arms far heavier than the
  legs, clenched fists (`fist`), goat-jointed legs on cloven hooves (`balor_demon.leg`, `cloven`).
- Head: a bull skull with a bellowing mouth, bared teeth and tusks, sunken eyes under a heavy brow, ringed ears and thick
  horns that sweep out and forward (`head`).
- Coat: long locks over hump, neck, forearms and shins (`bodyfur.LockFur` and free locks); bare, scarred hide elsewhere.
- Jewelry: bands on the horns, a nose ring, earrings, studded armbands, a belt with a horned boss over a hide loincloth.
- War damage: three ballista bolts lodged in hump and shoulder, claw scars on chest, flank and arm.
- Base: coursed masonry either side of the breach (`rampart`), fallen blocks, a crushed helmet and shield.

FDM: thicker bolts, vanes, rings and lock tips; shallower fur.

Sources: size Huge and the outline (a hunched, scarred primeval minotaur made by Baphomet, wearing jewelry, a living siege
engine) from published descriptions listed in the pull request; there is no goristro in the SRD, so no hit points are
engraved. The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Goristro", "diam": 50.0, "size": "L", "height": 36.0, "color": (126, 78, 58)}
TAGS = {"category": "monster", "race": "goristro", "creature_type": "fiend", "role": "siege demon",
        "weapons": ["fists", "horns"], "gear": ["horn bands", "nose ring", "earrings", "armbands", "belt", "loincloth"], "armor": "none",
        "features": ["bull head", "horns", "hump", "shaggy mane", "hooves", "tail", "ballista bolts", "scars", "broken wall"],
        "pose": "breaking through a wall, left knuckles on the masonry, right fist raised"}
INFO = {}


def build():
    return rustmodel.build("goristro", INFO)  # dnd-models/src/models/goristro.rs


def measure_height(m):
    """Top of the hump above the base top (raised fist, horns and bolts excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/goristro.py",
#  "items": [
#   {"id": "detail:goristro", "name": "Goristro", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/goristro.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss"],
#     "features": ["ballista bolts", "broken wall", "bull head", "hooves", "horns", "hump", "scars", "shaggy mane", "tail"],
#     "gear": ["armbands", "belt", "earrings", "horn bands", "loincloth", "nose ring"],
#     "pose": ["breaking through a wall, left knuckles on the masonry, right fist raised"],
#     "race": ["goristro"],
#     "role": ["siege demon"],
#     "weapons": ["fists", "horns"]}}
#  ]}
# ///
