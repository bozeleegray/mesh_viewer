"""Ogre Zombie, Large, 50 mm base: the rotting corpse of an ogre shambling out of the open grave it clawed
its way from, hunched and lopsided, dragging a huge uprooted tree-limb club by the haft so its root ball
ploughs a furrow, its left forearm snapped and dangling, its jaw lolling off one hinge, flesh torn open
over its ribs, spine and gut, grave soil caked on it.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), scaled to Large and heavy:
a sagging gut, a hunch, thick limbs, big flat feet. Head: the Ogre's head (`ogre.head_ops`) tilted on a
broken neck. Its mouth gapes, its jaw lolls twisted off one hinge, its teeth are rotted, broken and some
missing, the left eye has rotted out of an empty socket, and skin has sloughed away in peeling flaps. Rot:
the chest is torn open at the front over curved ribs and the sternum, the lower back is laid open over the
spine and ribs, and the gut is split with loops of entrails sagging out. All the wounds have ragged flesh
edges. The left forearm is snapped: its lower half kinks at a sharp angle from a swollen break, a
splintered bone drives out through torn skin, and the slack hand dangles with loosely curled fingers.
Clothing: a tattered loincloth of torn hide strips on a rope belt, and shirt rags hanging from a hide
shoulder scrap. Grave soil is caked on the shoulders and legs. Club: an uprooted tree limb, knotted, ending
in a lumpy root ball of soil clods with roots twisting out and trailing, resting on the ground.

Base (earth): churned graveyard soil. A leaning, round-topped headstone (`_disc`) with a carved skull,
epitaph lines, a crack, a broken shoulder and a plinth. A broken picket fence with posts and caps, rails
and pointed pickets, one picket snapped and fallen. The open grave it climbed from: a heaped rim of dug
earth round the pit, a spoil heap and a broken coffin board. Ridges of turned soil either side of the
club's furrow, and grave clods.

Engraved HP 85 (SRD 5.1 Ogre Zombie).

Conventions: millimetres, Z up, the zombie faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ogre Zombie", "diam": 50.0, "size": "L", "height": 50.0, "color": (128, 136, 110)}
TAGS = {"category": "monster", "race": "ogre zombie", "creature_type": "undead", "role": "brute",
        "weapons": ["club"], "gear": ["club", "loincloth"], "armor": "none",
        "features": ["rotting", "exposed ribs", "broken arm", "slack jaw"], "pose": "shambling, dragging a club"}
INFO = {}


def build():
    return rustmodel.build("ogre_zombie", INFO)  # dnd-models/src/models/ogre_zombie.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ogre_zombie.py",
#  "items": [
#   {"id": "detail:ogre_zombie", "name": "Ogre Zombie", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/ogre_zombie.jpg", "hp": 85, "armor_class": 8, "challenge": 2.0, "stat_block": "Ogre Zombie (SRD 5.1)", "engraved": "HP 85",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["bludgeoning"],
#     "environment": ["ruins", "shadowfell", "temple", "tomb"],
#     "features": ["broken arm", "exposed ribs", "rotting", "slack jaw"],
#     "gear": ["club", "loincloth"],
#     "immunity": ["poison"],
#     "pose": ["shambling, dragging a club"],
#     "race": ["ogre zombie"],
#     "role": ["brute"],
#     "weapons": ["club"]}}
#  ]}
# ///
