"""Feywild Court (#1582), batch 3: magic places, on the set kits `kits::fey` and `kits::fey_garden` in dnd-models/.

  fey_walking_hut   Hut on Bird Legs (#1589, 2x2): a crooked log hut on two giant bird legs, after the tale of Baba Yaga; lift-off
                    roof of leaves, stove with a cat, mortar and broom, ladder, a fence of bones with burning skulls.
  fey_crossing      Fey Crossing (#1590, 2x1): two leaning trees that meet in an arch, summer in front and winter behind; charms on
                    solid stems, three marks in the threshold.
  fey_wishing_pool  Wishing Pool (#1591, 2x2): a pool in a rim of marked stones, a hand that offers a coin, a giant water lily, a
                    toad on guard and a frog that was a prince.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def walking_hut():
    """Hut on Bird Legs (#1589), 2x2. Pieces: hut, roof."""
    return rustmodel.pieces("fey_walking_hut")


walking_hut.open_view = (("roof",),)


def crossing():
    """Fey Crossing (#1590), 2x1. Piece: crossing."""
    return rustmodel.pieces("fey_crossing")


def wishing_pool():
    """Wishing Pool (#1591), 2x2. Piece: pool."""
    return rustmodel.pieces("fey_wishing_pool")


FEY_MAGIC = {
    "fey_walking_hut": ("Hut on Bird Legs", (2, 2), walking_hut),
    "fey_crossing": ("Fey Crossing", (2, 1), crossing),
    "fey_wishing_pool": ("Wishing Pool", (2, 2), wishing_pool),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/fey_magic.py",
#  "items": [
#   {"id": "village:fey_crossing", "name": "Fey Crossing", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "crossing",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}},
#   {"id": "village:fey_walking_hut", "name": "Hut on Bird Legs", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "walking_hut",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}},
#   {"id": "village:fey_wishing_pool", "name": "Wishing Pool", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "wishing_pool",
#    "tags": {
#     "environment": ["feywild"],
#     "set": ["feywild"]}}
#  ]}
# ///
