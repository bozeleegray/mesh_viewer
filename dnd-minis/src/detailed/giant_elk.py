"""Giant Elk (#1088), Huge in the SRD, on the 50 mm Large base like the other Huge figures: the old guardian of a wood, and the
poacher who came for his antlers is gone. He has planted one forehoof on the poacher's bow and lifts the other over the poacher's
trap, which has closed on its owner's boot. Wrens have nested between his antlers; three chicks gape for the grub the hen brings.

- Antlers: not the Elk's six points but the broad palms of the extinct Irish elk, hollow toward the front like held-up hands, with
  a ridge running over the palm into each of six tines, a brow tine, burrs, hanging moss, and an arrow stuck through the left palm.
- Body: high withers, a heavy neck held upright under rows of long hanging locks, a short coat elsewhere; ears spread, mouth
  closed, looking down his nose at whoever comes next.
- Ground: forest floor with the snapped bow and its string, the jaw trap with boot, chain and stake, a feathered hat, a mossy rock
  with mushrooms, ferns, grass and fallen leaves.

Trunk, legs, hooves, head, wren and grass are shared with the Elk (`dnd-models/src/kits/deer.rs`).

Statistics: name, size and hit points (HP 42) from the SRD 5.1 and 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an original
design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Elk", "diam": 50.0, "size": "L", "height": 28.6, "color": (128, 92, 62)}
TAGS = {"category": "monster", "race": "giant elk", "creature_type": "beast", "role": "forest guardian", "armor": "none",
        "weapons": ["antlers", "hooves"], "gear": ["snapped bow", "jaw trap", "boot", "feathered hat"],
        "features": ["palmate antlers", "nest with chicks", "wren", "hanging moss", "arrow in the antler", "shaggy mane",
                     "cloven hooves", "ferns", "mossy rock", "mushrooms"],
        "pose": "standing tall over a poacher's broken bow, one forehoof raised, looking down"}
INFO = {}


def build():
    return rustmodel.build("giant_elk", INFO)  # dnd-models/src/models/giant_elk.rs


def measure_height(m):
    """Top of the withers above the base top (head and antlers are higher)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_elk.py",
#  "items": [
#   {"id": "detail:giant_elk", "name": "Giant Elk", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 28.6, "hp": 42, "armor_class": 14, "challenge": 2.0, "stat_block": "Giant Elk (SRD 5.1)", "engraved": "HP 42",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest", "grassland", "hills", "mountain"],
#     "features": ["arrow in the antler", "cloven hooves", "ferns", "hanging moss", "mossy rock", "mushrooms", "nest with chicks", "palmate antlers", "shaggy mane", "wren"],
#     "gear": ["boot", "feathered hat", "jaw trap", "snapped bow"],
#     "pose": ["standing tall over a poacher's broken bow, one forehoof raised, looking down"],
#     "race": ["giant elk"],
#     "role": ["forest guardian"],
#     "weapons": ["antlers", "hooves"]}}
#  ]}
# ///
