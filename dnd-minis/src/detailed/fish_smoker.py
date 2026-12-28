"""Fish Smoker (#1786), Medium NPC, 25 mm base: she counts the fish on her pole, but the smoke of the firepot has shut her
eyes. A gull sits on the end of the pole behind her with one fish that will be missing.

- Pose: one foot on a split log, the pole over her right shoulder and steadied with the right hand, the fire rake in the
  left; her head is turned from the smoke toward the fish, eyes squeezed shut.
- Clothes: long coat with fur at the hem, cuffs and collar, toggles, a hide apron, thick mittens, fur boots; a headscarf
  knotted at the nape; three sooty finger marks on each cheek.
- Pole: three pairs of split fish tied by the tails; the gull has the fourth in its beak.
- Base: trodden snow, the split log with year rings, a firepot with embers on snow melted round it, smoke that climbs to
  her face, embers under the teeth of the rake.

Townsfolk NPC of the Smokehouse (`village:arctic_smokehouse`); the SRD has no fish smoker, so the base carries the
Commoner stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Fish Smoker", "diam": 25.0, "size": "M", "height": 24.1, "color": (138, 112, 92)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "fish smoker", "armor": "none",
        "weapons": [], "gear": ["pole of split fish", "fire rake", "firepot", "hide apron", "mittens", "fur boots"],
        "features": ["eyes squeezed shut", "gull stealing a fish", "smoke", "headscarf", "sooty cheeks", "log step", "fur trim"],
        "pose": "counting the fish on her shoulder pole with her eyes shut against the smoke"}
INFO = {}


def build():
    return rustmodel.build("fish_smoker", INFO)  # dnd-models/src/models/fish_smoker.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fish_smoker.py",
#  "items": [
#   {"id": "detail:fish_smoker", "name": "Fish Smoker", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 24.1, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["arctic"],
#     "features": ["eyes squeezed shut", "fur trim", "gull stealing a fish", "headscarf", "log step", "smoke", "sooty cheeks"],
#     "gear": ["fire rake", "firepot", "fur boots", "hide apron", "mittens", "pole of split fish"],
#     "pose": ["counting the fish on her shoulder pole with her eyes shut against the smoke"],
#     "race": ["human"],
#     "role": ["fish smoker"]}}
#  ]}
# ///
