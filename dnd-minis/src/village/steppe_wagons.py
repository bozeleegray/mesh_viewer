"""Steppe Nomad Camp (#162), batch 2: wagons, built on the set kit (dnd-models/src/kits/steppe_camp.rs).

  steppe_tent_wagon  Rolling Tent Wagon (#166, 3x2): a felt tent riding on a plank wagon deck with
                     carved side boards, on four large spoked wheels with iron tyres; a drawbar with
                     hounds runs forward to two ox yokes resting on their bows; rear steps climb to a
                     railed porch at the tent door; wheel ruts trail behind. Pieces: base, roof.
  steppe_cart_train  Supply Cart Circle (#167, 3x2): three parked carts in a defensive arc, each with
                     a different load (sacks and a water cask; rolled felts, folded lattice walls and
                     roof poles; a felt-covered load lashed with ropes), shield screens on the outer
                     side, wheels chained and roped together, and two clear firing positions for
                     Medium figures inside the arc. One piece.

Units mm, Z up, front = -Y."""

from detailkit import rustmodel


# ================================================================== #166 Rolling Tent Wagon
def tent_wagon():
    return rustmodel.pieces("steppe_tent_wagon")


def cart_train():
    return rustmodel.pieces("steppe_cart_train")


STEPPE_WAGONS = {
    "steppe_tent_wagon": ("Rolling Tent Wagon", (3, 2), tent_wagon),
    "steppe_cart_train": ("Supply Cart Circle", (3, 2), cart_train),
}

tent_wagon.open_view = (("roof",),)
tent_wagon.open_el = 72.0
cart_train.open_view = ((),)
cart_train.open_el = 60.0

# /// mesh_viewer
# {"path": "dnd-minis/src/village/steppe_wagons.py",
#  "items": [
#   {"id": "village:steppe_cart_train", "name": "Supply Cart Circle", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "cart_train",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_tent_wagon", "name": "Rolling Tent Wagon", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "tent_wagon",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}}
#  ]}
# ///
