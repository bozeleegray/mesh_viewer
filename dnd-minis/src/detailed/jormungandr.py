"""Jörmungandr, Large, 50 mm base: the World Serpent of Norse mythology, which lies in the ocean encircling the
world, biting its own tail. Its great coils rise and dive through a heaving sea round the whole base, and its
horned head rears out of the water to clamp its jaws on the tip of its own tail, venom dripping from the fangs.

Built here:
- Body: one seamless spline tube, once round the base, thickening from the tail tip to the neck, rising in four
  humps and diving between them; the neck rears at the front right and curves over so the head, seen in profile
  from the front, takes the lifted tail tip into its jaws.
- Head, horns, teeth and scale texture from the Young Dragon (`young_dragon.py`); a low fin crest on the neck
  and humps.
- Venom: three teardrops hanging from the upper fangs, one on a strand.
- Sea: a heaving surface over the whole base with wave and foam crests and foam rings where the coils break it,
  after the Bakunawa (`bakunawa.py`).

Base (rocky): the swapped-in 50 mm ground, under the sea.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Jörmungandr", "diam": 50.0, "size": "L", "height": 20.3, "color": (64, 92, 84)}
TAGS = {"category": "monster", "race": "jormungandr", "creature_type": "monstrosity", "role": "world serpent",
        "weapons": ["bite", "venom"], "gear": [], "armor": "scale",
        "features": ["sea serpent", "biting own tail", "ring of coils", "horns", "dorsal fin crest", "waves",
                     "venom drops"],
        "pose": "coiled in a ring through the sea, biting its own tail"}
INFO = {}


def build():
    return rustmodel.build("jormungandr", INFO)  # dnd-models/src/models/jormungandr.rs


def measure_height(m):
    """Crown of the skull above the base top (horns excluded)."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jormungandr.py",
#  "items": [
#   {"id": "detail:jormungandr", "name": "Jörmungandr", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 20.3, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["monstrosity"],
#     "environment": ["coast", "water"],
#     "features": ["biting own tail", "dorsal fin crest", "horns", "ring of coils", "sea serpent", "venom drops", "waves"],
#     "origin": ["norse"],
#     "pose": ["coiled in a ring through the sea, biting its own tail"],
#     "race": ["jormungandr"],
#     "role": ["world serpent"],
#     "weapons": ["bite", "venom"]}}
#  ]}
# ///
