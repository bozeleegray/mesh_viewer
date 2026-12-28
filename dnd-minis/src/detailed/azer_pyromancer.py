"""Azer Pyromancer (#1045), Medium, 25 mm base: a squat fire-dwarf of living bronze calling a serpent of flame out of a
lava vent. The serpent climbs behind its back, arches over its head and rears above the raised open hand.

- Pose: weight on the straight left leg, right boot up on a basalt column, chest out, face turned up to the serpent.
- Head: the dwarven face (`dwarf.dwarf_face_ops`), a brass brow band, hair of flames streaming back and a long beard of
  flame tongues in two layers whose tips curl off the chest, with flame moustaches.
- Dress: a mantle of overlapping bronze plates, a split robe, a wide buckled belt, a front panel
  with a flame sigil, bracers, metal boots. Bronze bands on the bare upper arms.
- Left hand: a staff with an iron fire basket on top, coals and flames inside.
- Right hand: open, palm up under the serpent's jaws.
- Serpent: a tapering body with belly bands, a crest of flames along the back, a horned head with open jaws.
- Base: six-sided basalt columns of different heights round cooling lava, with the vent the serpent comes from.

FDM: thicker crest, basket bars, trim and flame tips; the finest grooves left out.

No SRD stat block, so the base carries the name only. The sculpt is an original design.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is the left side.
"""
from detailkit import rustmodel

META = {"name": "Azer Pyromancer", "diam": 25.0, "size": "M", "height": 23.0, "color": (186, 104, 52)}
TAGS = {"category": "monster", "race": "azer", "creature_type": "elemental", "role": "spellcaster",
        "weapons": ["staff"],
        "gear": ["brazier staff", "plate mantle", "robe", "belt", "bracers", "brow band"],
        "armor": "none",
        "features": ["fire serpent", "flaming beard", "flaming hair", "bronze body", "lava vent", "basalt columns"],
        "pose": "one boot on a basalt column, calling a fire serpent over the raised hand"}
INFO = {}


def build():
    return rustmodel.build("azer_pyromancer", INFO)  # dnd-models/src/models/azer_pyromancer.rs


def measure_height(m):
    """Crown of the skull above the base top (flames and the serpent rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/azer_pyromancer.py",
#  "items": [
#   {"id": "detail:azer_pyromancer", "name": "Azer Pyromancer", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["caves", "plane-of-fire"],
#     "features": ["basalt columns", "bronze body", "fire serpent", "flaming beard", "flaming hair", "lava vent"],
#     "gear": ["belt", "bracers", "brazier staff", "brow band", "plate mantle", "robe"],
#     "pose": ["one boot on a basalt column, calling a fire serpent over the raised hand"],
#     "race": ["azer"],
#     "role": ["spellcaster"],
#     "weapons": ["staff"]}}
#  ]}
# ///
