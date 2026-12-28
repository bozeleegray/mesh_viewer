"""Zombie (#62, realism passes #385 and this one), Medium, 25 mm base: a gaunt human corpse shambling
forward, shoulders slumped (the right one lower), the back hunched, the head lolling onto its left
shoulder, both arms reaching out with the elbows sagging and the wrists hanging slack; the right leg is
planted with the knee bent and the left foot drags behind on the tops of its curled toes, which have
ploughed a furrow in the earth.

Posed with the clothed human kit (`human.solve_pose`); the limbs are the bandit realism kit's modelled
muscle groups (`bandit_kit.arm_ops` / `leg_ops`: deltoid heads, biceps, triceps, olecranon, forearm masses,
quadriceps, hamstrings, kneecap, calf) wasted down so the bones carry the shape, plus its trapezius, neck
cords and Adam's apple.

Head: a naturalistic skull with the flesh shrunk onto it: sunken temples, deep sockets under the brow
ridge with shrivelled eyes and drooping, baggy lids, prominent cheekbones and zygomatic arches over hollow
cheeks with sagging creases, the nose rotted back to a stub over an inverted-heart nasal cavity; the jaw
hangs slack and open on its hinge, skewed to the left, the lips shrunk back off irregular teeth (some
missing, one broken) and a shrivelled tongue; the left cheek torn open to bare the mandible ramus, with a
strand of sinew across the hole; forehead creases, a gash across the brow, human ears with a rolled rim.
Sparse, straggly hair: thin matted strands rooted at the crown and combed back over a bare scalp,
receding from the brow, some trailing down onto the nape.

Body: a gaunt torso (narrow hips with iliac crests, a sunken belly, slim ribcage, hunched upper back,
wasted pectorals, bony shoulder points, prominent collarbones, a thin neck with a bite wound); ribs
standing out under the skin, bared in a wound on the left chest where the shirt is ripped away, beside a
sternum ridge; vertebrae and shoulder blades showing through a rip down the back; a bony elbow point, the
ulna ridge and the knob of the ulna at each wrist, a torn left forearm baring the ulna; knuckled bony
hands hanging slack from the wrists, the long three-jointed fingers curled progressively, with knobbly
joints, broken nails and tendons over the backs; bare bony feet with Achilles tendons, ankle knobs,
metatarsal ridges and five knobbly toes, the dragging foot's toes curled under and dug into the earth;
shin crests on the bare lower legs.

Costume: a loose rotting shirt grown over the chest, shoulders and back, bridging the hollows, and from
the pectorals down falling plumb, clear of the sunken belly, in irregular vertical gravity folds to a
ragged hem whose tongues hang over the hips and seat (cloth-thick shells; the hem itself stands off the
bunched trouser waist as a cloth-thick step); a sagging catenary fold across the chest, tension folds
pulled across the shoulder blades toward the reaching arms, a torn collar and holes. A loose right
sleeve torn off below the elbow with an open cuff, sagging under the arm, with folds bunched round the
armpit; a ragged left sleeve stump with a strip hanging from it. Loose calf-length trousers with a
sagging seat, diagonal drape folds on the thighs, compression folds behind the knees and drape folds down
the shins to ragged hems with hanging tongues, drawn in round the bony shins; the left knee is torn
through, baring the kneecap, its flap peeled down the shin. FDM: no shirt tongues, the back rip and the
small holes are left out, the cuffs are drawn in and the hair has half the strands, thicker.

Conventions: millimetres, Z up, the zombie faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Zombie", "diam": 25.0, "size": "M", "height": 31.0, "color": (168, 172, 150)}
TAGS = {"category": "monster", "race": "zombie", "creature_type": "undead", "role": "monster",
        "weapons": [], "gear": [], "armor": "none", "features": ["rags", "barefoot", "rot", "hunched", "claws"], "pose": "shambling"}
INFO = {}


def build():
    return rustmodel.build("zombie", INFO)  # dnd-models/src/models/zombie.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/zombie.py",
#  "items": [
#   {"id": "detail:zombie", "name": "Zombie", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/zombie.jpg", "hp": 22, "armor_class": 8, "challenge": 0.25, "stat_block": "Zombie (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest", "jungle", "urban"],
#     "features": ["barefoot", "claws", "hunched", "rags", "rot"],
#     "immunity": ["poison"],
#     "pose": ["shambling"],
#     "race": ["zombie"],
#     "role": ["monster"]}}
#  ]}
# ///
