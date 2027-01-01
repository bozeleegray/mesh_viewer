"""Arcanaloth, Medium, 25 mm base: a jackal-headed fiend scholar who deals in secrets and binding contracts, looking up
from an open ledger with the quill already on the page and a knowing half-snarl.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`), hidden by two robes modelled as one solid: a pleated
inner robe and an open, heavier over-robe with a raised border, bell sleeves, a scalloped shoulder cape, a sash with a scroll case, and an amulet.
Head built here: long parted muzzle with teeth, lidded eyes, tall cupped ears (one ringed) and a layered ruff. A brush
of a tail sweeps out from under the hem.

Hands: the clawed left hand carries the ledger from below; the right hand holds a long plume whose nib rests on the page.

Base (flagstone): a stack of books under a guttering candle, sealed scrolls and an unrolled contract with its wax seal.

Arcanaloth has no stat block in SRD 5.1 or 5.2, so the base carries the name only. The sculpt is original.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Arcanaloth", "diam": 25.0, "size": "M", "height": 27.4, "color": (128, 92, 74)}
TAGS = {"category": "monster", "race": "yugoloth", "creature_type": "fiend", "role": "spellcaster",
        "weapons": ["claws", "spells"], "gear": ["ledger", "quill", "robes", "amulet", "scrolls", "books"], "armor": "none",
        "features": ["jackal head", "tall ears", "fangs", "claws", "bushy tail", "bell sleeves"],
        "pose": "writing in an open ledger, looking up"}
INFO = {}


def build():
    return rustmodel.build("arcanaloth", INFO)  # dnd-models/src/models/arcanaloth.rs


def measure_height(m):
    """Top of the skull above the base top (ears excluded)."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/arcanaloth.py",
#  "items": [
#   {"id": "detail:arcanaloth", "name": "Arcanaloth", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.4, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss", "nine-hells"],
#     "features": ["bell sleeves", "bushy tail", "claws", "fangs", "jackal head", "tall ears"],
#     "gear": ["amulet", "books", "ledger", "quill", "robes", "scrolls"],
#     "pose": ["writing in an open ledger, looking up"],
#     "race": ["yugoloth"],
#     "role": ["spellcaster"],
#     "weapons": ["claws", "spells"]}}
#  ]}
# ///
