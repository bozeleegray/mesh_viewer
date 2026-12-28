"""Village Elder (#37), Medium, 25 mm base: a stooped old man, hunched over a shepherd's crook planted in
front of him, both hands stacked on the staff below the hook.

Head: an old, deeply lined face (deep-set eyes with heavy lids and bags, crow's feet, three furrows across
a high forehead, nasolabial folds, a long nose) under bushy, upswept eyebrows built from tufts; a bald
crown with a fringe of long hair round the sides and back; a drooping moustache and a long beard of strand
clumps falling to the rope belt. Body: a hunched back (a rounded hump between the shoulders, the chest
pitched forward, the head raised to look ahead); layered robes - a long under-robe with tubular folds and
a rolled hem pooling on the floor, an open over-robe to below the knee with trimmed front edges, and a
shawl over the shoulders that falls to a point on the back, with a rolled edge and a tasselled fringe; a
rope belt (two twisted strands) knotted at the front with hanging, frayed ends; wide sleeves with turned
cuffs. Crook: a knotty staff with grain grooves and knots, curling at the top into a shepherd's hook,
a hanging charm (a cord, a bead and a carved disc with a sun sign) under the hook's tip. Soft slippers
peek out under the hem. Earth base with a few pebbles.

Realism pass: the face is built on the naturalistic head (open eyes under heavy lids, temples, a brow
ridge, cheekbones, a defined jaw, ears) with the Old Wizard's aged features (long hooked nose, bags,
crow's feet, forehead wrinkles, tufted brows, sideburns) and his drooping, grooved moustache, so the
mouth is covered and the beard grows from a full mass over the jaw and chin instead of starting as a
row of strands under the lip (which read as teeth). The sleeves hold muscled, thin old arms (bandit
realism kit), and both hands wrap the staff with jointed fingers and the thumbs over the index
fingers. Base: a tied cloth bundle on the ground by his feet. This also repairs the build, which broke
when `wizard_mentor.old_face` changed to return a single list.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Village Elder", "diam": 25.0, "size": "M", "height": 31.0, "color": (132, 124, 112)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "elder",
        "weapons": [], "gear": ["crook", "rope belt", "charm"], "armor": "none", "features": ["bald", "moustache",
        "beard", "robe", "hunched"], "pose": "stooped"}
INFO = {}


def build():
    return rustmodel.build("village_elder", INFO)  # dnd-models/src/models/village_elder.rs


def measure_height(m):
    """Crown of the skull above the base top."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/village_elder.py",
#  "items": [
#   {"id": "detail:village_elder", "name": "Village Elder", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/village_elder.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["bald", "beard", "hunched", "moustache", "robe"],
#     "gear": ["charm", "crook", "rope belt"],
#     "pose": ["stooped"],
#     "race": ["human"],
#     "role": ["elder"]}}
#  ]}
# ///
