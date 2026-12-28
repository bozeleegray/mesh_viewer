"""Ammit, Large, 50 mm base: the Devourer of the Dead of Egyptian myth, who waits beside the scales of judgment to eat
the hearts of the unworthy. Head of a crocodile, maned forequarters of a lion, hindquarters of a hippopotamus.

Detail pass: a body of its own. It was the Lion (`lion.py`) with a small snout on a ball of a head and a swollen rump.
- Head: long crocodile jaws gaping wide, teeth standing outside the lips, tongue, raised lidded eyes and nostrils, keeled
  scutes. It rises out of a striped headcloth with two lappets on the chest.
- Forequarters of a lion: a mane of separate locks over neck and shoulders, a short coat, clawed paws. The left paw
  pins a heart that has failed the weighing.
- Hindquarters of a hippopotamus: barrel rump and sagging belly in creased bare hide, pillar legs with four broad
  toenails, a short flat tail with a bristle tip.

Base: the Hall of Two Truths. Squared paving inside a ring of incised hieroglyphs. The balance stands on a stepped plinth
with Thoth's baboon on top; the heart sinks, the feather of Maat rises. Four canopic jars with the heads of the sons of
Horus (man, baboon, jackal, falcon), the stump of a papyrus-bundle column and one of its fallen drums.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ammit", "diam": 50.0, "size": "L", "height": 24.0, "color": (150, 120, 80)}
TAGS = {"category": "monster", "race": "ammit", "creature_type": "monstrosity", "role": "devourer",
        "weapons": ["bite", "claws"], "gear": ["scales of judgment", "canopic jars"], "armor": "none",
        "features": ["crocodile head", "mane", "hippo hindquarters", "teeth", "headcloth", "hieroglyphs"],
        "pose": "jaws agape beside the scales, a paw on a condemned heart"}
INFO = {}


def build():
    return rustmodel.build("ammit", INFO)  # dnd-models/src/models/ammit.rs


def measure_height(m):
    """Top of the head above the base top (the scales stand a little higher)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ammit.py",
#  "items": [
#   {"id": "detail:ammit", "name": "Ammit", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/ammit.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["temple", "tomb"],
#     "features": ["crocodile head", "headcloth", "hieroglyphs", "hippo hindquarters", "mane", "teeth"],
#     "gear": ["canopic jars", "scales of judgment"],
#     "origin": ["egyptian"],
#     "pose": ["jaws agape beside the scales, a paw on a condemned heart"],
#     "race": ["ammit"],
#     "role": ["devourer"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
