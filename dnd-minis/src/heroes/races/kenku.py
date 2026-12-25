"""Kenku: flightless crow-folk: a crow's head (a long, straight, heavy beak with a slight hook, side eyes,
a sleek feathered crown), feather texture, vestigial folded wings on the back, and scaly legs ending in
taloned feet."""
from heroes.races.avian import AvianKit

BODY = {"scale": 0.94, "head_scale": 1.1, "bulk": 0.88, "chest_mul": 0.96}
TAGS = {"race": "kenku", "creature_type": "humanoid", "features": ["beak", "feathers", "talons", "vestigial wings"]}


class Kenku(AvianKit):
    KEY = "kenku"
    NAME = "Kenku"
    BODY = BODY
    TAGS = TAGS
    COLOR = (118, 118, 122)
    BEAK = dict(beak_len=2.1, hook=0.25, beak_depth=0.7)
    WING_SPAN = 0.55


KIT = Kenku()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/kenku.py", "race": {"key": "kenku", "name": "Kenku"}}
# ///
