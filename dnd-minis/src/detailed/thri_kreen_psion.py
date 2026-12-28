"""Thri-kreen Psion (#1082), Medium, 25 mm base: a four-armed mantis-folk mystic of the deep desert, holding a storm of
thought in a crystal.

- Pose: on backward-hocked legs, the left foot up on a sandstone ledge, each pair of arms at its own task: the upper left
  plants a gythka, the upper right lifts a turning helix of psionic force, the lower two hold a focus crystal at the chest.
- Head: a mantis's triangle with faceted compound eyes, three ocelli, a gem set in the brow, open mandibles, palps and long
  beaded antennae swept back.
- Body: a plated thorax on a wasp waist, a segmented abdomen carried behind, keeled limb plates, spined raptorial forearms.
- Dress: a wound desert scarf with its tail on the wind, a harness strap set with shards, a sash and a fringed loincloth.
- Base: wind-rippled sand, the layered ledge, a cluster of crystals, a half-buried skull.

FDM: thicker antennae, spines, cloth and helix; facets, keels and the finest grooves left out.

No SRD stat block, so the base carries the name only. The sculpt is an original design.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is the left side.
"""
from detailkit import rustmodel

META = {"name": "Thri-kreen Psion", "diam": 25.0, "size": "M", "height": 30.0, "color": (150, 132, 92)}
TAGS = {"category": "monster", "race": "thri-kreen", "creature_type": "monstrosity", "role": "psion",
        "weapons": ["gythka"],
        "gear": ["focus crystal", "desert scarf", "harness", "sash", "loincloth"],
        "armor": "none",
        "features": ["four arms", "compound eyes", "mandibles", "antennae", "chitin", "segmented abdomen", "psionic helix",
                     "crystal cluster", "half-buried skull"],
        "pose": "one foot on a ledge, raising a psionic helix, gythka planted, focus crystal at the chest"}
INFO = {}


def build():
    return rustmodel.build("thri_kreen_psion", INFO)  # dnd-models/src/models/thri_kreen_psion.rs


def measure_height(m):
    """Crown of the head above the base top (the antennae, the blade and the helix rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/thri_kreen_psion.py",
#  "items": [
#   {"id": "detail:thri_kreen_psion", "name": "Thri-kreen Psion", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/thri_kreen_psion.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert", "grassland"],
#     "features": ["antennae", "chitin", "compound eyes", "crystal cluster", "four arms", "half-buried skull", "mandibles", "psionic helix", "segmented abdomen"],
#     "gear": ["desert scarf", "focus crystal", "harness", "loincloth", "sash"],
#     "pose": ["one foot on a ledge, raising a psionic helix, gythka planted, focus crystal at the chest"],
#     "race": ["thri-kreen"],
#     "role": ["psion"],
#     "weapons": ["gythka"]}}
#  ]}
# ///
