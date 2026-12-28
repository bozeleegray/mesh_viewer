"""Valkyrie, Medium, 25 mm base: a chooser of the slain from Norse mythology, as the Eddic poems describe her: helmeted, in a coat of mail, with shield and a spear whose head shines, and a cloak of swan feathers. She stands on a battlefield among broken weapons, her spear raised, her round shield on her arm, looking down for the fallen she will choose.

Built here:
- A slender woman on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `boot_ops`),
  left foot forward, head bowed; the face of `bandit_kit.head_ops`.
- A knee-length mail coat with short sleeves (`tailor.mail_texture`) over a tunic, a belt, leather boots.
- The rounded nasal helm of `human_fighter.helm_ops` and a long three-strand braid down her back.
- A swan-feather cloak from shoulders to calves: staggered rows of small feathers, long ones at the hem.
- A spear held upright in her right fist, leaf-shaped head; a round planked shield with a domed boss and
  rim on her left forearm.
- A broken sword (`parts.sword_ops`), a broken spear shaft and a dropped helmet on the ground.

Base (earth): a trampled battlefield.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Valkyrie", "diam": 25.0, "size": "M", "height": 24.7, "color": (176, 172, 166)}
TAGS = {"category": "monster", "race": "valkyrie", "creature_type": "celestial", "role": "chooser of the slain",
        "weapons": ["spear"], "gear": ["round shield", "helmet", "swan-feather cloak"], "armor": "mail",
        "features": ["helmet", "mail coat", "braided hair", "swan-feather cloak", "battlefield"],
        "pose": "standing with spear raised and shield on arm, looking down"}
INFO = {}


def build():
    return rustmodel.build("valkyrie", INFO)  # dnd-models/src/models/valkyrie.rs


def measure_height(m):
    """Top of the helm above the base top (spear excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/valkyrie.py",
#  "items": [
#   {"id": "detail:valkyrie", "name": "Valkyrie", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.7, "preview": "dnd-minis/previews/detail/valkyrie.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["mail"],
#     "creature_type": ["celestial"],
#     "environment": ["grassland", "mountain"],
#     "features": ["battlefield", "braided hair", "helmet", "mail coat", "swan-feather cloak"],
#     "gear": ["helmet", "round shield", "swan-feather cloak"],
#     "origin": ["norse"],
#     "pose": ["standing with spear raised and shield on arm, looking down"],
#     "race": ["valkyrie"],
#     "role": ["chooser of the slain"],
#     "weapons": ["spear"]}}
#  ]}
# ///
