"""Gold Dragon Wyrmling, Medium, 25 mm base: with whisker tendrils trailing from snout and jaw, swept ringed horns and soft jaw frills.

Built with the Wyrmling kit (`wyrmling.build_wyrmling`): the Young Dragon's body, wings, legs, tail,
scales, spines and boulder, with the gold dragon's horns, frills and crests (`dragon_heads.make_head("gold")`). It is built in the 50 mm frame, grown outward so every
part stays printable, and halved onto the 25 mm base, which makes it a chubbier, softer-featured baby
dragon rearing on its boulder with its jaws open and wings half spread.

Engraved HP 60 (SRD 5.1 Gold Dragon Wyrmling).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailed.wyrmling import build_wyrmling, head_top

META = {"name": "Gold Dragon Wyrmling", "diam": 25.0, "size": "M", "height": 18.0, "color": (214, 174, 74)}
TAGS = {"category": "monster", "race": "gold dragon wyrmling", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["whiskers", "swept horns", "frills", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}


def build(seed=7509):
    return build_wyrmling("gold", seed)


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return head_top()
