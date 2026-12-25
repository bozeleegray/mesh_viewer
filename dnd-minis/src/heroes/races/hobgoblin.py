"""Hobgoblin: disciplined goblinoids of human height, broad-shouldered. The hobgoblin kit's head (a heavy
brow, a flat broad nose, a strong jaw with small lower tusks, swept-back pointed ears) with a short
crest of hair when the head is bare."""
import numpy as np

from detailed.hobgoblin import head_ops as hob_head_ops

from heroes.core import RaceKit

BODY = {"scale": 1.04, "head_scale": 1.1, "bulk": 1.05, "chest_mul": 1.05}
TAGS = {"race": "hobgoblin", "creature_type": "humanoid", "features": ["pointed ears", "tusks"]}


class Hobgoblin(RaceKit):
    KEY = "hobgoblin"
    NAME = "Hobgoblin"
    BODY = BODY
    TAGS = TAGS
    COLOR = (136, 124, 112)

    def head(self, hero, cover):
        body, det, ears, P = hob_head_ops(hero.J)
        if cover not in ("helm", "hood"):
            det = det + ears
        return body, det, P


KIT = Hobgoblin()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/hobgoblin.py", "race": {"key": "hobgoblin", "name": "Hobgoblin"}}
# ///
