"""Jackal, Small, 25 mm base: a lean golden jackal trotting across dry ground, head up and turned to
its right, ears pricked, jaws parted mid-yip, the left fore paw lifted.

Built on the Hyena's wolf-kit body (`wolf.py`) but slight and level-backed: a narrow chest, a straight
back with hips as high as the shoulders, long thin legs on small oval paws (`wolf.paw_ops`), a lean
neck and a fox-like head (`wolf.head_ops`) with a long, pointed muzzle, large upright pointed ears with
an inner ridge and a bushy, black-tipped tail carried low. Short close lock fur (`bugbear.LockFur`,
`canine.fur_pass`) with a ruff at the neck and a saddle of coarser guard hair along the back.

Base (earth): a gnawed bone, a bleached ribcage arc, a split shin, pebbles and dry grass tufts.

Realism pass: the hyena features the first version kept are gone. The erect mane of spikes along
the neck and back is replaced by a slightly longer, coarser saddle of close-lying guard hair; the
sagittal crest and the heavy, humped hyena neck give way to a slim neck and a rounded fox-like skull;
the muzzle is shortened from the stretched, crocodile-long snout to a fine, pointed jackal muzzle;
the shoulder blades sit flush with the level back instead of standing in a hump; the ears are large and pointed but with rounded backs and rims instead of flat slabs with square
edges, set a little closer and angled out; the chest and shoulders are lighter.

Detail pass (#693): broader-based, softly pointed ears with tufts of fur in the cup (resin); a nose pad
with nostrils, whisker pads with whisker pits (resin) and a tongue in the parted jaws; the lifted fore paw
shows its digital and metacarpal pads; the tail ends in a pointed black brush of locks; the dry grass
tufts are flat blades arching over instead of round tubes. FDM: thicker blades and brush locks.

Engraved HP 3 (SRD 5.1 Jackal).

Conventions: millimetres, Z up, the jackal faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Jackal", "diam": 25.0, "size": "S", "height": 14.0, "color": (196, 158, 96)}
TAGS = {"category": "monster", "race": "jackal", "creature_type": "beast", "role": "animal",
        "weapons": [], "gear": ["bones", "pebbles"], "armor": "none",
        "features": ["pointed ears", "bushy tail", "dark saddle", "lean build", "open jaws", "claws"],
        "pose": "trotting, head up, yipping, one paw lifted"}
INFO = {}


def build():
    return rustmodel.build("jackal", INFO)  # dnd-models/src/models/jackal.rs


def measure_height(m):
    """Top of the withers above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jackal.py",
#  "items": [
#   {"id": "detail:jackal", "name": "Jackal", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 14.0, "hp": 3, "armor_class": 12, "challenge": 0.0, "stat_block": "Jackal (SRD 5.1)", "engraved": "HP 3",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["desert", "grassland", "ruins", "shadowfell"],
#     "features": ["bushy tail", "claws", "dark saddle", "lean build", "open jaws", "pointed ears"],
#     "gear": ["bones", "pebbles"],
#     "pose": ["trotting, head up, yipping, one paw lifted"],
#     "race": ["jackal"],
#     "role": ["animal"]}}
#  ]}
# ///
