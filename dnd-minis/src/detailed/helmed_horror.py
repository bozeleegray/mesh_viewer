"""Helmed Horror, Medium, 25 mm base (#1137): a suit of enchanted plate with nobody inside it, risen off the
floor of the workshop that made it and hanging in the air on a rising coil of magic, shield up, a rune-cut
sword upright in its right gauntlet.

The armour is separate pieces held round a thin, twisted core of force (`core_ops`), so there is daylight at the
waist, elbows, knees and wrists and the pieces visibly float: a keeled breastplate with a plackart, a flared
fauld of four lames and a pair of tassets, a stacked gorget, big four-lame pauldrons with standing neck guards,
rerebraces, winged couters, flared vambraces, cuisses, fan-winged poleyns, keeled greaves and pointed sabatons
hanging toes down (`lame` gives each piece its rolled rims and dished, empty ends). Helm (`helm`): a
tall sugarloaf with a deep T-shaped sight, points of light inside it, breaths on the right side, a riveted cross
band and three steel feathers swept back on each side; a plume of arcane fire streams from its crown. Shield: a
curved heater (`Heater`) with a raised border and an eight-pointed star. A torn cape (`sheet`) streams out behind.

Base (flagstone): the binding circle it was called up in, two raised rings with runes between them, and three
standing glyph stones, one for each of the spells its maker proofed it against. Three strands of force rise from
the circle, wind together and carry the figure by its feet.

No SRD stat block; size, flight, sword, shield and spell immunity from the published monster listings, see the
README entry. Distinct from the Animated Armor (`animated_armor.py`), which walks and shares no parts with it.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Helmed Horror", "diam": 25.0, "size": "M", "height": 33.0, "color": (116, 126, 146)}
TAGS = {"category": "monster", "race": "helmed horror", "creature_type": "construct", "role": "guardian",
        "weapons": ["longsword"], "gear": ["heater shield", "cape", "glyph stones"], "armor": "plate",
        "features": ["helm", "magic effect", "runes", "flying"], "pose": "hovering, sword raised, shield up"}
INFO = {}


def build():
    return rustmodel.build("helmed_horror", INFO)  # dnd-models/src/models/helmed_horror.rs


def measure_height(m):
    """Point of the helm above the base top (plume and sword are higher)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/helmed_horror.py",
#  "items": [
#   {"id": "detail:helmed_horror", "name": "Helmed Horror", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 33.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "environment": ["laboratory", "ruins"],
#     "features": ["flying", "helm", "magic effect", "runes"],
#     "gear": ["cape", "glyph stones", "heater shield"],
#     "pose": ["hovering, sword raised, shield up"],
#     "race": ["helmed horror"],
#     "role": ["guardian"],
#     "weapons": ["longsword"]}}
#  ]}
# ///
