"""Black Bear, Medium, 25 mm base: a black bear clambering up onto a mossy tree stump, the right forepaw
hooked over the stump's rim, head lifted and nose raised, sniffing the air.

Built on the Brown Bear's method (`brown_bear.py`: one seamless body swept along a Catmull-Rom spline
with a changing section, directional lock fur from `bodyfur`) but as a black bear, not a small grizzly:
no shoulder hump (the back runs level and the rump stands as high as the shoulders), a long body slung
low and deep on short, thick legs, a straight "Roman" facial profile without the dished stop, a longer, narrower muzzle,
and larger, upright, rounder-tipped ears set high. The coat is short and glossy (shallow, close locks)
with a slightly fuller ruff behind the jaw. Claws are short and strongly hooked for climbing: the paw
on the stump grips its rim with them; the other three paws stand flat (plantigrade hind feet, heel down).
The mouth is closed, the nose pad tipped up with flared nostrils.

Modelled at the Brown Bear's 50 mm scale and scaled by SCALE onto a 25 mm base; every feature-size
clamp (`config.r_feature`, `config.r_haft`) is divided by SCALE while it is built (`_true_scale`, as
the Lion does for its scale-up), so claws, splinters and fern leaflets come out at the printer minimum.

Base (rocky forest floor): the stump, with ridged bark, splayed roots, growth rings and a radial crack on
its cut top and fresh claw scores down its front; a broken slab of wild honeycomb with hexagonal cells
fallen at its foot, a bramble sprig with berries, a fern, mushrooms and pebbles.

Engraved HP 19 (SRD 5.1 Black Bear).

Conventions: millimetres, Z up, the bear faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Black Bear", "diam": 25.0, "size": "M", "height": 11.0, "color": (78, 66, 60)}
TAGS = {"category": "monster", "race": "black bear", "creature_type": "beast", "role": "brute",
        "weapons": ["bite", "claws"], "gear": ["tree stump", "honeycomb"], "armor": "none",
        "features": ["glossy fur", "upright ears", "straight muzzle", "climbing claws"],
        "pose": "clambering onto a stump, nose raised sniffing"}
INFO = {}


def build():
    return rustmodel.build("black_bear", INFO)  # dnd-models/src/models/black_bear.rs


def measure_height(m):
    """Top of the rump above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/black_bear.py",
#  "items": [
#   {"id": "detail:black_bear", "name": "Black Bear", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 11.0, "hp": 19, "armor_class": 11, "challenge": 0.5, "stat_block": "Black Bear (SRD 5.1)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["forest", "mountain"],
#     "features": ["climbing claws", "glossy fur", "straight muzzle", "upright ears"],
#     "gear": ["honeycomb", "tree stump"],
#     "pose": ["clambering onto a stump, nose raised sniffing"],
#     "race": ["black bear"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
