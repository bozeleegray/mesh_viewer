"""Dretch, Small, 25 mm base: a goose thief who has picked the wrong goose.

Detail pass, sculpted from scratch.
- Pose: squatting over a robbed nest. One fist has the goose by the legs, the other holds up an egg. The goose, wings up,
  has the demon by the ear and pulls; it howls, one eye screwed shut, the other bulging.
- Body: a sack of a belly hanging between the knees, with a navel and rolls of slack skin; hunched back with knobs of spine
  and ribs, thin arms, splayed feet, warts and sores.
- Head: too large, bald and lumpy, with horn stubs, a flat snout, crooked teeth and big ragged ears.
- A gosling has the big toe of its right foot.

Base (mud): the straw nest with eggs, one of them trodden on, a broken picket fence, webbed footprints, and behind the
demon its fetid cloud, rolling out from under it.

Engraved HP 18 (SRD 5.1 Dretch).

Conventions: millimetres, z = 0 at the base top, the dretch faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Dretch", "diam": 25.0, "size": "S", "height": 18.0, "color": (128, 112, 96)}
TAGS = {"category": "monster", "race": "dretch", "creature_type": "fiend", "role": "minion",
        "weapons": ["claws", "bite"], "gear": ["egg"], "armor": "none",
        "features": ["pot belly", "fangs", "fetid cloud", "warts", "ragged ears", "goose", "gosling", "nest"],
        "pose": "squatting, howling, a stolen goose biting its ear, an egg in the other hand"}
INFO = {}


def build():
    return rustmodel.build("dretch", INFO)  # dnd-models/src/models/dretch.rs


def measure_height(m):
    """Crown of the head above the base top (horns and goose excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dretch.py",
#  "items": [
#   {"id": "detail:dretch", "name": "Dretch", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.0, "hp": 18, "armor_class": 11, "challenge": 0.25, "stat_block": "Dretch (SRD 5.1)", "engraved": "HP 18",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["abyss"],
#     "features": ["fangs", "fetid cloud", "goose", "gosling", "nest", "pot belly", "ragged ears", "warts"],
#     "gear": ["egg"],
#     "immunity": ["poison"],
#     "pose": ["squatting, howling, a stolen goose biting its ear, an egg in the other hand"],
#     "race": ["dretch"],
#     "resistance": ["cold", "fire", "lightning"],
#     "role": ["minion"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
