"""Questing Beast (#2681), Large, 50 mm base: the Beste Glatissant of the Arthurian romances, with the noise of a pack of hounds in its
belly. The knight who has hunted it for years has fallen asleep, so the beast hushes its own belly.

- Beast: serpent's head and scaled neck, leopard's body with broken rosettes, lion's haunches and tufted tail, a hart's legs and cloven
  hooves. Worried brows, slit pupils, forked tongue. It bends round to its flank and holds one hoof to its lips.
- In the belly three barking hounds push brows, muzzles and ears against the skin from inside.
- The knight sleeps against a stone in plate armor, visor up, head on the shoulder, with a limp plume and a long beard. The beast's tail
  lies over the knight like a blanket.
- The stone carries the tally of the years of the hunt.
- The knight's pup sits before the beast on a slack leash and barks back at the belly.
- Base: grass, hoofprints that run in a circle, tufts, stones, toadstools.

FDM: thicker tongue, leash, tips and grooves, fewer rows of scales, larger pupils.

Creature of legend (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up; it stands along X with its head at -X, bent round toward -Y.
"""
from detailkit import rustmodel

META = {"name": "Questing Beast", "diam": 50.0, "size": "L", "height": 30.1, "color": (190, 150, 82)}
TAGS = {"category": "monster", "race": "questing beast", "creature_type": "monstrosity", "role": "considerate quarry", "armor": "none",
        "weapons": ["bite", "hooves"], "gear": ["leash", "tally stone"],
        "features": ["serpent's head", "scales", "rosettes", "hounds in the belly", "forked tongue", "sleeping knight", "pup"],
        "pose": "hushing its own belly with a hoof to its lips beside a sleeping knight"}
INFO = {}


def build():
    return rustmodel.build("questing_beast", INFO)  # dnd-models/src/models/questing_beast.rs


def measure_height(m):
    """Top of the neck's arch above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/questing_beast.py",
#  "items": [
#   {"id": "detail:questing_beast", "name": "Questing Beast", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.1, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "grassland", "hills"],
#     "features": ["forked tongue", "hounds in the belly", "pup", "rosettes", "scales", "serpent's head", "sleeping knight"],
#     "gear": ["leash", "tally stone"],
#     "origin": ["britannic"],
#     "pose": ["hushing its own belly with a hoof to its lips beside a sleeping knight"],
#     "race": ["questing beast"],
#     "role": ["considerate quarry"],
#     "weapons": ["bite", "hooves"]}}
#  ]}
# ///
