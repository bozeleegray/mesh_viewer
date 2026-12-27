"""Fomorian, Huge, on the 50 mm Large base like the other Huge figures (#1129): a misshapen giant of the Underdark
lumbering forward with a stone-headed greatclub raised and its evil eye fixed on its next victim.

No two halves match. The right arm is swollen with muscle and carries the club; the left is thin and long, reaching out
with bony fingers. A hump rises behind the right shoulder, the left leg is thinner with a four-toed foot, and the paunch hangs
in folds over the belt.

Head: thrust forward from the hump and tilted, the left half of the skull swollen round a bulging eye with a ringed
iris and a slit pupil, the right eye a squint under a heavy brow; a lumpy, crooked nose, a mouth dragged down to one
side with a few uneven teeth, a big torn ear and a shrivelled one, growths on the brow, and lank strands of hair.
Skin: folds, warts, boils, ribs and a stitched scar. Ragged hide kilt, a rope belt with a skull and a pouch.
Greatclub: a knotted trunk with a boulder lashed into its split end.

Base (rocky cave floor): stalagmites, cave mushrooms, and what is left of a deep-gnome miner's kit: a pickaxe, a
lantern on its side and a burst sack of cut gems.

No SRD stat block, so the base is engraved with the name only. Size (Huge),
type and habitat (Underdark) are from the summary at https://www.aidedd.org/monster/fomorian; the pose and scene are
original.

FDM: surfaces grow by 0.12 mm, teeth, nails and hair are blunter, and the pupil, the iris ring and the stitches are
wider.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Fomorian", "diam": 50.0, "size": "L", "height": 40.0, "color": (158, 176, 150)}
TAGS = {"category": "monster", "race": "fomorian", "creature_type": "giant", "role": "brute",
        "weapons": ["greatclub", "evil eye"], "gear": ["hide kilt", "rope belt", "pouch", "skull trophy"], "armor": "none",
        "features": ["evil eye", "hunched back", "mismatched arms", "warts", "torn ear", "stalagmites",
                     "miner's pickaxe", "lantern", "spilled gems"],
        "pose": "lumbering forward, greatclub raised, the other hand reaching out"}
INFO = {}


def build():
    return rustmodel.build("fomorian", INFO)  # dnd-models/src/models/fomorian.rs


def measure_height(m):
    """Top of the skull above the base top; the club stands higher."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/fomorian.py",
#  "items": [
#   {"id": "detail:fomorian", "name": "Fomorian", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["caves", "underdark"],
#     "features": ["evil eye", "hunched back", "lantern", "miner's pickaxe", "mismatched arms", "spilled gems", "stalagmites", "torn ear", "warts"],
#     "gear": ["hide kilt", "pouch", "rope belt", "skull trophy"],
#     "pose": ["lumbering forward, greatclub raised, the other hand reaching out"],
#     "race": ["fomorian"],
#     "role": ["brute"],
#     "weapons": ["evil eye", "greatclub"]}}
#  ]}
# ///
