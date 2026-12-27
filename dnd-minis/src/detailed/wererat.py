"""Wererat (hybrid form), Medium, 25 mm base: a rat-headed lycanthrope creeping forward out of the
sewers on sewer cobbles, hunched low with the knees bent, a shortsword held up in guard in the right
fist and the clawed left hand raised and spread, snarling over a stolen wedge of cheese.

Built on two existing kits: the Gnoll's lean hunched humanoid body (`gnoll.lean_arm_ops`,
`raised_claw_hand`, `grip_hand`, `HairFur`) and the Giant Rat's head, ears and naked tail
(`rat.head_ops`, `ear_ops`, `head_surface_details`, `ScaledTail`).

Body: a narrow, wiry trunk leaning forward from the hips (a slighter, less humped build than the
Gnoll), round shoulders, a short thick neck carrying the head out in front; lean ropy arms; bent
digitigrade legs (thigh, hamstrings, forward knee, high hock) set down on long plantigrade rat feet
(a long sole, five splayed toes, the middle three longest, a claw on each). Short hair coat
(`HairFur`): close on the muzzle and feet, a little longer over the shoulders, nape and chest, lying
down the limbs.

Head (rat kit, scaled 1.3): a long tapering wedge to a pointed muzzle with puffy whisker pads and
staggered rows of whisker follicles, a rhinarium with nostril slits over a split upper lip lifted off
yellow chisel incisors (the lower jaw dropped in a snarl), small dark almond eyes in shallow sockets,
rounded cupped ears with rolled rims set high on the back of the skull.

Gear: ragged breeches cut down to a tattered kilt front and back (vertical folds, ragged hem), a
leather belt with a square buckle and a coin pouch at the left hip, a leather strap across the chest
from the right shoulder. Shortsword (`arms.longsword` at short-blade proportions): a fullered blade
angled up and forward in guard, a quilloned cross-guard, a wrapped grip and a wheel pommel; the right
hand's fingers wrap the grip with the thumb locked over the index finger toward the guard.

Tail: long, thick at the root and tapering strongly, with fine scale rings (staggered tiles on
resin); it drops behind the figure to the cobbles and lies on them round the figure's left side
toward the front.

Base (cobblestone, a sewer floor): a wedge of holed cheese with a gnawed corner at the front right,
a gnawed bone, scattered coins and pebbles.

Engraved HP 33 (SRD 5.1 Wererat).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Wererat", "diam": 25.0, "size": "M", "height": 29.0, "color": (128, 112, 98)}
TAGS = {"category": "monster", "race": "wererat", "creature_type": "humanoid", "role": "skulker",
        "weapons": ["shortsword"], "gear": ["belt", "pouch", "cheese", "coins", "bone"], "armor": "none",
        "features": ["rat head", "snarl", "whiskers", "incisors", "fur", "claws", "tail", "digitigrade",
                     "lycanthrope", "ragged clothes"],
        "pose": "creeping, sword in guard"}
INFO = {}


def build():
    return rustmodel.build("wererat", INFO)  # dnd-models/src/models/wererat.rs


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wererat.py",
#  "items": [
#   {"id": "detail:wererat", "name": "Wererat", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/wererat.jpg", "hp": 33, "armor_class": 12, "challenge": 2.0, "stat_block": "Wererat (SRD 5.1)", "engraved": "HP 33",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["caves", "feywild", "forest", "ruins", "sewer", "shadowfell", "urban"],
#     "features": ["claws", "digitigrade", "fur", "incisors", "lycanthrope", "ragged clothes", "rat head", "snarl", "tail", "whiskers"],
#     "gear": ["belt", "bone", "cheese", "coins", "pouch"],
#     "immunity": ["bludgeoning", "piercing", "slashing"],
#     "pose": ["creeping, sword in guard"],
#     "race": ["wererat"],
#     "role": ["skulker"],
#     "weapons": ["shortsword"]}}
#  ]}
# ///
