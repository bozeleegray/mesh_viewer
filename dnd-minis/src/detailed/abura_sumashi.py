"""Abura-sumashi, Small, 25 mm base: the oil-presser of the Kusazumi pass on Amakusa in Japanese folklore, said to be the
ghost of an oil thief. An old woman crossing the pass told her grandchild that a thing dangling an oil bottle used to come
out here. "It still does!" said a voice, and there it was.

Second detail pass, sculpted from scratch; it joins the best of the two versions made for #73 (#1671 and #1674):
- Pose: sprung out onto a boulder of the pass, leaning over its edge on a gnarled staff and dangling the stolen oil
  bottle by its cord in the traveller's face; the oil runs out of the tipped neck and splashes on the path.
- Head: a big, lopsided potato with dents, warts and shoots opening their leaves; one eye popping, the other squinting
  under a heavy brow, a bulbous nose, jug ears and a wide crooked grin with a few teeth left.
- Dress: a straw raincoat (mino) of four layered tiers flaring behind it, a plaited straw collar with a knotted cord,
  straw over the shoulders of its sleeves, a straw skirt hung from a rope under a bare pot belly, and straw sandals.
- Base: the paved pass road with the boulder, a crooked, mossy marker stone, mountain grass, and what the travellers
  dropped when they ran: a burst paper lantern on its stick, a sandal and, behind the boulder, a sedge hat.
In FDM the straw, fingers and grass are fewer and thicker, and the finest creases, ribs and carving are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""

from detailkit import rustmodel

META = {"name": "Abura-sumashi", "diam": 25.0, "size": "S", "height": 19.9, "color": (176, 150, 100)}
TAGS = {"category": "monster", "race": "abura-sumashi", "creature_type": "fey", "role": "thief",
        "weapons": ["staff"], "gear": ["straw raincoat", "straw skirt", "straw sandals", "oil bottle", "gnarled staff"], "armor": "none",
        "features": ["potato head", "sprouting eyes", "crooked grin", "pot belly", "pouring oil", "boulder", "stone pass marker",
                     "dropped lantern", "dropped straw hat", "lost sandal"],
        "pose": "leaning off a boulder on a staff, dangling a stolen bottle of lamp oil"}
INFO = {}


def build():
    return rustmodel.build("abura_sumashi", INFO)  # dnd-models/src/models/abura_sumashi.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/abura_sumashi.py",
#  "items": [
#   {"id": "detail:abura_sumashi", "name": "Abura-sumashi", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.9, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["mountain"],
#     "features": ["boulder", "crooked grin", "dropped lantern", "dropped straw hat", "lost sandal", "pot belly", "potato head", "pouring oil", "sprouting eyes", "stone pass marker"],
#     "gear": ["gnarled staff", "oil bottle", "straw raincoat", "straw sandals", "straw skirt"],
#     "origin": ["japanese"],
#     "pose": ["leaning off a boulder on a staff, dangling a stolen bottle of lamp oil"],
#     "race": ["abura-sumashi"],
#     "role": ["thief"],
#     "weapons": ["staff"]}}
#  ]}
# ///
