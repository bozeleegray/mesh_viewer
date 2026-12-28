"""Chupacabra, Medium, 25 mm base: the "goat-sucker" of Latin American cryptid lore, caught at its kill in a goat pen.
It crouches over a drained nanny goat, one hand pinning her neck, and throws up its head and its quills at the lantern.

Detail pass: sculpted from scratch, no longer the human kit.
- Body: starved ribs and hip bones over a belly tight with blood, on a kangaroo's folded legs (`_leg`); pebbled skin
  with rows of larger scutes beside the backbone.
- Quills: three ranks from the crown to the tail root, longest over the shoulders, flared and swept back (`_quills`).
- Head: a long swollen skull, huge slanting eyes under a brow ridge, slit nostrils, a lipless gape of needle teeth with
  two long fangs, and the pointed tongue it drinks with (`_head`).
- Hands: three long fingers and a thumb with hooked claws (`_hand`), one sunk in the goat's neck, one raised to strike.
- Goat: on her side, legs stiff, head wrenched back, horns, beard and collar bell, two punctures in the throat (`_goat`).

Base (earth): a split-rail fence with its lower rail broken through, a prickly pear in fruit, and the three-toed tracks
of its approach.

Cryptid (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Chupacabra", "diam": 25.0, "size": "M", "height": 16.0, "color": (112, 116, 108)}
TAGS = {"category": "monster", "race": "chupacabra", "creature_type": "monstrosity", "role": "predator",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["quills", "big eyes", "fangs", "claws", "digitigrade legs", "tail", "dead goat", "fence", "cactus"],
        "pose": "crouched over a drained goat, one claw raised"}
INFO = {}


def build():
    return rustmodel.build("chupacabra", INFO)  # dnd-models/src/models/chupacabra.rs


def measure_height(m):
    """Top of the skull above the base top (quills excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/chupacabra.py",
#  "items": [
#   {"id": "detail:chupacabra", "name": "Chupacabra", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 16.0, "preview": "dnd-minis/previews/detail/chupacabra.jpg", "hp_note": "Cryptid", "engraved": "Cryptid",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["grassland"],
#     "features": ["big eyes", "cactus", "claws", "dead goat", "digitigrade legs", "fangs", "fence", "quills", "tail"],
#     "origin": ["latin american"],
#     "pose": ["crouched over a drained goat, one claw raised"],
#     "race": ["chupacabra"],
#     "role": ["predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
