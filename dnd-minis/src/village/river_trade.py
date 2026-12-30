"""River Trading Post (#1518), batch 4: trade away from the water, on the set kit `kits::river` in dnd-models/.

  river_auction_yard  Auction Yard (#1529, 3x2): fenced yard with an auctioneer's platform under a removable canopy, a caged
                  beast that bids for itself, lots with tags and two tiered benches; room for four 25 mm bases on the floor
                  when the benches are taken out. It stands inland: earth to all four edges, no water.

The geometry is in dnd-models/src/models/. Builders return {piece_name: Manifold} in assembled position and are
registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def auction_yard():
    """Auction Yard (#1529), 3x2. Pieces: yard, bench_left, bench_back, canopy."""
    return rustmodel.pieces("river_auction_yard")


RIVER_TRADE = {
    "river_auction_yard": ("Auction Yard", (3, 2), auction_yard),
}

auction_yard.open_view = (("canopy",), ("canopy", "bench_left", "bench_back"))


# /// mesh_viewer
# {"path": "dnd-minis/src/village/river_trade.py",
#  "items": [
#   {"id": "village:river_auction_yard", "name": "Auction Yard", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "auction_yard",
#    "tags": {
#     "environment": ["grassland", "water"],
#     "set": ["river"]}}
#  ]}
# ///
