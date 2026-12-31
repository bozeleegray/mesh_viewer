"""Buggane (#2811), Large, 50 mm base: the ogre of Manx folklore that tore the roof off St Trinian's church again and again, while the
tailor Timothy sewed a pair of breeches in it by candlelight to win a bet.

Here the breeches are the Buggane's own. It has come up through the floor and torn them, and the tailor sews a heart on the thigh.

- Buggane: coarse hair, a pig's snout, tusks, hanging ears. It wears the church roof like a hat and lifts it politely with one hand, and holds
  up its waistband with the other. The tailor has just pricked it: teeth clenched, one eye shut tight with a tear, the other one on the
  needle, the toes of that foot curled up.
- Roof: rows of slates with gaps, copings, torn stones under the eaves, a bell cote with a swinging bell, a stone cross with a ring.
- Tailor: flat cap, spectacles, a tape measure round his neck, one hand on the patch, the needle raised, the thread between them.
- Base: flagstones cracked round the Buggane, slabs pushed up, a wall of the church with a window, fallen stones, a candle, shears, a reel
  of thread.

FDM: thicker fingers, thread, needle, claws and tips, fewer fingers, teeth and locks, wider grooves, no spectacles.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y; the tailor is at -X.
"""
from detailkit import rustmodel

META = {"name": "Buggane", "diam": 50.0, "size": "L", "height": 51.3, "color": (92, 80, 74)}
TAGS = {"category": "monster", "race": "buggane", "creature_type": "giant", "role": "church wrecker", "armor": "none",
        "weapons": ["claws", "tusks"], "gear": ["church roof", "breeches", "needle and thread", "shears", "candle"],
        "features": ["tusks", "pig's snout", "coarse hair", "church roof as a hat", "tailor", "ruined church wall"],
        "pose": "lifting a church roof like a hat while a tailor patches its breeches"}
INFO = {}


def build():
    return rustmodel.build("buggane", INFO)  # dnd-models/src/models/buggane.rs


def measure_height(m):
    """Highest point of the bell cote above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/buggane.py",
#  "items": [
#   {"id": "detail:buggane", "name": "Buggane", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 51.3, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["caves", "hills", "ruins", "urban"],
#     "features": ["church roof as a hat", "coarse hair", "pig's snout", "ruined church wall", "tailor", "tusks"],
#     "gear": ["breeches", "candle", "church roof", "needle and thread", "shears"],
#     "origin": ["britannic"],
#     "pose": ["lifting a church roof like a hat while a tailor patches its breeches"],
#     "race": ["buggane"],
#     "role": ["church wrecker"],
#     "weapons": ["claws", "tusks"]}}
#  ]}
# ///
