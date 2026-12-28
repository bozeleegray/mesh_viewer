"""Playwright (#1728), Medium NPC, 25 mm base: he plays all the parts himself to an empty stage. The skull on his palm is
the king and wears a crown folded from a page of the script; his own lines are crushed in the other fist.

- Pose: left foot up on a bundle of older plays, leaning back from the skull he holds out on the left palm, the right arm
  flung down and back; mouth open, one eyebrow up.
- Clothes: jerkin hanging open, shirt open to the breastbone with a falling collar and ruffled sleeves, breeches, stockings,
  buckled shoes; ink on the chin, a quill behind the ear.
- Base: stage boards, the masks of comedy and tragedy, balls of paper, a page with writing, the inkwell knocked over.

Townsfolk NPC of the Playhouse (`village:capital_playhouse`); the SRD has no playwright, so the base carries the
Commoner stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Playwright", "diam": 25.0, "size": "M", "height": 22.9, "color": (120, 92, 120)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "playwright", "armor": "none",
        "weapons": [], "gear": ["skull prop", "script", "quill", "inkwell", "bundle of plays", "theater masks"],
        "features": ["paper crown on the skull", "ruffled sleeves", "open collar", "ink on the chin", "crumpled pages", "stage boards"],
        "pose": "declaiming to a crowned skull on his palm, script crushed in the other fist"}
INFO = {}


def build():
    return rustmodel.build("playwright", INFO)  # dnd-models/src/models/playwright.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/playwright.py",
#  "items": [
#   {"id": "detail:playwright", "name": "Playwright", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.9, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["crumpled pages", "ink on the chin", "open collar", "paper crown on the skull", "ruffled sleeves", "stage boards"],
#     "gear": ["bundle of plays", "inkwell", "quill", "script", "skull prop", "theater masks"],
#     "pose": ["declaiming to a crowned skull on his palm, script crushed in the other fist"],
#     "race": ["human"],
#     "role": ["playwright"]}}
#  ]}
# ///
