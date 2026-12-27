"""Winged Kobold, Small, 25 mm base (#1172): a kobold with a pair of bat-like wings, about to leap off a crag with a
rock to drop. It crouches on the lip, wings thrown up for the first beat, looking down at its target, a
stone balanced on its raised right claw and a crude dagger in the left.

Body, head, scales, claws, crest and tail from the shared kobold kit (`kobold.build_figure`, with the feet raised to
the top of the crag by the pose's `ground`). Wings (`wing`): a bat-like arm grown from the shoulder blade, with a
muscled upper arm, a slim forearm, a hooked thumb and four knuckled fingers that end in talons, and a skin
stretched between them with a scalloped hem, tension lines and a couple of old rents (resin). Gear: a sack of
stones slung on a cross-body strap at the left hip, a rope belt and loincloth, a necklace of teeth.

Base (rocky): the crag, stacked from faceted stones (`galeb_duhr.Facet`), and at its foot the last knight's helm,
stove in by the last rock.

No SRD stat block; size, dagger and dropped rock from the published monster listings, see the README entry.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Winged Kobold", "diam": 25.0, "size": "S", "height": 23.0, "color": (164, 88, 62)}
TAGS = {"category": "monster", "race": "kobold", "creature_type": "dragon", "role": "skirmisher",
        "weapons": ["dagger", "rock"], "gear": ["sack of stones", "rope belt", "necklace"], "armor": "none",
        "features": ["wings", "scales", "claws", "tail", "digitigrade", "horns", "spines", "loincloth"],
        "pose": "crouched on a crag, wings raised, rock ready to drop"}
INFO = {}


def build():
    return rustmodel.build("winged_kobold", INFO)  # dnd-models/src/models/winged_kobold.rs


def measure_height(m):
    """Crown of the head (horns and wings excluded) above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/winged_kobold.py",
#  "items": [
#   {"id": "detail:winged_kobold", "name": "Winged Kobold", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 23.0, "preview": "dnd-minis/previews/detail/winged_kobold.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "environment": ["arctic", "caves", "coast", "desert", "forest", "grassland", "hills", "jungle", "mountain", "plane-of-earth", "ruins", "swamp", "underdark", "urban"],
#     "features": ["claws", "digitigrade", "horns", "loincloth", "scales", "spines", "tail", "wings"],
#     "gear": ["necklace", "rope belt", "sack of stones"],
#     "pose": ["crouched on a crag, wings raised, rock ready to drop"],
#     "race": ["kobold"],
#     "role": ["skirmisher"],
#     "weapons": ["dagger", "rock"]}}
#  ]}
# ///
