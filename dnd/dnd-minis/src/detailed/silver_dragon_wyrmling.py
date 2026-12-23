"""Silver Dragon Wyrmling, Medium, 25 mm base: with a smooth sweeping head frill webbed back from the brow, short horns and a chin frill.

Built with the Wyrmling kit (`wyrmling.build_wyrmling`): the Young Dragon's body, wings, legs, tail,
scales, spines and boulder, with the silver dragon's horns, frills and crests (`dragon_heads.make_head("silver")`). It is built in the 50 mm frame, grown outward so every
part stays printable, and halved onto the 25 mm base, which makes it a chubbier, softer-featured baby
dragon rearing on its boulder with its jaws open and wings half spread.

Engraved HP 45 (SRD 5.1 Silver Dragon Wyrmling).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailed.wyrmling import build_wyrmling, head_top

META = {"name": "Silver Dragon Wyrmling", "diam": 25.0, "size": "M", "height": 18.0, "color": (192, 198, 206)}
TAGS = {"category": "monster", "race": "silver dragon wyrmling", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["head frill", "chin frill", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}


def build(seed=7510):
    return build_wyrmling("silver", seed)


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return head_top()
