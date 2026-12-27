"""Bakeneko, Small, 25 mm base: the monster cat of Japanese folklore, a house cat grown old and large that gains
uncanny powers: it walks on its hind legs, licks the lamp oil, and dances at night with a tenugui towel tied on its
head. It dances on its hind legs on the tatami beside a toppled andon lamp, a cloth tied over its head, one paw
raised beckoning and the other swinging a fan, its tail curling up, a ghostly will-o'-the-wisp flame floating by.

Built directly as one signed-distance field in the 25 mm frame: tatami floor; the cat standing up on its hind legs
mid-dance: a long furry body, a round head with pointed ears poking through a tied tenugui towel with a knot, big
round eyes with slit pupils, a whiskered muzzle with a little grin, a raised beckoning paw, a folding fan in the
other paw, a long curling tail; a toppled andon lamp with a spilt oil dish; a floating flame (onibi) on a wisp.

Detail pass (#1978): the beckoning paw raised high beside the head (toe beans out) and the fan arm swung out, so
the face reads; combed fur strands with raised calico patches and a chubby pale belly; whiskers incised across
plump cheeks; a pleated fan on ribs and guard sticks with a raised sun, seigaiha waves and a border on its face;
the onibi a flickering ghost flame (teardrop with licking tongues, hollow eyes and mouth) trailing a swirling wispy
tail with a curl; raised polka dots on the tenugui. FDM: the field grows 0.2 mm.

Base (flagstone): a tatami room.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bakeneko", "diam": 25.0, "size": "S", "height": 13.0, "color": (200, 170, 120)}
TAGS = {"category": "monster", "race": "bakeneko", "creature_type": "monstrosity", "role": "monster cat",
        "weapons": [], "gear": ["polka-dot tenugui", "folding fan"], "armor": "none",
        "features": ["cat on hind legs", "towel on head", "dancing", "beckoning paw", "calico fur",
                     "onibi ghost flame", "toppled andon lamp"],
        "pose": "dancing on its hind legs with a towel on its head"}
INFO = {}


def build():
    return rustmodel.build("bakeneko", INFO)  # dnd-models/src/models/bakeneko.rs


def measure_height(m):
    """Top of its ears above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bakeneko.py",
#  "items": [
#   {"id": "detail:bakeneko", "name": "Bakeneko", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 13.0, "preview": "dnd-minis/previews/detail/bakeneko.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["urban"],
#     "features": ["beckoning paw", "calico fur", "cat on hind legs", "dancing", "onibi ghost flame", "toppled andon lamp", "towel on head"],
#     "gear": ["folding fan", "polka-dot tenugui"],
#     "origin": ["japanese"],
#     "pose": ["dancing on its hind legs with a towel on its head"],
#     "race": ["bakeneko"],
#     "role": ["monster cat"]}}
#  ]}
# ///
