"""Werewolf (hybrid form), Medium, 25 mm base: a wolf-headed lycanthrope rearing up on a forest
floor, taller and heavier than the Wererat, the trunk leaning only a little forward, both clawed
hands raised and spread to strike, howling-snarl jaws open, a broken iron manacle still on each
wrist.

Built on existing kits: the Wererat's hybrid body layout and digitigrade legs (`wererat.py`), the
Gnoll's lean arms and raised claw hands (`gnoll.lean_arm_ops`, `raised_claw_hand`, `HairFur`), and
the Wolf's snarling wedge head, ears and paws (`wolf.head_ops`, `ear_ops`, `paw_ops`,
`canine.surface_details`).

Body: a deep barrel chest and heavy round shoulders over a narrow waist (a predator's wedge), a
humped mane of long lock clumps (`bugbear.LockFur` tiers) over the nape, the shoulders and down the
spine, a chest bib; realism-kit muscles under the fur (deltoids, biceps and triceps on the lean arms,
abdominal plates and serratus on the barrel chest); bent digitigrade legs
(thigh, hamstrings, forward knee, high hock) set down on broad wolf hind paws with four toes,
claws and the heel lifted. Fur (`HairFur`): long on the mane and bib, medium on the back and upper
arms and thighs, close on the muzzle, hands and paws.

Head (wolf kit, scaled 1.35, on a thick neck with a cheek ruff fanning back into the mane): long wedge, flat forehead dropping in a stop to the muzzle bridge,
nose leather, the upper lip curled off long canines and the jaw dropped in a snarl, almond eyes
under brow ridges, tall pointed ears laid back.

Gear: the rags of torn breeches as a tattered kilt front and back, split up the left thigh, with loose
thread fringes on the hem (resin), under a rope belt whose hanging ends are knotted; broken iron
manacles on both wrists (a riveted cuff with a hinge knuckle, a lock plate with a keyhole (resin) and a
dangling broken chain link, a second sprung link on the left). Tail: a bushy brush
hanging behind, curving out to the figure's left.

Base (rocky forest floor): a split, gnawed bone, a fallen branch with twigs, a torn shirt scrap, claw
gouges raked into a patch of earth, pebbles.

Engraved HP 58 (SRD 5.1 Werewolf).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Werewolf", "diam": 25.0, "size": "M", "height": 32.0, "color": (118, 110, 104)}
TAGS = {"category": "monster", "race": "werewolf", "creature_type": "humanoid", "role": "brute",
        "weapons": ["claws"], "gear": ["manacles", "rope belt", "bone", "branch"], "armor": "none",
        "features": ["wolf head", "snarl", "fangs", "fur", "mane", "claws", "tail", "digitigrade",
                     "lycanthrope", "ragged clothes"],
        "pose": "rearing, both claws raised"}
INFO = {}


def build():
    return rustmodel.build("werewolf", INFO)  # dnd-models/src/models/werewolf.rs


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/werewolf.py",
#  "items": [
#   {"id": "detail:werewolf", "name": "Werewolf", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/werewolf.jpg", "hp": 58, "armor_class": 11, "challenge": 3.0, "stat_block": "Werewolf (SRD 5.1)", "engraved": "HP 58",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["forest", "hills"],
#     "features": ["claws", "digitigrade", "fangs", "fur", "lycanthrope", "mane", "ragged clothes", "snarl", "tail", "wolf head"],
#     "gear": ["bone", "branch", "manacles", "rope belt"],
#     "immunity": ["bludgeoning", "piercing", "slashing"],
#     "origin": ["greek", "roman"],
#     "pose": ["rearing, both claws raised"],
#     "race": ["werewolf"],
#     "role": ["brute"],
#     "weapons": ["claws"]}}
#  ]}
# ///
