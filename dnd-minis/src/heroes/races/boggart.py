"""Boggart: the small, squat goblinfolk of Lorwyn-Shadowmoor: Small and stocky (16 mm to the crown), short
bowed legs and big bare feet, a wide goblin head with heavy brows and big ears, one torn and one drooping;
they go barefoot."""
import numpy as np

from heroes.races.goblin import Goblin

BODY = {"scale": 0.64, "head_scale": 1.55, "torso_mul": 0.9, "leg_mul": 0.8, "arm_mul": 1.05, "span_mul": 1.1, "bulk": 1.1,
        "belly": 0.6, "size": "S", "hand_mul": 1.15, "foot_mul": 1.3, "ankle": 1.3}
TAGS = {"race": "boggart", "creature_type": "humanoid", "features": ["big ears", "torn ear", "bare feet", "squat"]}


class Boggart(Goblin):
    KEY = "boggart"
    NAME = "Boggart"
    BODY = BODY
    FEET = "bare"
    TAGS = TAGS
    COLOR = (130, 128, 112)
    TORN = 1
    DROOP = (0.6, 0.0)

    def feet(self, f, hero):
        from detailed.folk import bare_foot_ops
        from detailed.canine import _n
        J = hero.J
        for sx in (-1, 1):
            an = J[("ankle", sx)]
            fw = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
            b, d = bare_foot_ops(an, fw, hero.g + 0.05, s=hero.s * 1.35, toe_spread=1.3)
            for op, q, k in b + d:
                f.apply(q, op, k)


KIT = Boggart()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/boggart.py", "race": {"key": "boggart", "name": "Boggart"}}
# ///
