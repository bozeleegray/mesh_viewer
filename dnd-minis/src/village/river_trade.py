"""River Trading Post (#1518), batch 4: trade, on the set kit `kits::river` in dnd-models/.

  river_auction_yard  Auction Yard (#1529, 3x2): fenced yard with an auctioneer's platform under a removable canopy, a caged
                  beast that bids for itself, lots with tags and two tiered benches; room for four 25 mm bases on the floor
                  when the benches are taken out. It stands inland: earth to all four edges, no water.
  river_fur_trader  Fur Trader's Store (#1530, 2x2): low log store with its gable to the river, pelts on frames on its walls, a
                  screw press in the yard beside it, counter, rack and strongbox inside; a beaver protests at the door.
  river_weigh_house  Weigh House (#1531, 2x2): porch with a great balance and a seal press, office with a money changer's grille and a
                  tariff board; roof with a sturgeon for a weathervane. In the pans: a duck and a frog with a pointed hat.

The geometry is in dnd-models/src/models/. Builders return {piece_name: Manifold} in assembled position and are
registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def auction_yard():
    """Auction Yard (#1529), 3x2. Pieces: yard, bench_left, bench_back, canopy."""
    return rustmodel.pieces("river_auction_yard")


def fur_trader():
    """Fur Trader's Store (#1530), 2x2. Pieces: ground, roof."""
    return rustmodel.pieces("river_fur_trader")


def weigh_house():
    """Weigh House (#1531), 2x2. Pieces: ground, roof."""
    return rustmodel.pieces("river_weigh_house")


RIVER_TRADE = {
    "river_auction_yard": ("Auction Yard", (3, 2), auction_yard),
    "river_fur_trader": ("Fur Trader's Store", (2, 2), fur_trader),
    "river_weigh_house": ("Weigh House", (2, 2), weigh_house),
}

auction_yard.open_view = (("canopy",), ("canopy", "bench_left", "bench_back"))
fur_trader.open_view = (("roof",),)
weigh_house.open_view = (("roof",),)


# /// mesh_viewer
# {"path": "dnd-minis/src/village/river_trade.py",
#  "items": [
#   {"id": "village:river_auction_yard", "name": "Auction Yard", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "auction_yard",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}},
#   {"id": "village:river_fur_trader", "name": "Fur Trader's Store", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "fur_trader",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}},
#   {"id": "village:river_weigh_house", "name": "Weigh House", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "weigh_house",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}}
#  ]}
# ///
