"""Arch-hag, Large, 50 mm base: the apex crone of the Feywild, tall and upright in a gown of moss and bramble,
wearing a crown of antler tines and thorn, leaning on a long thorned staff topped with a seed-pod orb, the free
hand raised in a gesture of binding with spread, clawed fingers.

Body on the clothed human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`, `fist_ops`) at
Large scale (1.45), the same frame as the Frost Giant and Balor. Less stooped than the Green Hag: the back is
long and straight, the chin lifted, the shoulders wide and bony. Face: a long hooked nose, high sunken cheeks,
a sharp jutting chin, deep-set eyes under a heavy brow with a glint in each, pointed fey ears, a thin mouth.
Hair: long grey-green locks streaming back over the shoulders and down the back, matted with burrs.
The free hand is the ghoul's long knuckled hand (`ghoul._hand`), palm out, fingers spread.
Clothing: a long gown in pipe folds that falls to a moss-fringed hem above bare feet, a mantle of moss and
leaves over the shoulders with thorned edges, and sleeves that hang from the elbow in tatters.
Staff: a bramble-wrapped branch with knots and a seed-pod orb caged in four thorns.

Base (earth): a fairy ring of toadstools around her feet, moss-covered stones, a fern clump, a cracked stag skull
with antlers half-buried in the loam, and two thorny bramble runners.

No SRD stat block, so the base is engraved with the name only. Size (Large) and type (fey) are from the
2024 Monster Manual summary at https://www.aidedd.org/monster/arch-hag; the pose and the scene are original.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Arch-hag", "diam": 50.0, "size": "L", "height": 44.0, "color": (92, 116, 98)}
TAGS = {"category": "monster", "race": "arch-hag", "creature_type": "fey", "role": "spellcaster",
        "weapons": ["claws", "staff"], "gear": ["thorn crown", "moss mantle", "seed-pod staff", "tatters"],
        "armor": "none", "features": ["antler crown", "thorns", "pointed ears", "long hair", "clawed hand", "moss gown"],
        "pose": "standing tall, staff planted, free hand raised in a binding gesture"}
INFO = {}


def build():
    return rustmodel.build("arch_hag", INFO)  # dnd-models/src/models/arch_hag.rs


def measure_height(m):
    """Crown of the head above the base top (the staff and the tines excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/arch_hag.py",
#  "items": [
#   {"id": "detail:arch_hag", "name": "Arch-hag", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/arch_hag.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["feywild", "forest", "swamp"],
#     "features": ["antler crown", "clawed hand", "long hair", "moss gown", "pointed ears", "thorns"],
#     "gear": ["moss mantle", "seed-pod staff", "tatters", "thorn crown"],
#     "pose": ["standing tall, staff planted, free hand raised in a binding gesture"],
#     "race": ["arch-hag"],
#     "role": ["spellcaster"],
#     "weapons": ["claws", "staff"]}}
#  ]}
# ///
