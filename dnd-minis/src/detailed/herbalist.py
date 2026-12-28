"""Herbalist (#48), Medium, 25 mm base: a gnome herbalist standing with a woven basket of herbs and
mushrooms hanging from her left hand and a fresh-picked herb bundle held up in her right.

Gnome proportions (large head, short limbs); round face with full cheeks, a big bulbous nose, crow's
feet, and round wire spectacles (rims, lenses, bridge and temple arms to the ears). A headscarf tied
at the nape with a knot and two tails, wisps of hair at the temples. A long dress with tubular folds
and a rolled hem, puffed sleeves with rolled cuffs, a fitted bodice with a laced front; an apron with
a pocket, tied at the back in a bow; three dried-herb bundles hanging from the apron string. Woven
basket (over-under weave, rolled rim, wrapped handle) filled with mushrooms and leafy herbs. Small
pointed shoes. Earth base with a mushroom cluster and a fallen leaf.

Realism pass: the spectacles are open rims, so the eyes show through them; laugh lines beside the
nose. The headscarf is embroidered with small rosettes and has a daisy tucked in above the left ear;
a long plait falls from under the knot down the back, tied off with a ribbon and a tuft. Hanging
from the apron string: a bronze sickle tucked in at the back left and three corked vials at the
front right. The apron is gathered at the top and its pocket carries an embroidered sprig; the
dress hem has a zigzag-embroidered band. The basket also holds a cluster of berries and a trowel.
Base: a stone mortar with its pestle and a snail.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Herbalist", "diam": 25.0, "size": "M", "height": 19.0, "color": (140, 132, 112)}
TAGS = {"category": "npc", "race": "gnome", "creature_type": "humanoid", "role": "herbalist",
        "weapons": [], "gear": ["basket", "herb bundle", "spectacles", "apron", "sickle", "vials", "mortar and pestle", "trowel"],
        "armor": "none", "features": ["kerchief", "dress", "braid", "flower", "embroidery"], "pose": "standing"}
INFO = {}


def build():
    return rustmodel.build("herbalist", INFO)  # dnd-models/src/models/herbalist.rs


def measure_height(m):
    """Crown of the skull above the base top (the headscarf rises about 0.4 mm above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/herbalist.py",
#  "items": [
#   {"id": "detail:herbalist", "name": "Herbalist", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/herbalist.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["braid", "dress", "embroidery", "flower", "kerchief"],
#     "gear": ["apron", "basket", "herb bundle", "mortar and pestle", "sickle", "spectacles", "trowel", "vials"],
#     "pose": ["standing"],
#     "race": ["gnome"],
#     "role": ["herbalist"]}}
#  ]}
# ///
