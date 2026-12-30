"""Clockwork Artificer Town (#1603), batch 5: trade, on the kits `kits::cog`, `kits::cog_house` and `kits::cog_works` in
dnd-models/.

  cog_tavern                Piston and Pint Tavern (#1616, 3x2): taproom with an organ that pours the ale and a stage with three
                            mechanical musicians, guest rooms on the upper floor.
  cog_gadget_shop           Gadget Shop (#1617, 2x2): two display windows, counter with a gutted clock, safe, shelves of wares, a
                            great key over the door, a wind-up bird on the roof.
  cog_message_office        Message-Tube Office (#1618, 2x2): sorting wall with pigeonholes, dispatch desk with three tubes,
                            counter with scales and stamps, a fan of seven tubes on the roof.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def tavern():
    """Piston and Pint Tavern (#1616), 3x2. Pieces: ground, upper, roof."""
    return rustmodel.pieces("cog_tavern")


tavern.open_view = (("roof",), ("roof", "upper"))


def gadget_shop():
    """Gadget Shop (#1617), 2x2. Pieces: shop, roof."""
    return rustmodel.pieces("cog_gadget_shop")


gadget_shop.open_view = (("roof",),)


def message_office():
    """Message-Tube Office (#1618), 2x2. Pieces: office, roof."""
    return rustmodel.pieces("cog_message_office")


message_office.open_view = (("roof",),)


COG_TRADE = {
    "cog_tavern": ("Piston and Pint Tavern", (3, 2), tavern),
    "cog_gadget_shop": ("Gadget Shop", (2, 2), gadget_shop),
    "cog_message_office": ("Message-Tube Office", (2, 2), message_office),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/cog_trade.py",
#  "items": [
#   {"id": "village:cog_gadget_shop", "name": "Gadget Shop", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "gadget_shop",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}},
#   {"id": "village:cog_message_office", "name": "Message-Tube Office", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "message_office",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}},
#   {"id": "village:cog_tavern", "name": "Piston and Pint Tavern", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "tavern",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["clockwork"]}}
#  ]}
# ///
