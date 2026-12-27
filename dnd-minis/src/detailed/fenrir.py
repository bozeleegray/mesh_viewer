"""Fenrir, Large, 50 mm base: the monstrous wolf of Norse mythology, son of Loki, bound by the gods with the
fetter Gleipnir, which the dwarves made from six impossible things, smooth and soft as a silken ribbon yet
unbreakable. When it was laid on him he bit off the hand of Tyr. He strains back against the fetter, a sword wedged upright
in his gaping jaws, hilt against the lower jaw and point against the palate, and the slaver running from his
mouth spreads into a stream across the ground (the river Ván).

Built here:
- A giant wolf on the dire-wolf canine kit (`dire_wolf.py`: legs, heavy snarling head, ears; `wolf.paw_ops`;
  directional lock fur), sat back on crouched hind legs with both forelegs braced, the head raised and the jaws
  forced wide.
- The sword gag: a straight double-edged sword, pommel and crossguard on the lower jaw, point in the palate.
- Gleipnir: a flat ribbon round the neck and round both forelegs, one taut strand running down to the ground,
  where it becomes the round cord Gelgja through the holed slab Gjöll and under the boulder Thviti.
- The river Ván: a strand of slaver from the lower jaw and a smooth meandering stream running off the base.
- Læðingr and Drómi, the two iron chains he broke before Gleipnir (from #945), lie burst on the ground, one
  on each side, each with a torn-open link beside its end. They are bedded into the ground so that no thin
  wedge of air is left under the links.

Base (rocky): the island Lyngvi, with the slab, the boulder, loose stones, the stream and the burst chains.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Fenrir", "diam": 50.0, "size": "L", "height": 30.8, "color": (112, 104, 98)}
TAGS = {"category": "monster", "race": "fenrir", "creature_type": "monstrosity", "role": "bound world-wolf",
        "weapons": ["bite", "claws"], "gear": ["silk-ribbon fetter", "sword gag", "broken chains"], "armor": "none",
        "features": ["giant wolf", "silk-ribbon fetter", "sword in jaws", "slaver stream", "anchor stones", "burst chains"],
        "pose": "straining back against its fetter, jaws gagged open by a sword"}
INFO = {}


def build():
    return rustmodel.build("fenrir", INFO)  # dnd-models/src/models/fenrir.rs


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fenrir.py",
#  "items": [
#   {"id": "detail:fenrir", "name": "Fenrir", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.8, "preview": "dnd-minis/previews/detail/fenrir.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "mountain"],
#     "features": ["anchor stones", "burst chains", "giant wolf", "silk-ribbon fetter", "slaver stream", "sword in jaws"],
#     "gear": ["broken chains", "silk-ribbon fetter", "sword gag"],
#     "origin": ["norse"],
#     "pose": ["straining back against its fetter, jaws gagged open by a sword"],
#     "race": ["fenrir"],
#     "role": ["bound world-wolf"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
