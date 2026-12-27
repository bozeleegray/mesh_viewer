"""Gaki, Medium, 25 mm base: the hungry ghost of Japanese Buddhist folklore, the spirit of a greedy person
reborn with an insatiable hunger it can never satisfy: skeletal limbs, a hugely swollen belly, a tiny mouth
and a needle-thin throat. It kneels in a graveyard over a toppled offering bowl, clawing at the spilled rice
with one hand and cramming it toward its pinhole mouth with the other, beside a weathered grave marker and a
burnt-out incense holder.

Built directly as one signed-distance field in the 25 mm frame: a kneeling skeletal body (ribs showing over
a hollow chest, a distended belly with a navel, knobbed spine, thin arms and legs with bony joints, long-
fingered hands), a big skull-like head with sunken eyes, a few wisps of hair, a puckered tiny mouth on a
thin neck; a loincloth; a toppled bowl with spilled rice; a stone grave marker with a carved panel and an
incense holder with stubs.

Base (earth): a graveyard.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gaki", "diam": 25.0, "size": "M", "height": 12.0, "color": (170, 150, 130)}
TAGS = {"category": "monster", "race": "gaki", "creature_type": "undead", "role": "hungry ghost",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["swollen belly", "skeletal limbs", "tiny mouth", "loincloth", "needle-thin neck"],
        "pose": "kneeling over a spilled offering bowl, clawing at the rice"}
INFO = {}


def build():
    return rustmodel.build("gaki", INFO)  # dnd-models/src/models/gaki.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gaki.py",
#  "items": [
#   {"id": "detail:gaki", "name": "Gaki", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 12.0, "preview": "dnd-minis/previews/detail/gaki.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["tomb"],
#     "features": ["loincloth", "needle-thin neck", "skeletal limbs", "swollen belly", "tiny mouth"],
#     "origin": ["japanese"],
#     "pose": ["kneeling over a spilled offering bowl, clawing at the rice"],
#     "race": ["gaki"],
#     "role": ["hungry ghost"]}}
#  ]}
# ///
