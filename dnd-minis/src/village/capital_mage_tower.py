"""Royal Capital (#209): Academy Mage Tower (`capital_mage_tower`, #223).

The tall tower of the mage academy, 2x2 squares, four prints:

    tower        - flagstone plate; a round ashlar tower (r 14 mm, 70 mm) on a battered plinth with
                   a 10 x 30 mm arched door, arrow-slit windows, and two balconies (z 38 and 54):
                   45-degree corbelled rings with a coping rail on round balusters, each reached by
                   an arched door. Inside, a 45-degree corbelled ledge at 38 mm carries the
                   removable floor; a locating ring on the wall top takes the observatory.
    floor        - removable upper floor resting on the ledge (flagstones, a trap door).
    observatory  - the top room: a ring wall with four tall arched windows, a floor, a brass
                   telescope on a tripod and a star-chart table; a locating ring for the spire.
    spire        - removable slender slate spire with a 45-degree cavity, topped by an
                   octahedral crystal finial on a collar.

Frame: centred on the plate, z up; everything inside 50.8 x 50.8 mm.
"""
from detailkit import rustmodel


def mage_tower():
    return rustmodel.pieces("capital_mage_tower")


mage_tower.open_view = (("spire",), ("spire", "observatory", "floor"))
mage_tower.open_el = 60.0

CAPITAL_MAGE_TOWER = {
    "capital_mage_tower": ("Academy Mage Tower", (2, 2), mage_tower),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_mage_tower.py",
#  "items": [
#   {"id": "village:capital_mage_tower", "name": "Academy Mage Tower", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_mage_tower.jpg", "function": "mage_tower",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["capital"]}}
#  ]}
# ///
