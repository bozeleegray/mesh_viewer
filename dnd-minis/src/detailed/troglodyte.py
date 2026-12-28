"""Troglodyte, Medium, 25 mm base: a squat, stinking cave reptile lunging out of the dark on a rocky
cave floor, hunched low over bent legs, jaws gaping in a hiss, the left claw raised high to rake and
the right reaching forward with its talons splayed; a crest of tall spines stands up from its brow
and runs down the neck and back to the tail.

Body (on the Lizardfolk realism kit, `lizardfolk.py`): limbs as swept elliptical sections
(`leg_ops`, `arm_ops`): heavy, bowed thighs on a deep crouch with the left foot forward, calves
bulging behind the shins, deltoid-capped arms; plantigrade feet with four splayed, knuckled toes,
instep scutes, curved talons and a dewclaw (`foot_ops`); long bony clawed hands (`ghoul._hand`). A
stocky, pot-bellied trunk leaning 30 degrees forward with a hump of muscle over the shoulders, a thick
short neck and a heavy tail that leaves the hips low, tapers steadily (no sausage-thick middle) and
sweeps back and round the figure's right side on the ground (a third support). Skin: the Lizardfolk regional scalation (`scale_pass`, laid out along the body axis
by `Spine`): paired rows of keeled osteoderms down the back, ringed whorls round the tail, broad
shingled belly scutes, granules with scattered tubercles on the flanks and limbs, fine granules on
the head, hands and feet.

Head: blunter and deeper than the lizardfolk's crocodile head: a domed braincase with a flat skull
table, a short, deep snout ending in a blunt rostrum with nostrils on raised bosses, bulging jaw
muscles, and the lower jaw dropped open about 30 degrees round the hinge; a hollow mouth with a
thick tongue, a row of hooked teeth along each jaw (fewer, thicker fangs in FDM); deep-set eyes
under a heavy bony brow with lids and slit pupils (resin); a rimmed tympanum. The head crest: a
fan of tall keeled spines (`lizardfolk.Scute`) rising from the brow over the crown, tallest above
the back of the skull, narrow-based so they stand apart as separate quills, splayed alternately, and two backswept rows of short spikes along each cheek behind the jaw hinge.
The crest carries on down the neck and back, then as a double row merging into one along the tail.

Gear: a ragged hide loincloth (front and rear flaps, `ghoul._flap`) on a twisted rope belt with a
knot and hanging tails, and a necklace of stone beads with three fangs.

Base (rocky cave floor): a stalagmite with drip rings behind the left shoulder, a gnawed femur and
a split rib bone in front, a cluster of cave mushrooms by the tail, pebbles.

Engraved HP 13 (SRD 5.1 Troglodyte).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Troglodyte", "diam": 25.0, "size": "M", "height": 24.0, "color": (118, 124, 98)}
TAGS = {"category": "monster", "race": "troglodyte", "creature_type": "humanoid", "role": "brute",
        "weapons": [], "gear": ["necklace", "rope belt", "bones", "stalagmite", "mushrooms"],
        "armor": "none",
        "features": ["loincloth", "scales", "claws", "tail", "crest", "spines", "fangs", "open mouth"],
        "pose": "hunched lunge, claw raised"}
INFO = {}


def build():
    return rustmodel.build("troglodyte", INFO)  # dnd-models/src/models/troglodyte.rs


def measure_height(m):
    """Crown of the head above the base top (crest spines excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/troglodyte.py",
#  "items": [
#   {"id": "detail:troglodyte", "name": "Troglodyte", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "hp": 13, "armor_class": 11, "challenge": 0.25, "stat_block": "Troglodyte (Monster Manual 2014)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "piercing", "slashing"],
#     "environment": ["caves", "underdark"],
#     "features": ["claws", "crest", "fangs", "loincloth", "open mouth", "scales", "spines", "tail"],
#     "gear": ["bones", "mushrooms", "necklace", "rope belt", "stalagmite"],
#     "pose": ["hunched lunge, claw raised"],
#     "race": ["troglodyte"],
#     "role": ["brute"]}}
#  ]}
# ///
