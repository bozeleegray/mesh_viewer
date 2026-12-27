"""Scout Captain (#1158), Medium, 25 mm base: the leader of a village scout company, stalking forward
with the same stance as the Hunter (`detailed/hunter.py`), a strung shortbow held low in the left hand,
an arrow nocked and the right hand at the string.

Where the Hunter wears a deep hood, the captain wears a three-cornered hat (brim turned up on three
sides, hat band and an ostrich plume tucked in at the left, from `detailed/bandit_captain.py`), so
the face shows under the brim above the beard. The rabbits are gone: the captain's kit is the quiver
over the back, the belt with its hunting horn (now a signal horn for the company) and the knife, the
fox tail and the flap pouch, and the cross-gartered boots. Base: the same forest floor with the
cloven deer slots, forked twig and mossy stone, and a fern.

Built from the Hunter's kit (`dnd-models/src/kits/hunter.rs`): the body, pose, bow, quiver, belt and base are the
Hunter's, with the captain's hat on the head and no rabbits. No SRD stat block: the base is engraved with the name only.

Conventions: millimetres, Z up, the captain faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Scout Captain", "diam": 25.0, "size": "M", "height": 31.0, "color": (120, 118, 96)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "scout captain",
        "weapons": ["shortbow", "knife"], "gear": ["quiver", "arrows", "hunting horn", "pouch", "fox tail", "belt"],
        "armor": "leather", "features": ["tricorn hat", "plume", "beard", "fur", "boots", "scar", "fringe"],
        "pose": "stalking"}
INFO = {}


def build():
    return rustmodel.build("scout_captain", INFO)  # dnd-models/src/models/scout_captain.rs


def measure_height(m):
    """Highest point of the figure (the hat and plume rise above the crown) above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/scout_captain.py",
#  "items": [
#   {"id": "detail:scout_captain", "name": "Scout Captain", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/scout_captain.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["humanoid"],
#     "environment": ["forest", "urban"],
#     "features": ["beard", "boots", "fringe", "fur", "plume", "scar", "tricorn hat"],
#     "gear": ["arrows", "belt", "fox tail", "hunting horn", "pouch", "quiver"],
#     "pose": ["stalking"],
#     "race": ["human"],
#     "role": ["scout captain"],
#     "weapons": ["knife", "shortbow"]}}
#  ]}
# ///
