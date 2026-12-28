"""Village Brewer (#1714), Small NPC, 25 mm base: a halfling on a stool tastes the new batch from the ladle, one eyebrow up, and
stirs with the other hand while the kettle boils over. The mouse under the tap of the keg has its opinion already.

- Pose: standing barefoot on the stool, the ladle at her lower lip, the left fist on the stirring paddle.
- Clothes: headscarf knotted over the forehead, curls, round cheeks, dress, stained apron; hop pouch and bung mallet at the
  hips.
- Base: cobbles; copper kettle on four stones over a fire, foam running over its rim, a small keg with a dripping tap and a
  mouse, a sack of malt. The stool adds 3.3 mm to her height.

Townsfolk NPC of the Brewhouse (`village:rustic_brewhouse`); the SRD has no brewer, so the base carries the Commoner
stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Village Brewer", "diam": 25.0, "size": "S", "height": 18.4, "color": (168, 120, 84)}
TAGS = {"category": "npc", "race": "halfling", "creature_type": "humanoid", "role": "brewer", "armor": "none",
        "weapons": [],
        "gear": ["ladle", "hop pouch", "bung mallet", "stirring paddle", "stool", "copper kettle", "keg",
                 "grain sack"],
        "features": ["headscarf", "raised eyebrow", "round cheeks", "stained apron", "bare hairy feet",
                 "foam boiling over", "mouse at the tap"],
        "pose": "standing on a stool and tasting the new batch from the ladle"}
INFO = {}


def build():
    return rustmodel.build("village_brewer", INFO)  # dnd-models/src/models/village_brewer.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/village_brewer.py",
#  "items": [
#   {"id": "detail:village_brewer", "name": "Village Brewer", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 18.4, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["bare hairy feet", "foam boiling over", "headscarf", "mouse at the tap", "raised eyebrow", "round cheeks", "stained apron"],
#     "gear": ["bung mallet", "copper kettle", "grain sack", "hop pouch", "keg", "ladle", "stirring paddle", "stool"],
#     "pose": ["standing on a stool and tasting the new batch from the ladle"],
#     "race": ["halfling"],
#     "role": ["brewer"]}}
#  ]}
# ///
