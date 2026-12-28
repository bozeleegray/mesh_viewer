"""Gargoyle, Medium, 25 mm base: a winged stone fiend crouched on a broken chunk of parapet, ready to pounce.

Pose: the gargoyle squats on the top of a fallen merlon on digitigrade legs, its hunched, barrel-chested
body leaning forward over the knees. The right arm is planted on the block like a knuckle-walking ape,
clawed fingers splayed and hooked over the edge; the left arm is raised beside the head, the four-clawed
hand open and cocked to strike. Two stone bat wings are half raised behind and swept back. A thick tail
drops over the back of the block onto the flagstones and curls round to the figure's left, ending in a
barbed spade.

Anatomy (realism pass): heavy, brutish anatomy carved in living granite. The limbs are swept elliptical
sections with a radius profile (muscle bellies wasting to tendon) instead of cones with ball joints: a
massive quadriceps, a kneecap and a tapering stone knee spur, a calf belly behind the shin; a bulging
biceps and forearm, a bony olecranon and a hooked elbow spur. Hands and feet: waisted, knuckled
phalanges ending in seamless tapering hooked claws. Torso: pectoral slabs with a sternal furrow, a
rectus abdominis carved as two continuous columns split by a linea alba and crossed by irregular
tendinous grooves (no bead "abs"), staggered serratus slips under the armpits, external obliques over
the flanks, latissimus flares, deltoids, a trapezius hump, shoulder blades, and a vertebral ridge
between paraspinal muscles, set with low, back-raked dorsal spines that shrink toward the hips.

Wings: each built as a hand. A muscled humerus, a bowed forearm, a knobbly wrist with a hooked thumb
claw on the leading edge, and four digits as seamless tapering bones with knuckle swellings, standing
proud of the membrane and ending in small hooked talons. Membranes: a propatagium, three hand panels
billowed back with deeply scalloped, hemmed trailing edges and tension ridges radiating from the wrist
(resin), and the arm panel to the flank and hip.

Tail: one seamless tube tapering smoothly from the root, with a low dorsal keel and a few spines near
the root, ending in a barbed spade (a flat arrowhead plate, back-swept barbs and a central rib).

Head: a broad, low cranium under a heavy, overhanging V brow with a frown furrow; small eyes sunk deep in
shadowed sockets, hollow cheeks under sharp cheekbones; a flat, flared nose with snarl wrinkles across
the bridge and nasolabial folds; a wide snarling mouth opened under a lifted upper lip, long upper
fangs, a row of smaller teeth, lower fangs and two tusks from an underslung jaw; pointed ears swept out
and back with hollowed bowls; and two horns that sweep back, curl down behind the ears and hook forward,
tapering to points with irregular growth ridges fading toward the tip.

Surface (realism pass): weathered granite rather than uniform bubbly noise: broad faceted planes with
terrace-like chipped steps, crease lines, and (resin only) patches of hairline crack networks, pitting,
raised lichen flecks, and jagged surface cracks across the chest, back, hip, a wing and the block.

FDM: drops the crack networks, pits, lichen, surface cracks, nostrils, snarl wrinkles, small teeth, membrane
tension ridges and the dorsal spines (the vertebral ridge and tail keel stay), and thickens membranes,
bones, claw roots, horn tips, spade and features to at least 1.0 mm.

Base (flagstone): the merlon (dressed stone with a chamfered top, a mortar joint, chipped and broken
corners, a crack and a pecked tooling texture), two fallen rubble blocks, a small skull and pebbles.

Engraved HP 52 (SRD 5.1 Gargoyle).

Conventions: millimetres, Z up, the gargoyle faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gargoyle", "diam": 25.0, "size": "M", "height": 28.0, "color": (128, 128, 124)}
TAGS = {"category": "monster", "race": "gargoyle", "creature_type": "elemental", "role": "monster", "weapons": [],
        "gear": ["merlon", "rubble", "skull"], "armor": "none", "features": ["pointed ears", "tusks", "horns",
        "snarl", "fangs", "tail", "spade tail", "wings", "claws", "digitigrade", "hunched"], "pose": "crouching"}
INFO = {}


def build():
    return rustmodel.build("gargoyle", INFO)  # dnd-models/src/models/gargoyle.rs


def measure_height(m):
    """Top of the head above the base top (the raised wing tips are higher)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gargoyle.py",
#  "items": [
#   {"id": "detail:gargoyle", "name": "Gargoyle", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/gargoyle.jpg", "hp": 52, "armor_class": 15, "challenge": 2.0, "stat_block": "Gargoyle (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["hills", "laboratory", "mountain", "plane-of-earth", "ruins", "temple", "tomb", "underdark", "urban"],
#     "features": ["claws", "digitigrade", "fangs", "horns", "hunched", "pointed ears", "snarl", "spade tail", "tail", "tusks", "wings"],
#     "gear": ["merlon", "rubble", "skull"],
#     "immunity": ["poison"],
#     "pose": ["crouching"],
#     "race": ["gargoyle"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["monster"]}}
#  ]}
# ///
