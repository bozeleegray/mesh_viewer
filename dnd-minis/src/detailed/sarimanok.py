"""Sarimanok, Medium, 25 mm base: the legendary bird of the Maranao people of Mindanao in Philippine folklore, a
sign of good fortune, shown with colorful wings, a feathered tail, scroll, leaf and spiral motifs on its head,
and a fish in its beak or on its talons. It has settled on the top of a sultan's umbrella with a fish in its
beak, the wings half spread.

- Breast feathers in rows, fanned wing feathers with a scroll on each shoulder, a crest of three scrolls, and
  tail plumes that end in scrolls.
- The fish hangs across the beak and looks surprised.

Base: the fringed silk of the umbrella with eight ribs, a pair of scrolls on each panel, and a knob on which the
bird stands.

FDM: thicker tips, cords and teeth; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Sarimanok", "diam": 25.0, "size": "M", "height": 21.2, "color": (196, 84, 60)}
TAGS = {"category": "monster",
        "race": "sarimanok",
        "creature_type": "celestial",
        "role": "bird of good fortune",
        "weapons": ["beak", "talons"],
        "gear": ["fish"],
        "armor": "none",
        "features": ["scroll crest", "fanned wings", "scroll tail", "royal umbrella", "fish in the beak"],
        "pose": "perched on an umbrella, wings half spread, a fish in the beak"}
INFO = {}


def build():
    return rustmodel.build("sarimanok", INFO)  # dnd-models/src/models/sarimanok.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sarimanok.py",
#  "items": [
#   {"id": "detail:sarimanok", "name": "Sarimanok", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.2, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["jungle", "temple", "urban"],
#     "features": ["fanned wings", "fish in the beak", "royal umbrella", "scroll crest", "scroll tail"],
#     "gear": ["fish"],
#     "origin": ["philippine"],
#     "pose": ["perched on an umbrella, wings half spread, a fish in the beak"],
#     "race": ["sarimanok"],
#     "role": ["bird of good fortune"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///
