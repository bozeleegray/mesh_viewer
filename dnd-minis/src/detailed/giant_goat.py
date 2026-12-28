"""Giant Goat (new monster), Large, 50 mm base: a great mountain goat charging off a rock step, the
head raised to brow level with the chin tucked so the brow and horn bosses lead, the neck thrust out,
the body tilted forward, the forelegs gathered back under the chest and the hind legs extended in a
drive, its massive ridged horns sweeping back and round over the neck.

Detail pass: the charge pose (above); a flowing beard tuft of nine packed locks swept back under the
throat, with strand grooves (resin); horns heavier at the base with a triangular section (a keel
along the outer edge of the curl), a shorter spiral that ends back by the ears, clear of the cheeks,
and deeper growth grooves that ride up over the keel; hooves set on their own ground level; the base
gains the rock step with fallen chips, and cushions of alpine flowers.

Body: one seamless form swept along a Catmull-Rom spline with a changing section (as the Brown Bear
and Giant Badger): a long narrow head with a Roman nose, a thick muscular neck lowered for the
charge, a deep chest and barrel, a level back, a short upturned tail. Coat: a long shaggy beard
and throat mane, a coarse coat (noise and directional
streaks on resin).

Horns: two heavy horns spiralling back and outward from the crown, each a tapering tube along a
logarithmic spiral with raised growth ridges ringing it.

Head: eyes with horizontal pupils, ears swept sideways, nostrils, a long beard.

Legs: long and strong; the forelegs braced forward, the hind legs gathered to push, each with a
knee or hock, a pastern and a cloven hoof (two toes with a cleft).

Base (rocky mountain ledge): stepped slabs and scree, a tuft of grass.

Realism pass: the coat is long shaggy locks hanging down and back from the dorsal line
(grooves phased by the distance along the spine, slanted back as they descend; `spinefur`), with
the grain running down the legs and short close hair below the knees and hocks; the old
world-aligned streaks drew contour rings round the body. Body masses under the swept form (shoulder
blades, points of the shoulder, brisket, haunches, a tucked-up belly). Jointed legs in place of
straight cones on ball knees: upper arm to the elbow, forearm with its muscle belly, a flat knee, a
slim cannon, fetlock and pastern in front; thigh, stifle, gaskin, Achilles tendon to a sharp hock
and a long cannon behind. Cloven hooves as two wedge-shaped claws with a cleft, a coronet and two
dewclaws. A beard of seven separate locks instead of one drip. Horn annulations cut as shallow
grooves (closer toward the tip) instead of added hoops.

Engraved HP 19 (SRD 5.1 Giant Goat).

Conventions: millimetres, Z up, the goat faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Goat", "diam": 50.0, "size": "L", "height": 26.0, "color": (156, 146, 128)}
TAGS = {"category": "monster", "race": "giant goat", "creature_type": "beast", "role": "charger",
        "weapons": ["ram"], "gear": [], "armor": "none",
        "features": ["spiral horns", "beard", "shaggy coat", "cloven hooves"], "pose": "head lowered to charge"}
INFO = {}


def build():
    return rustmodel.build("giant_goat", INFO)  # dnd-models/src/models/giant_goat.rs


def measure_height(m):
    """Top of the back above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_goat.py",
#  "items": [
#   {"id": "detail:giant_goat", "name": "Giant Goat", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 26.0, "hp": 19, "armor_class": 11, "challenge": 0.5, "stat_block": "Giant Goat (SRD 5.1)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland", "hills", "mountain"],
#     "features": ["beard", "cloven hooves", "shaggy coat", "spiral horns"],
#     "pose": ["head lowered to charge"],
#     "race": ["giant goat"],
#     "role": ["charger"],
#     "weapons": ["ram"]}}
#  ]}
# ///
