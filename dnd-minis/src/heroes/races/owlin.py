"""Owlin: owl-folk of Strixhaven: a round owl head with a facial disc framing big forward-facing eyes, a
short hooked beak and feathered ear tufts, feather texture, folded wings on the back, and feathered legs
ending in taloned feet."""
from heroes.races.avian import AvianKit

BODY = {"scale": 0.98, "head_scale": 1.16, "bulk": 0.95, "chest_mul": 1.05, "belly": 0.3}
TAGS = {"race": "owlin", "creature_type": "humanoid", "features": ["owl head", "facial disc", "wings", "feathers", "talons"]}


class Owlin(AvianKit):
    KEY = "owlin"
    NAME = "Owlin"
    BODY = BODY
    TAGS = TAGS
    COLOR = (142, 132, 118)
    BEAK = dict(beak_len=0.75, hook=0.9, beak_depth=0.7, disc=1.0, tufts=1.0, round_=1.1)


KIT = Owlin()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/owlin.py", "race": {"key": "owlin", "name": "Owlin"}}
# ///
