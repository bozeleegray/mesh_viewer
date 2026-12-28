"""Nekomata, Medium, 25 mm base: the forked-tailed cat yokai of Japanese folklore, an old cat grown into
a sorcerous spirit that raises the dead and commands ghost-fire. It arches its back in an old graveyard,
fur on end, one forepaw raised to rake, its two bottle-brush tails curling apart.

Detail pass: its own body, no longer the Panther's (`panther.py`), which made it a smooth big cat.
- Pose: the arched, stiff-legged threat of a cornered cat, the head low and turned to its left, hissing.
- Coat: layered locks along the body, a crest of raised hackles from the nape to the tails, a cheek ruff, a bib,
  feathered elbows and hocks.
- Head: the Panther's snarling face (`panther.head_ops`), larger, with tall, ragged, flattened ears.
- Tails: two thick brushes of locks, swelling towards the tip, curling apart in S-curves.
- An old pet's cord collar with a round bell.

Base (earth): a graveyard. A skeletal arm claws out of a burst mound; a leaning, chipped gravestone on its plinth
stands behind; a torn paper lantern lies on its side; two hitodama (ghost-fires) rise on curling trails.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Nekomata", "diam": 25.0, "size": "M", "height": 14.0, "color": (92, 86, 94)}
TAGS = {"category": "monster", "race": "nekomata", "creature_type": "fey", "role": "trickster",
        "weapons": ["bite", "claws", "ghost-fire"], "gear": ["lantern", "bell collar"], "armor": "none",
        "features": ["two tails", "snarl", "ghost-fire", "fangs"], "pose": "back arched, paw raised, tails up"}
INFO = {}


def build():
    return rustmodel.build("nekomata", INFO)  # dnd-models/src/models/nekomata.rs


def measure_height(m):
    """Top of the arched back above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nekomata.py",
#  "items": [
#   {"id": "detail:nekomata", "name": "Nekomata", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 14.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["mountain"],
#     "features": ["fangs", "ghost-fire", "snarl", "two tails"],
#     "gear": ["bell collar", "lantern"],
#     "origin": ["japanese"],
#     "pose": ["back arched, paw raised, tails up"],
#     "race": ["nekomata"],
#     "role": ["trickster"],
#     "weapons": ["bite", "claws", "ghost-fire"]}}
#  ]}
# ///
