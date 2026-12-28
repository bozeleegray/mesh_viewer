"""Cloud Giant, Huge, on the 50 mm Large base (#1114): a noble of the high peaks coming down the broken marble stair of
a castle in the clouds, thunderous mace in the right hand, a small thundercloud gathering over the open left palm.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), tall and long-limbed.
- Head: clean-shaven, brows drawn, a rayed circlet with a gem, earrings, long hair streaming in the wind.
- Dress: a pleated tunic with short sleeves, a long robe open over the left leg with cords and a running wave along the
  hem, a broad jewelled collar, a sash with a scroll buckle and two flying tails, a cape held by round brooches with a
  cloud and bolt embroidered on the back.
- Bare arms with armbands and chased bracers; sandals with crossed thongs.
- Mace: seven flanges with waisted edges, collars, a spike, a bound grip and a ball pommel.
- Thundercloud: billows with scrolled curls; lightning runs from it to the bracer and forks out over the fingers.

Base: two curved marble steps, cracked and chipped, a broken fluted column, and a bank of cloud that rolls over the
rim and up to meet the hem of the cape, which rests in it.

FDM: thicker cloth, lightning, flanges and lock tips; the finest grooves left out.

Name, size, hit points, mace and thundercloud from SRD 5.2 (CC-BY-4.0); original sculpt.

Conventions: millimetres, Z up, the giant faces -Y, x > 0 is the left side.
"""
from detailkit import rustmodel

META = {"name": "Cloud Giant", "diam": 50.0, "size": "L", "height": 48.0, "color": (176, 186, 204)}
TAGS = {"category": "monster", "race": "cloud giant", "creature_type": "giant", "role": "brute",
        "weapons": ["mace"], "gear": ["circlet", "cape", "robe", "jewelled collar", "bracers", "sandals"],
        "armor": "none",
        "features": ["thundercloud", "lightning", "cloud bank", "marble steps", "broken column", "flowing hair"],
        "pose": "coming down marble steps, mace raised at the right side, a thundercloud over the open left hand"}
INFO = {}


def build():
    return rustmodel.build("cloud_giant", INFO)  # dnd-models/src/models/cloud_giant.rs


def measure_height(m):
    """Crown of the head above the base top (the circlet and the mace rise above it)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cloud_giant.py",
#  "items": [
#   {"id": "detail:cloud_giant", "name": "Cloud Giant", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 48.0, "preview": "dnd-minis/previews/detail/cloud_giant.jpg", "hp": 200, "armor_class": 14, "challenge": 9.0, "stat_block": "Cloud Giant (SRD 5.1)", "engraved": "HP 200",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["mountain", "plane-of-air"],
#     "features": ["broken column", "cloud bank", "flowing hair", "lightning", "marble steps", "thundercloud"],
#     "gear": ["bracers", "cape", "circlet", "jewelled collar", "robe", "sandals"],
#     "pose": ["coming down marble steps, mace raised at the right side, a thundercloud over the open left hand"],
#     "race": ["cloud giant"],
#     "role": ["brute"],
#     "weapons": ["mace"]}}
#  ]}
# ///
