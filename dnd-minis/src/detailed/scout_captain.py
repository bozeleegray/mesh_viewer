"""Scout Captain (#1158), Medium, 25 mm base: the leader of a village scout company, stalking forward
with the same stance as the Hunter (`detailed/hunter.py`), a strung shortbow held low in the left hand,
an arrow nocked and the right hand at the string.

Where the Hunter wears a deep hood, the captain wears a three-cornered hat (brim turned up on three
sides, hat band and an ostrich plume tucked in at the left, from `detailed/bandit_captain.py`), so
the face shows under the brim above the beard. The rabbits are gone: the captain's kit is the quiver
over the back, the belt with its hunting horn (now a signal horn for the company) and the knife, the
fox tail and the flap pouch, and the cross-gartered boots. Base: the same forest floor with the
cloven deer slots, forked twig and mossy stone, and a fern.

Built from the Hunter model: the body, pose, bow, quiver, belt and base come from `hunter.build`, with
the hood and rabbit ops swapped for the captain's hat and an empty set of rabbits for the build (the
hunter module is restored afterwards). No SRD stat block: the base is engraved with the name only.

Conventions: millimetres, Z up, the captain faces -Y, x > 0 is his left side.
"""
import detailed.hunter as hn
from detailed import bandit_captain as bc
from detailkit.bases import base_dims

META = {"name": "Scout Captain", "diam": 25.0, "size": "M", "height": 31.0, "color": (120, 118, 96)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "scout captain",
        "weapons": ["shortbow", "knife"], "gear": ["quiver", "arrows", "hunting horn", "pouch", "fox tail", "belt"],
        "armor": "leather", "features": ["tricorn hat", "plume", "beard", "fur", "boots", "scar", "fringe"],
        "pose": "stalking"}
INFO = {}


def _no_rabbits(*_a, **_k):
    return []


def build(seed=158):
    saved = (hn.hood_ops, hn.rabbit_ops)
    hn.hood_ops = bc.tricorn_ops
    hn.rabbit_ops = _no_rabbits
    try:
        m = hn.build(seed)
    finally:
        hn.hood_ops, hn.rabbit_ops = saved
    INFO.update(hn.INFO)
    return m


def measure_height(m):
    """Highest point of the figure (the hat and plume rise above the crown) above the base top."""
    _R, H, _ = base_dims(META["diam"])
    return float(m.bounding_box()[5] - H)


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
