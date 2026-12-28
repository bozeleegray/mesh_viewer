"""Merrow, Large, 50 mm base: a brutish sea-ogre heaved up out of the surf on a twisting surge of water, its
heavy scaled fish tail arching behind through a swell, a barbed harpoon raised behind the right shoulder to
throw, the left hand clawing forward, its fanged, finned head roaring.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`) scaled to Large, with one
sagging ogre gut over a lower roll, love handles and a smooth taper into the tail; webbed clawed hands
(`ghoul._hand`, scaled); a mottled, pitted hide. Tail: a tapering tube along a curve with overlapping scales
as a surface displacement (`_scales`, resin), one long rayed and scalloped dorsal fin, and a fluke of two
broad rayed lobes. Head: a heavy brow, a wide gaping maw with rows of fangs and jutting tusks, lidless
bulging fish eyes, rayed fin ears and crest fin, gill slits, barnacles on the shoulders. Harpoon: a long haft
with a binding and a barbed iron head, a rope coil trailing; kelp ribbons hang from the haft and forearm.

Base (rocky): a water sheet with breaking crests rolling outward (swells, curling lips, foam bands and
streaks), a surge column with flow lines, foam collars and spray, a swell under the tail, reef rocks with
barnacles and a starfish.

Engraved HP 45 (SRD 5.1 Merrow).

Conventions: millimetres, Z up, the merrow faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Merrow", "diam": 50.0, "size": "L", "height": 50.0, "color": (80, 120, 110)}
TAGS = {"category": "monster", "race": "merrow", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["harpoon", "claws", "bite"], "gear": ["harpoon", "rope"], "armor": "none",
        "features": ["fish tail", "tusks", "fins", "barnacles", "gills", "webbed claws", "seaweed"],
        "pose": "surging from the surf, harpoon raised to throw"}
INFO = {}


def build():
    return rustmodel.build("merrow", INFO)  # dnd-models/src/models/merrow.rs


def measure_height(m):
    """Crown of the head above the base top (crest fin and harpoon excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/merrow.py",
#  "items": [
#   {"id": "detail:merrow", "name": "Merrow", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/merrow.jpg", "hp": 45, "armor_class": 13, "challenge": 2.0, "stat_block": "Merrow (SRD 5.1)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["coast", "desert", "swamp", "water"],
#     "features": ["barnacles", "fins", "fish tail", "gills", "seaweed", "tusks", "webbed claws"],
#     "gear": ["harpoon", "rope"],
#     "origin": ["irish"],
#     "pose": ["surging from the surf, harpoon raised to throw"],
#     "race": ["merrow"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws", "harpoon"]}}
#  ]}
# ///
