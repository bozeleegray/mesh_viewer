"""Skeleton Warrior (#63), Medium, 25 mm base: on guard in a fencer's crouch, left foot forward and flat, right
foot back on the ball with the heel raised, knees flexed, pelvis turned a little to the left and the chest
counter-turned, a rusty notched arming sword raised in the right hand and a broken round shield held across the
body on the left forearm.

Anatomy (realism pass, #63 follow-up): skull, spine, pelvis and shoulder girdle from the undead kit, with the ribs
sloping down from the spine so the costal cartilage climbs back to the sternum (`ribcage_ops(droop=...)`); long
bones modelled here with waisted diaphyses that flare into their joint ends: femur with head, waisted neck,
greater and lesser trochanters, a forward bow, linea aspera and two rear-bulging condyles; patella; tibia with a
split plateau, tuberosity, a sharp anterior crest and medial malleolus; slender fibula with head and lateral
malleolus; humerus with head, greater tubercle, deltoid tuberosity and a flattened distal end with epicondyles,
trochlea and capitulum; ulna with an olecranon hook tapering to the wrist, radius with a disc head widening to a
broad distal end; arched skeletal feet (talus, calcaneus with heel tuber, navicular, cuneiforms, five metatarsals
on their heads, phalanges), the rear foot rolled up on the ball. Finger bones grip the sword and the shield handle.

Gear: an arming sword with a lenticular, distally tapered blade (bevelled edges, fuller, ogival point), edge
notches and rust pits, a curved cross-guard with knobbed quillons, a wrapped grip and a peened wheel pommel; a
broken planked round shield with wood grain, iron rim, boss and rivets, built in its own field so the bone
texture never reaches it. A tattered loincloth scrap hangs from a cord round the pelvis. Flagstone crypt floor.

Second realism pass: bone shafts, ribs and the shield rim are single seamless tubes (`undead.Tube`) rather than
chains of separately blended segments, which left a bead-like ring at every joint; curved shoulder blades wrapping
the thorax with a spine, acromion and coracoid (`ribcage_ops(curved_scapula=True)`); regional vertebrae
(`spine_ops(anatomical=True)`).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Skeleton Warrior", "diam": 25.0, "size": "M", "height": 31.0, "color": (214, 204, 182)}
TAGS = {"category": "monster", "race": "skeleton", "creature_type": "undead", "role": "warrior",
        "weapons": ["arming sword"], "gear": ["round shield"], "armor": "none", "features": ["loincloth", "bones"], "pose": "guard stance"}
INFO = {}


def build():
    return rustmodel.build("skeleton_warrior", INFO)  # dnd-models/src/models/skeleton_warrior.rs


def measure_height(m):
    """Crown of the skull above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/skeleton_warrior.py",
#  "items": [
#   {"id": "detail:skeleton_warrior", "name": "Skeleton Warrior", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "hp": 13, "armor_class": 13, "challenge": 0.25, "stat_block": "Skeleton (SRD 5.1)", "engraved": "HP 13 (Skeleton)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["piercing"],
#     "environment": ["ruins", "shadowfell", "temple", "tomb", "urban"],
#     "features": ["bones", "loincloth"],
#     "gear": ["round shield"],
#     "immunity": ["poison"],
#     "pose": ["guard stance"],
#     "race": ["skeleton"],
#     "role": ["warrior"],
#     "vulnerability": ["bludgeoning"],
#     "weapons": ["arming sword"]}}
#  ]}
# ///
