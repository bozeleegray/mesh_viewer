"""Invisible Stalker, Medium, 25 mm base: the hunter of moving air that a wizard bound to a last errand, come back for the
wizard. It is seen only by what it carries.

Detail pass, sculpted from scratch:
- Pose: it twists up out of the floor of a study and stoops over the viewer, one great claw drawn back to strike, the
  wizard's hat crushed in the other fist.
- Body: every mass is a rope of wind. The strands run up the tail, fan out over back and breast, wind round the arms and
  part into long hooked fingers; sheaves of loose air peel off shoulders, elbows and spine.
- Head: thrust forward, howling, hollow eyes with a glint in each, the brow and crown torn back into streamers.
- Whirlwind: no legs. An S-curved tail that spins down to a point in the boards, and one broad gust round it that lifts
  the pages out of the spellbook.
- Base: floorboards burst upward round the foot of the whirlwind, the open spellbook with its leaves lifting, a toppled
  candlestick, the wizard's staff snapped in two.
In FDM the strands are fewer and shallower, and the fingers, pages and gusts thicker; the writing on the pages is left out.

Engraved HP 104 (SRD 5.1 Invisible Stalker).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Invisible Stalker", "diam": 25.0, "size": "M", "height": 24.1, "color": (190, 206, 214)}
TAGS = {"category": "monster", "race": "invisible stalker", "creature_type": "elemental", "role": "hunter",
        "weapons": ["slam"], "gear": ["wizard's hat"], "armor": "none",
        "features": ["wind body", "whirlwind tail", "swirling currents", "invisible", "flying pages"],
        "pose": "stooping to strike, claw raised, a wizard's hat crushed in its fist"}
INFO = {}


def build():
    return rustmodel.build("invisible_stalker", INFO)  # dnd-models/src/models/invisible_stalker.rs


def measure_height(m):
    """Crown of the head above the base top (raised claw excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/invisible_stalker.py",
#  "items": [
#   {"id": "detail:invisible_stalker", "name": "Invisible Stalker", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.1, "preview": "dnd-minis/previews/detail/invisible_stalker.jpg", "hp": 104, "armor_class": 14, "challenge": 6.0, "stat_block": "Invisible Stalker (SRD 5.1)", "engraved": "HP 104",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland", "laboratory", "plane-of-air", "swamp", "temple", "urban"],
#     "features": ["flying pages", "invisible", "swirling currents", "whirlwind tail", "wind body"],
#     "gear": ["wizard's hat"],
#     "immunity": ["poison"],
#     "pose": ["stooping to strike, claw raised, a wizard's hat crushed in its fist"],
#     "race": ["invisible stalker"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["hunter"],
#     "weapons": ["slam"]}}
#  ]}
# ///
