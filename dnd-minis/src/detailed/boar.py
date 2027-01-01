"""Boar (#69), Medium, 25 mm base: charging, head lowered behind its tusks, right fore hoof striking
forward, left fore folded under, right hind driving back. Packed-earth base with clods thrown up
behind the driving hind hoof.

Realism pass: wild-boar proportions, massive wedge-shaped forequarters under a high shoulder hump,
the body laterally narrow and deep, slimmer hindquarters, the back line falling from the withers to
the rump; a long wedge head (straight profile from the crown to the snout disc, heavy jowls, a mobile
snout tapering to a rimmed, dished rhinarium with two nostrils), the upper lip flaring where the tusks
leave the mouth, long lower tusks curving up and back and short upper whetters over them, small
deep-set eyes under a brow; small, erect, leaf-shaped hairy ears set back on the crown.

Second realism pass: the dorsal mane is no longer a heap of separate capsule tufts but one bristle
crest (Crest) raised along the spine from the nape to the loin, longest over the withers and tapering
out at both ends: a narrow fin growing out of a broad ridge of hair, its bristles raked back, the top
edge torn into irregular back-raked points that lean a little left or right like a brush, both faces
scored with shallow raked grooves between the bristle bundles. The body coat is coarse bristle
(StrandFur: lock tiers streaked with strands) on the flanks, spine and rump, the rump fur now falling
straight down (no concentric tiers on the buttocks). Each leg is one seamless tapering tube through
its joints (undead.Tube: no bead or ball at the joints), the cannon and pastern waisted between the
carpus / hock, fetlock and coronet. Cloven hooves rebuilt as two hard horn claws (Claw: flat inner
faces either side of an open cleft, a straight sloping dorsal wall to a pointed toe, toes converging,
a flat sole) over soft heel bulbs, with two small pointed dewclaws tucked high behind the fetlock
instead of round knobs. The thin tail is a single tapering tube hanging in a slight S, ending in a
flattened tassel grooved into strands and drawn to a point. Ungulate legs keep their muscular upper
leg, bony carpus / hock, fetlock and Achilles tendon.

Conventions: millimetres, Z up, the boar faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Boar", "diam": 25.0, "size": "M", "height": 15.0, "color": (128, 112, 100)}
TAGS = {"category": "monster", "race": "boar", "creature_type": "beast", "role": "animal", "weapons": [], "gear": [],
        "armor": "none", "features": ["tusks", "tail", "fur", "mane", "hooves"], "pose": "charging"}
INFO = {}


def build():
    return rustmodel.build("boar", INFO)  # dnd-models/src/models/boar.rs


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/boar.py",
#  "items": [
#   {"id": "detail:boar", "name": "Boar", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "hp": 11, "armor_class": 11, "challenge": 0.25, "stat_block": "Boar (SRD 5.1)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["slashing"],
#     "environment": ["forest", "grassland", "hills"],
#     "features": ["fur", "hooves", "mane", "tail", "tusks"],
#     "pose": ["charging"],
#     "race": ["boar"],
#     "role": ["animal"]}}
#  ]}
# ///
