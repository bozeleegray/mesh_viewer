"""Town Guard (halberd) (#41), Medium, 25 mm base: a gate guard standing his post, feet apart, the halberd
grounded beside his right foot and held upright in his right fist, the left hand resting on the hilt of
a sidesword at his hip.

Helm: a sallet (a rounded skull with a midline comb, the tail sweeping down and out over the nape, a
visor over the eyes with a horizontal sight slit under a flanged brow, pivot rivets at the temples)
over a bevor that covers the chin and throat, its top edge rolled. Body: a brigandine (a cloth-covered
coat of small plates, shown as rows of rivet heads on a quilted cover, rolled borders at the neck, arm
holes and hem, a buckled belt) over a mail skirt with a ring texture that hangs to mid-thigh; spaulders
of three lames on each shoulder, vambraces with flared cuffs, knee cops with side wings, hose and
boots. Halberd: shaft with an iron butt cap, two riveted langets, a socket with two collars, an axe
blade with a convex bevelled edge, a beard and a pierced hole, a downturned back spike and a long
four-sided top spike. Sidesword: scabbard with a locket and chape, cross-guard, wrapped grip, pommel.
Cobblestone base (the gate road).

Realism pass: the visor is raised and rests over the brow, so the face shows between the sallet's
cheeks and the bevor: a naturalistic head (open eyes, nasolabial folds, crow's feet) with a broken
nose and stubble on the cheeks. The sight slit and the flanged lower edge stay on the raised visor. A
livery badge (a shield with the town's tower, as on the mayor's medallion) is riveted to the left
breast; a ring of three gate keys and a flap pouch hang from the belt; the brigandine has a centre-back
seam; the halberd carries a tassel of cords under the socket; the vambraces are strapped and buckled.
Base: a cast horseshoe with its nail holes and a loose, sunken cobble. FDM leaves the visor plate,
back seam, vambrace straps and keys off (they fall below 1 mm) and thickens the badge and tassel.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Town Guard (halberd)", "diam": 25.0, "size": "M", "height": 31.0, "color": (122, 124, 128)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "guard",
        "weapons": ["halberd", "sword"], "gear": ["belt", "keys", "pouch", "livery badge"], "armor": "mixed",
        "features": ["helm", "boots", "raised visor", "stubble", "tassel"], "pose": "standing"}
INFO = {}


def build():
    return rustmodel.build("town_guard_halberd", INFO)  # dnd-models/src/models/town_guard_halberd.rs


def measure_height(m):
    """Crown of the skull above the base top (the sallet's comb rises about 1 mm above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/town_guard_halberd.py",
#  "items": [
#   {"id": "detail:town_guard_halberd", "name": "Town Guard (halberd)", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/town_guard_halberd.jpg", "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["mixed"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["coast", "desert", "forest", "grassland", "hills", "mountain", "urban"],
#     "features": ["boots", "helm", "raised visor", "stubble", "tassel"],
#     "gear": ["belt", "keys", "livery badge", "pouch"],
#     "pose": ["standing"],
#     "race": ["human"],
#     "role": ["guard"],
#     "weapons": ["halberd", "sword"]}}
#  ]}
# ///
