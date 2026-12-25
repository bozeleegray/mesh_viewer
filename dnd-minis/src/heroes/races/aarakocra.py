"""Aarakocra: bird-folk of the high places: an eagle-like head (a rounded crown, a strong hooked beak with a
cere, side eyes under heavy brows, swept-back crest feathers), feather texture, a pair of folded wings on the
back with long primaries reaching the calves, and scaly legs ending in taloned feet."""
from heroes.races.avian import AvianKit

BODY = {"scale": 1.0, "head_scale": 1.1, "bulk": 0.9, "chest_mul": 1.02}
TAGS = {"race": "aarakocra", "creature_type": "humanoid", "features": ["beak", "wings", "feathers", "talons"]}


class Aarakocra(AvianKit):
    KEY = "aarakocra"
    NAME = "Aarakocra"
    BODY = BODY
    TAGS = TAGS
    COLOR = (140, 130, 116)
    BEAK = dict(beak_len=1.5, hook=0.8, beak_depth=0.85, crest=0.9)


KIT = Aarakocra()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/aarakocra.py", "race": {"key": "aarakocra", "name": "Aarakocra"}}
# ///
