"""Ningyo, Medium, 25 mm base: the human fish of Japanese folklore, not a beautiful mermaid but a great
carp-like fish with a human face (sometimes a monkey's mouth and a few teeth), whose flesh grants long life
and whose capture brings storms and misfortune. It lies half-beached on the rocks of a cove, caught in a
fisherman's line, its body arched, tail fin raised, its pale, unsettlingly human face turned toward the
viewer with a wide, toothy mouth; a fishing basket and the net's cork floats lie on the stones.

Built directly as one signed-distance field in the 25 mm frame: a carp-like body (deep belly, tapering tail
stock, overlapping scale rows, lateral line, dorsal, pectoral, pelvic and anal fins with rays, a forked tail
fin), a human face on the front of the head (brow, closed-lipped wide mouth with teeth, nose, eyes with lids,
ears like gill flaps, a few strands of hair), barbels; a coiled net rope and cork floats;
wet cove rocks and a basket.

Base (rocky): a cove.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ningyo", "diam": 25.0, "size": "M", "height": 12.0, "color": (190, 170, 150)}
TAGS = {"category": "monster", "race": "ningyo", "creature_type": "monstrosity", "role": "omen",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["carp body", "human face", "scales", "caught by fishermen"],
        "pose": "half-beached on cove rocks, tail raised"}
INFO = {}


def build():
    return rustmodel.build("ningyo", INFO)  # dnd-models/src/models/ningyo.rs


def measure_height(m):
    """Top of the raised tail fin above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ningyo.py",
#  "items": [
#   {"id": "detail:ningyo", "name": "Ningyo", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 12.0, "preview": "dnd-minis/previews/detail/ningyo.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["coast", "water"],
#     "features": ["carp body", "caught by fishermen", "human face", "scales"],
#     "origin": ["japanese"],
#     "pose": ["half-beached on cove rocks, tail raised"],
#     "race": ["ningyo"],
#     "role": ["omen"]}}
#  ]}
# ///
