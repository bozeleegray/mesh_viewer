"""Guard Captain (#42), Medium, 25 mm base: a veteran captain of the watch standing square, chest out and
chin up, his right hand resting on the pommel of a longsword whose point is planted on the flagstones in
front of him, his left fist on his belt.

Helm: an open-faced helm (a rounded skull, a brow band riveted round it, hinged cheek plates down the
sides of the face, a flared neck guard) with a tall arched comb crest whose top is roped; the whole face
shows. Face: a lined, weathered face with a heavy brow, a broken nose, a scar running from the brow
across the left eye to the cheek and a short, cropped beard with a moustache. Armour: a breastplate with
a medial ridge and engraved borders (double lines round the neck and arm openings and down the sides,
a vine scroll on each side of the chest and a sunburst over the sternum), three fauld lames and two
tassets over a padded skirt, pauldrons of a dome and three lames, vambraces and couters, knee cops and
boots. Cloak: hanging from the shoulders down the back almost to the ground, a rolled collar over the
pauldrons, tubular folds and a heavy hem, gathered at a round clasp (a boss in a beaded rim) on the
right collarbone. Sword: a longsword with a bevelled blade and fuller, a cross-guard with flared
quillons, a wrapped grip and a wheel pommel. Belt with a buckle and a dagger on the right hip.
Flagstone base.

Realism pass: a naturalistic, aged head under the helm (open eyes under lids, crow's feet, nasolabial
folds) keeps the broken nose, scar and cropped beard. A rank sash crosses the breastplate from the
right shoulder to the left hip, gathered in a knot there with two fringed tails. The cloak hangs in
deeper tubular folds down the back with an embroidered border band (running stitch and a lozenge
chain) above the heavy hem. Prick spurs strapped round the heels of the boots. Base: a watch lantern
(pierced cap, ring handle, horn panes in a frame) standing on the flagstones. FDM leaves the spur
straps off.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Guard Captain", "diam": 25.0, "size": "M", "height": 31.0, "color": (128, 122, 116)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "guard captain",
        "weapons": ["longsword", "dagger"], "gear": ["belt", "sash", "spurs", "lantern"], "armor": "mixed",
        "features": ["helm", "beard", "moustache", "scar", "cloak", "boots", "embroidery"], "pose": "standing"}
INFO = {}


def build():
    return rustmodel.build("guard_captain", INFO)  # dnd-models/src/models/guard_captain.rs


def measure_height(m):
    """Crown of the skull above the base top (the helm's crest rises above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/guard_captain.py",
#  "items": [
#   {"id": "detail:guard_captain", "name": "Guard Captain", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/guard_captain.jpg", "hp": 75, "armor_class": 18, "challenge": 4.0, "stat_block": "Guard Captain (SRD 5.2)", "engraved": "HP 75",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["coast", "desert", "forest", "grassland", "hills", "mountain", "urban"],
#     "features": ["beard", "boots", "cloak", "embroidery", "helm", "moustache", "scar"],
#     "gear": ["belt", "lantern", "sash", "spurs"],
#     "pose": ["standing"],
#     "race": ["human"],
#     "role": ["guard captain"],
#     "weapons": ["dagger", "longsword"]}}
#  ]}
# ///
