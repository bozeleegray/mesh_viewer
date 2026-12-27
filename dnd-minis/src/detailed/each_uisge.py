"""Each-uisge, Large, 50 mm base: the water horse of Scottish Highland folklore (Irish each uisce, "water
horse"), held to be deadlier than the kelpie. It lives in the sea and the sea lochs rather than in rivers.
A rider who mounts it is stuck fast to its hide; the horse plunges into the depths and devours them, and only
the liver washes ashore. Here it surges out of a breaking sea wave toward the shingle, forequarters reared,
forelegs striking, with a mane of bladderwrack and a torn plaid from its last rider still stuck to its flank.

Body on the Horse kit (`horse.horse_ops`, as for the Nightmare), pitched up 24 degrees about
the hips (`Pitched`, a rotation wrapper round every primitive) and sunk so that the hindquarters are in the
sea. The Kelpie stands on a loch shore with drips and wet weed; this figure is at sea, reared, with
bladderwrack (fronds with air bladders), barnacle and limpet clusters, and the plaid.

Built here:
- Mane and forelock: bladderwrack fronds streaming back from the crest, beaded with air bladders.
- Tail: kelp ribbons trailing back into the wave.
- The plaid: a cloth patch stuck to the left shoulder and flank (an offset shell of the hide), with a
  tartan sett cut as crossing grooves, a torn hem and a strip hanging free (fixed to the hide along its edge).
- Barnacle and limpet clusters on the flanks and chest.
- Base (rocky): the sea over the rear two thirds of the base, rising toward the back into a breaking wave
  that curls over the croup, with foam where the chest breaks the surface; shingle and two rocks on the
  shore in front.

FDM: the tartan grooves are cut wider and shallower, the bladderwrack is thicker.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Each-uisge", "diam": 50.0, "size": "L", "height": 34.0, "color": (40, 58, 62)}
TAGS = {"category": "monster", "race": "each-uisge", "creature_type": "fey", "role": "lure",
        "weapons": ["bite", "hooves"], "gear": [], "armor": "none",
        "features": ["water horse", "bladderwrack mane", "kelp tail", "barnacles", "torn plaid", "breaking wave"],
        "pose": "surging out of a breaking wave, reared, forelegs striking"}
INFO = {}


def build():
    return rustmodel.build("each_uisge", INFO)  # dnd-models/src/models/each_uisge.rs


def measure_height(m):
    """Top of the poll above the base top (mane fronds included)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/each_uisge.py",
#  "items": [
#   {"id": "detail:each_uisge", "name": "Each-uisge", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["coast", "water"],
#     "features": ["barnacles", "bladderwrack mane", "breaking wave", "kelp tail", "torn plaid", "water horse"],
#     "origin": ["irish", "scottish"],
#     "pose": ["surging out of a breaking wave, reared, forelegs striking"],
#     "race": ["each-uisge"],
#     "role": ["lure"],
#     "weapons": ["bite", "hooves"]}}
#  ]}
# ///
