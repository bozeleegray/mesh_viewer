"""Noble Prodigy (#1146), Medium, 25 mm base: a young aristocrat for whom magic has always been easy, one boot up on a
stack of the family's tomes, chin raised, conjuring a ringed star on one palm without a glance at the book in the other.

- Pose: weight on the straight left leg, right boot on the books, chest out, head tipped back and turned to the spell.
- Head: a young adult face with one raised eyebrow; hair combed back in strands under a jewelled circlet and tied at
  the nape with a ribbon bow, two loose locks at the temples.
- Dress: a double-breasted frock coat with lapels, a stand-up collar and a knotted cravat, fringed epaulettes, deep
  buttoned cuffs with lace at the wrists, a sash belt with a buckle, breeches and turned-down riding boots.
- Half-cape: pinned at the left shoulder with a brooch, blown back and to the left by the magic.
- Right hand: palm up under a small star with a rune-studded ring round it, flames of light rising off it.
- Left hand: an open grimoire, lines of writing on both pages, a boss on the cover.
- Base: polished tiles inside an engraved magic circle with twelve glyphs, two clasped tomes, the tutor's pointed hat dropped on
  the floor and a rolled scroll.

FDM: thicker cape, ring, flames, trim and pages; the finest grooves left out.

No SRD stat block, so the base carries the name only. The sculpt is an original design.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is the left side.
"""
from detailkit import rustmodel

META = {"name": "Noble Prodigy", "diam": 25.0, "size": "M", "height": 31.0, "color": (112, 96, 142)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "noble",
        "weapons": [],
        "gear": ["grimoire", "circlet", "half-cape", "frock coat", "epaulettes", "cravat", "riding boots", "sash belt",
                 "tomes", "pointed hat", "scroll"],
        "armor": "none",
        "features": ["conjured star", "rune ring", "magic circle", "marble floor", "tied-back hair", "raised eyebrow"],
        "pose": "one boot on a stack of tomes, conjuring a star on the open palm"}
INFO = {}


def build():
    return rustmodel.build("noble_prodigy", INFO)  # dnd-models/src/models/noble_prodigy.rs


def measure_height(m):
    """Crown of the skull above the base top (hair and circlet rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/noble_prodigy.py",
#  "items": [
#   {"id": "detail:noble_prodigy", "name": "Noble Prodigy", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/noble_prodigy.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["urban"],
#     "features": ["conjured star", "magic circle", "marble floor", "raised eyebrow", "rune ring", "tied-back hair"],
#     "gear": ["circlet", "cravat", "epaulettes", "frock coat", "grimoire", "half-cape", "pointed hat", "riding boots", "sash belt", "scroll", "tomes"],
#     "pose": ["one boot on a stack of tomes, conjuring a star on the open palm"],
#     "race": ["human"],
#     "role": ["noble"]}}
#  ]}
# ///
