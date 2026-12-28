"""Spectator, Medium, 25 mm base: a small eye tyrant bound to guard a treasure, hovering watchfully over a locked chest.

Body: a squat globe of soft, warty hide with creases running back from the eye (no chitin plates: kept distinct from
the Beholder), a heavy-lidded central eye with a round pupil, a wide shut mouth with an underbite of blunt tusks,
barbels under the chin, a frilled fin on each side and a low crest of spines down the back. Four eyestalks only, each
with a lidded eye, turned to four different quarters so nothing gets past it.

Support: the belly rests on the stump of a fluted column scored with tally marks, one for each year of the watch.

Base (flagstone): a vault floor with an iron-bound chest, padlocked and chained, spilled coins, a goblet and the
dropped dagger of the last thief.

Spectator has no stat block in SRD 5.1 or 5.2, so the base carries the name only. The sculpt is original.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Spectator", "diam": 25.0, "size": "M", "height": 29.8, "color": (150, 134, 96)}
TAGS = {"category": "monster", "race": "beholder", "creature_type": "aberration", "role": "guardian",
        "weapons": ["eye rays", "bite"], "gear": ["treasure chest", "coins", "goblet", "dagger"], "armor": "none",
        "features": ["central eye", "four eyestalks", "underbite tusks", "side fins", "barbels", "floating"],
        "pose": "hovering over a locked chest, eyes turned to every quarter"}
INFO = {}


def build():
    return rustmodel.build("spectator", INFO)  # dnd-models/src/models/spectator.rs


def measure_height(m):
    """Top of the body above the base top (eyestalks excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/spectator.py",
#  "items": [
#   {"id": "detail:spectator", "name": "Spectator", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.8, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["ruins", "underdark"],
#     "features": ["barbels", "central eye", "floating", "four eyestalks", "side fins", "underbite tusks"],
#     "gear": ["coins", "dagger", "goblet", "treasure chest"],
#     "pose": ["hovering over a locked chest, eyes turned to every quarter"],
#     "race": ["beholder"],
#     "role": ["guardian"],
#     "weapons": ["bite", "eye rays"]}}
#  ]}
# ///
