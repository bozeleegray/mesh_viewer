"""Bakezori, Small, 25 mm base: the haunted straw sandal of Japanese folklore, one of the tsukumogami. A
zori thrown away carelessly comes to life after many years, grows a single eye, a mouth and thin arms and
legs, and runs about the house at night singing that it has three eyes and two teeth. Here it stands on end
on its two thin legs on the boards of a veranda, its woven sole as its body, one big eye between the
straps of its thong, its mouth open in song with its tongue out, one arm waving and the other on its hip.
A worn-out geta lies on the boards beside it.

Built directly as one signed-distance field in the 25 mm frame: an oval sole of woven straw (a slab with
cross-weave grooves and a plaited rim of twisted bumps), the thong post and two cloth straps in a V, the
eye (socket, eyeball, pupil, lid), the singing mouth with two teeth and a tongue, thin knobbly legs with
splayed toes, thin arms with three-fingered hands; and a cracked old geta.

Base (flagstone): veranda flagstones.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bakezori", "diam": 25.0, "size": "S", "height": 15.0, "color": (204, 178, 122)}
TAGS = {"category": "monster", "race": "bakezori", "creature_type": "construct", "role": "trickster",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["straw sandal", "single eye", "two teeth", "thin legs", "tsukumogami"],
        "pose": "standing on end, singing, one arm waving"}
INFO = {}


def build():
    return rustmodel.build("bakezori", INFO)  # dnd-models/src/models/bakezori.rs


def measure_height(m):
    """Top of the waving hand or the sole, whichever is higher, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bakezori.py",
#  "items": [
#   {"id": "detail:bakezori", "name": "Bakezori", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/bakezori.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["urban"],
#     "features": ["single eye", "straw sandal", "thin legs", "tsukumogami", "two teeth"],
#     "origin": ["japanese"],
#     "pose": ["standing on end, singing, one arm waving"],
#     "race": ["bakezori"],
#     "role": ["trickster"]}}
#  ]}
# ///
