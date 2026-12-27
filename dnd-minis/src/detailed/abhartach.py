"""Abhartach, Medium, 25 mm base: the dwarf chieftain of Irish folklore who rose from his grave as one of the
undead (marbh bheo) of Slaghtaverty in County Londonderry. A small, cruel tyrant and sorcerer, he was killed by
the chieftain Cathán, buried standing upright, and came back out of the earth the next night to demand a bowl of
blood from the veins of his subjects; killed twice more, he rose twice more, until a druid told Cathán to slay
him with a sword of yew, bury him upside down, ring the grave with thorns and roll a great stone over it. The
stone, the Giant's Grave, still lies there under a lone hawthorn. Here he has just come up out of the grave,
the stone shoved askew behind him, and holds out his bowl for blood.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops` without its face details) with
the dwarf proportions of `dwarf.DWARF`: short and broad, the back a little bowed, the head thrust forward.
- Face: gaunt and grave-withered: deep sockets with small glaring eyes under a heavy brow, sunken cheeks and
  temples, a thin hooked nose, the lips drawn back from two long fangs, pointed ears.
- Hair and beard: long, lank locks from under a plain gold circlet, falling over the shoulders and down the
  back; a long, thin, straggling beard in forked strands down his chest.
- Clothes: a chieftain's ankle-length léine, mouldered and torn at the hem, belted at the waist; a heavy
  mantle (brat) over the shoulders, falling in tattered folds to the ground behind, pinned at the right
  shoulder with a great penannular brooch; a twisted gold torc round his neck.
- Hands: bony, with long hooked nails (`ghoul._hand`). The left holds the bowl out at chest height on its
  palm; the right reaches forward, clawed.

Base (earth): the opened grave, a heap of turned earth and clods round his feet; the great flat capstone
shoved off it and tipped up behind him on his left; the lone hawthorn growing at the back on his right, its
trunk twisted and leaning, with thorny branches and clumps of leaves; a ring of cut thorn branches lying round
the grave; and in front, the broken yew-wood sword.

FDM: thicker nails, thorns, beard strands, hair locks, brooch pin and hem rags.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Abhartach", "diam": 25.0, "size": "M", "height": 21.0, "color": (96, 92, 84)}
TAGS = {"category": "monster", "race": "abhartach", "creature_type": "undead", "role": "vampire chieftain",
        "weapons": ["claws", "bite"], "gear": ["bowl of blood", "gold circlet", "torc", "brooch", "mantle"],
        "armor": "none",
        "features": ["dwarf", "vampire", "fangs", "claws", "long beard", "long hair", "pointed ears", "grave",
                     "capstone", "hawthorn", "thorns", "yew sword"],
        "pose": "risen from his grave, holding out a bowl for blood, the other hand clawed"}
INFO = {}


def build():
    return rustmodel.build("abhartach", INFO)  # dnd-models/src/models/abhartach.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/abhartach.py",
#  "items": [
#   {"id": "detail:abhartach", "name": "Abhartach", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["grassland", "hills", "shadowfell", "tomb"],
#     "features": ["capstone", "claws", "dwarf", "fangs", "grave", "hawthorn", "long beard", "long hair", "pointed ears", "thorns", "vampire", "yew sword"],
#     "gear": ["bowl of blood", "brooch", "gold circlet", "mantle", "torc"],
#     "origin": ["irish"],
#     "pose": ["risen from his grave, holding out a bowl for blood, the other hand clawed"],
#     "race": ["abhartach"],
#     "role": ["vampire chieftain"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
