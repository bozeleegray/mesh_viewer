"""Bog Trader (#1803), tortle, Medium NPC, 25 mm base: his shop hangs from his shell, and he has just the bottle for you.

- Pose: bent forward, the right hand on a burled cane, the left one holding out a corked bottle with a price tag; he looks
  over his spectacles, the left brow raised.
- Tortle: horny hooked beak, whiskers, folded neck, scales on the limbs, three stout fingers with claws, belly plates, domed
  shell with raised scutes and a swelling rim, short tail.
- Clothes: battered top hat with the price still in the band, kerchief, strap with a coin purse.
- Shop: a rope over the shell with a frying pan, a saucepan, a kettle and bottles on cords, a coil of rope; bottles and a ladle
  on the rim; a bedroll across the top. On the bedroll a snail has opened a branch of its own: a bottle on one side of its
  shell, a pan on the other.
- Base: boardwalk over water, bulrushes, a lily pad; a post with the price board (bottle, pan, and a frog whose price is struck
  out); a crate of four jars, and the frog that lifts the lid of its jar and leaves.

Townsfolk NPC of the Swamp Trading Post (`village:swamp_trading_post`); the SRD has no bog trader, so the base carries the
Commoner stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Bog Trader", "diam": 25.0, "size": "M", "height": 19.4, "color": (110, 124, 82)}
TAGS = {"category": "npc", "race": "tortle", "creature_type": "humanoid", "role": "merchant", "armor": "none",
        "weapons": ["none"],
        "gear": ["cane", "bottle", "spectacles", "pans", "kettle", "bedroll", "coin purse"],
        "features": ["shell hung with goods", "beak", "top hat", "whiskers", "snail with a shop", "price board", "crate of jars",
                     "escaping frog", "boardwalk"],
        "pose": "leaning on a cane, offering a bottle"}
INFO = {}


def build():
    return rustmodel.build("bog_trader", INFO)  # dnd-models/src/models/bog_trader.rs


def measure_height(m):
    """Top of the head above the base top, the boardwalk included; the hat and the snail are higher."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bog_trader.py",
#  "items": [
#   {"id": "detail:bog_trader", "name": "Bog Trader", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 19.4, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["swamp"],
#     "features": ["beak", "boardwalk", "crate of jars", "escaping frog", "price board", "shell hung with goods", "snail with a shop", "top hat", "whiskers"],
#     "gear": ["bedroll", "bottle", "cane", "coin purse", "kettle", "pans", "spectacles"],
#     "pose": ["leaning on a cane, offering a bottle"],
#     "race": ["tortle"],
#     "role": ["merchant"]}}
#  ]}
# ///
