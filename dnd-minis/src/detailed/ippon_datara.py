"""Ippon-datara, Medium, 25 mm base: the one-eyed, one-legged smith spirit of Japanese (Kii, Nara) folklore, said to be
the ghost of a smith who lost an eye watching the furnace and a leg pumping the great foot-bellows (tatara). It is met
on the twentieth of the twelfth month, and leaves single footprints a foot wide in the snow.

Second detail pass, sculpted from scratch:
- Pose: hunched over the anvil on its one bent leg, the sledge hauled up behind its head for the next blow, the other
  hand pinning a half-forged blade with the tongs.
- Head: one huge staring eye (iris with rays, pupil, heavy lids) under a knotted scowl, a squashed nose, a gritted
  snarl with two tusks, a tufted beard, a twisted headband, and a mane that runs down the spine.
- Body: a heavily muscled torso and arms with scars and burn marks, a ragged waistcloth with a rope belt, and a scorched
  leather apron over the knee; a colossal foot with horny nails.
- Hammer: a square sledge with two iron bands, a chamfered, dented face and a wedge peen.
- Base: a clay tatara furnace in flames with tuyere holes and a tapped slag run, the treadle bellows with its duct, an
  anvil on a stump with sparks bursting from it, and one giant footprint in the snow.
In FDM the teeth and hair are fewer and thicker, the sparks blunt, and the scars, the stitching and the iris rays are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Ippon-datara", "diam": 25.0, "size": "M", "height": 25.0, "color": (164, 124, 100)}
TAGS = {"category": "monster", "race": "ippon_datara", "creature_type": "giant", "role": "smith spirit",
        "weapons": ["cross-peen sledge hammer"],
        "gear": ["tongs", "anvil", "foot-bellows", "leather apron", "headband", "tatara furnace"], "armor": "none",
        "features": ["one huge eye", "one leg", "forge", "muscled arms", "scars", "burn scars", "tusks", "tuyeres",
                     "slag run", "star-burst sparks", "giant footprint", "snow"],
        "pose": "hunched on one leg over the anvil, sledge hauled up overhead, tongs pinning a blade"}
INFO = {}


def build():
    return rustmodel.build("ippon_datara", INFO)  # dnd-models/src/models/ippon_datara.rs


def measure_height(m):
    """Crown of the head above the base top (hair and hammer excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ippon_datara.py",
#  "items": [
#   {"id": "detail:ippon_datara", "name": "Ippon-datara", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["arctic", "mountain"],
#     "features": ["burn scars", "forge", "giant footprint", "muscled arms", "one huge eye", "one leg", "scars", "slag run", "snow", "star-burst sparks", "tusks", "tuyeres"],
#     "gear": ["anvil", "foot-bellows", "headband", "leather apron", "tatara furnace", "tongs"],
#     "origin": ["japanese"],
#     "pose": ["hunched on one leg over the anvil, sledge hauled up overhead, tongs pinning a blade"],
#     "race": ["ippon_datara"],
#     "role": ["smith spirit"],
#     "weapons": ["cross-peen sledge hammer"]}}
#  ]}
# ///
