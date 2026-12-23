"""Bronze Dragon Wyrmling, Medium, 25 mm base: with swept ringed horns, a ridged frill fanned between horn and jaw and tendrils on the jaw.

Built with the Wyrmling kit (`wyrmling.build_wyrmling`): the Young Dragon's body, wings, legs, tail,
scales, spines and boulder, with the bronze dragon's horns, frills and crests (`dragon_heads.make_head("bronze")`). It is built in the 50 mm frame, grown outward so every
part stays printable, and halved onto the 25 mm base, which makes it a chubbier, softer-featured baby
dragon rearing on its boulder with its jaws open and wings half spread.

Engraved HP 32 (SRD 5.1 Bronze Dragon Wyrmling).

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
from detailed.wyrmling import build_wyrmling, head_top

META = {"name": "Bronze Dragon Wyrmling", "diam": 25.0, "size": "M", "height": 18.0, "color": (154, 112, 56)}
TAGS = {"category": "monster", "race": "bronze dragon wyrmling", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["swept horns", "ridged frill", "jaw tendrils", "open mouth", "scales", "wings", "claws", "tail", "spines"],
        "pose": "rearing"}


def build(seed=7507):
    return build_wyrmling("bronze", seed)


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return head_top()
