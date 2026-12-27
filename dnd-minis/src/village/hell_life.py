"""Infernal Citadel (#229), batch 5: daily life of the fiends.

  hell_barracks Legion Barracks (#243, 3x2): symmetric hall with six bunks, polearm racks, shield rows and the legion's standard
                under a flat roof with horned battlements that lifts off.
  hell_tavern   Brimstone Tavern (#244, 3x2): a bar heated by a lava channel, three booths from imp to Large, a notice wall with
                bounties and a hanging sign; hipped roof with a smokestack.
  hell_bazaar   Fiends' Bazaar (#245, 3x2): four stalls (masks, bottled souls, weapons, maps) round a T of 1-inch aisles,
                a cage of imps between the two back stalls, and a skull-lantern arch over each of the three entrances.
                The four hide canopies lift off.

A stall is built in its own frame: x along the counter, customers at -y, counter front at y = 0, back wall at y = 11.
Shared parts come from `hell_kit.py`. Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def bazaar():
    return rustmodel.pieces("hell_bazaar")


bazaar.open_view = (("roof_1", "roof_2", "roof_3", "roof_4"),)
bazaar.open_el = 38.0
bazaar.open_az = (("from SE", -35.0), ("from NW", 145.0))     # the front stalls face the back


def barracks():
    """Legion Barracks (#243), 3x2. Pieces: base, roof. The plan is symmetric about x = 0."""
    return rustmodel.pieces("hell_barracks")


def tavern():
    """Brimstone Tavern (#244), 3x2. Pieces: base, roof. The front wall stands back 2 mm to make room for the sign."""
    return rustmodel.pieces("hell_tavern")


AROUND = (("from S", 0.0), ("from E", -90.0), ("from N", 180.0), ("from W", 90.0))        # interior sheets: every wall
for _f in (barracks, tavern):
    _f.open_view = (("roof",),)
    _f.open_el = 57.0
    _f.open_az = AROUND


HELL_LIFE = {
    "hell_barracks": ("Legion Barracks", (3, 2), barracks),
    "hell_tavern": ("Brimstone Tavern", (3, 2), tavern),
    "hell_bazaar": ("Fiends' Bazaar", (3, 2), bazaar),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/hell_life.py",
#  "items": [
#   {"id": "village:hell_barracks", "name": "Legion Barracks", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_barracks.jpg", "function": "barracks",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_bazaar", "name": "Fiends' Bazaar", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_bazaar.jpg", "function": "bazaar",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_tavern", "name": "Brimstone Tavern", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_tavern.jpg", "function": "tavern",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}}
#  ]}
# ///
