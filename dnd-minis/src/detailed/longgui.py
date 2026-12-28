"""Longgui, Large, 50 mm base: the dragon-headed turtle of Chinese folklore, a dragon's head on the body and shell of
a turtle. In Chinese tradition it is an auspicious beast; the scene here is this figure's own, a wild longgui
disturbed at sea: it surges up over a fishing boat, one webbed forefoot on the boat's stern, which goes under while
the bow lifts, with the neck reared back and the jaws open.

Built here:
- Shell: a domed carapace of 5 vertebral and 8 costal scutes, each a low pyramid with growth rings
  (`scutes`, Voronoi cells on the dome), a flared rim of 26 marginal plates, three keels of hooked
  spines, and barnacle clusters where the sea has got at it.
- Head: a blunt, hook-beaked skull with a heavy brow, forked antlers, cheek spikes, two long barbels and a beard.
- Neck and tail: seamless tubes with the Young Dragon's scales and belly plates (`young_dragon.scale_pass`), a
  swept-back crest down the neck and a finned tail.
- Limbs: scaled forelegs ending in broad webbed, clawed feet.
- Sea: swell over the whole base with a bow wave heaped up in front of the shell, foam and ripples.
- The boat: a planked, open boat with ribs, two benches and a snapped mast; an oar and a cask float beside it.

FDM: thicker antler tips, crest, barbels, claws and planks; no growth rings.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Longgui", "diam": 50.0, "size": "L", "height": 28.0, "color": (74, 122, 108)}
TAGS = {"category": "monster", "race": "longgui", "creature_type": "dragon", "role": "sea beast",
        "weapons": ["bite", "claws", "tail"], "gear": [], "armor": "plate",
        "features": ["shell", "scutes", "shell spines", "antlers", "beak", "barbels", "beard", "webbed feet", "scales",
                     "barnacles", "sea", "bow wave", "fishing boat"],
        "pose": "surging out of the sea with one foot on a fishing boat, neck reared, jaws open"}
INFO = {}


def build():
    return rustmodel.build("longgui", INFO)  # dnd-models/src/models/longgui.rs


def measure_height(m):
    """Crown of the skull, without the antlers, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/longgui.py",
#  "items": [
#   {"id": "detail:longgui", "name": "Longgui", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/longgui.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["dragon"],
#     "environment": ["coast", "water"],
#     "features": ["antlers", "barbels", "barnacles", "beak", "beard", "bow wave", "fishing boat", "scales", "scutes", "sea", "shell", "shell spines", "webbed feet"],
#     "origin": ["chinese"],
#     "pose": ["surging out of the sea with one foot on a fishing boat, neck reared, jaws open"],
#     "race": ["longgui"],
#     "role": ["sea beast"],
#     "weapons": ["bite", "claws", "tail"]}}
#  ]}
# ///
