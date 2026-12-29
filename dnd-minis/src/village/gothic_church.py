"""Haunted Gothic Town (#141), batch 3: Desecrated Church (#147). Shared parts of the set: kits::gothic (dnd-models).

`gothic_dark_church` - 3x3 squares, five prints:
    church     - plate with graves, railing and a dead tree; nave with a broken rose window over the 30 mm portal, pews
                 standing and overturned, a defiled altar and a torn-down cross; foot of the bell tower; aisle whose rear
                 bay has collapsed into rubble.
    roof       - sagging slates of the nave with iron cresting; lifts off.
    roof_aisle - lean-to over the bays of the aisle that still stand, broken off at the back; lifts off after the roof.
    belfry     - upper part of the tower with the cracked bell on its frame.
    spire      - leaning eight-sided slate spire with four gargoyles and a bent cross; lifts off.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def dark_church():
    return rustmodel.pieces("gothic_dark_church")


dark_church.open_view = (("roof", "roof_aisle", "spire"), ("roof", "roof_aisle", "spire", "belfry"))


GOTHIC_CHURCH = {
    "gothic_dark_church": ("Desecrated Church", (3, 3), dark_church),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/gothic_church.py",
#  "items": [
#   {"id": "village:gothic_dark_church", "name": "Desecrated Church", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "dark_church",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}}
#  ]}
# ///
