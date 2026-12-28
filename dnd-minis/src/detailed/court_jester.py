"""Court Jester (#1725), Small NPC, 25 mm base: a halfling woman balanced on one toe on a striped ball, the other leg
kicked out, arms wide, a marotte with the king's face thrust at the audience.

She stands on her right toe with the hips over the ball; the trunk leans to her right against the kicked left leg.
Right hand: the marotte, a stick with a small crowned, bearded head. Left hand: palm up under a juggling ball.

Costume (`Tunic`): an elliptical profile swept up a leaning centre line, lozenge checks in relief, a dagged skirt; a
dagged collar with a bell on every point (`collar`), puffed sleeves, one stocking hooped and one lozenged,
curl-toed shoes with bells, and a cap whose three horns swing with the kick.

Base (playhouse stage): planks with nail heads, the ball, the king's crown lying on its side, scattered playing cards,
a dropped juggling ball.

Townsfolk NPC; the SRD has no jester, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Court Jester", "diam": 25.0, "size": "S", "height": 28.2, "color": (150, 74, 84)}
TAGS = {"category": "npc", "race": "halfling", "creature_type": "humanoid", "role": "court jester",
        "weapons": ["none"], "gear": ["marotte", "juggling balls", "playing cards"], "armor": "none",
        "features": ["pointed ears", "cap and bells", "motley", "dagged collar", "curl-toed shoes", "striped ball", "fallen crown"],
        "pose": "balanced on one toe on a ball, arms wide"}
INFO = {}


def build():
    return rustmodel.build("court_jester", INFO)  # dnd-models/src/models/court_jester.rs


def measure_height(m):
    """Top of the cap's highest horn above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/court_jester.py",
#  "items": [
#   {"id": "detail:court_jester", "name": "Court Jester", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 28.2, "preview": "dnd-minis/previews/detail/court_jester.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["cap and bells", "curl-toed shoes", "dagged collar", "fallen crown", "motley", "pointed ears", "striped ball"],
#     "gear": ["juggling balls", "marotte", "playing cards"],
#     "pose": ["balanced on one toe on a ball, arms wide"],
#     "race": ["halfling"],
#     "role": ["court jester"]}}
#  ]}
# ///
