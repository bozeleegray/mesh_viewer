"""Haunted Gothic Town (#141): Plague Doctor's House (#152) of batch 4; batch 5: Mad Scholar's Laboratory (#153), Stopped
Clock Tower (#154), Candle and Wax Works (#155). Shared parts of the set: kits::gothic, kits::gothic_trades (dnd-models).

`gothic_apothecary` - 2x2 squares, three prints:
    ground - plate with wet cobbles, fumigation brazier at the open 30 mm doorway, herb bed; consulting room with the beaked
             mask on its stand, coat rack, still, leeches, medicine jars and a solid stair.
    ward   - half-timbered, 3 mm out over the street and leaning: two sick beds behind curtains, the doctor's desk.
    roof   - sagging slates, crooked chimney; lifts off.
`gothic_laboratory` - 3x2 squares, two prints:
    base - stone hall with a tilting slab and its straps, switchboard of levers, dynamo, three specimen tanks, shelves of
           body parts, table of instruments; outside a coffin that was dug up tonight.
    roof - ridge along x; lightning coil and rod on a saddle, cable to the eave; lifts off.
`gothic_clock_tower` - 2x2 squares, four prints:
    base   - keeper's room with a solid stair; corner buttresses, graves, dead tree.
    clock  - four dials stopped at midnight, gear train, pendulum, ladder; a goblin that came to steal the hands dangles
             from the big hand of the front dial, watched by a raven.
    belfry - open bell chamber with a cracked bell and four gargoyles.
    spire  - bent slate spire with a raven for a weathervane; lifts off.
`gothic_wax_works` - 2x2 squares, two prints:
    base - half-timbered shop with a bow window display, two dipping racks, wax vat on a hearth, three wax figures (iron
           frame, blank body, lady with a candle); a vampire with an empty hand mirror poses for the chandler, who models
           his bust; beehives.
    roof - sagging slates, crooked chimney; lifts off.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def apothecary():
    return rustmodel.pieces("gothic_apothecary")


def laboratory():
    return rustmodel.pieces("gothic_laboratory")


def clock_tower():
    return rustmodel.pieces("gothic_clock_tower")


def wax_works():
    return rustmodel.pieces("gothic_wax_works")


apothecary.open_view = (("roof",), ("roof", "ward"))
laboratory.open_view = (("roof",),)
clock_tower.open_view = (("spire",), ("spire", "belfry"), ("spire", "belfry", "clock"))
wax_works.open_view = (("roof",),)


GOTHIC_INDUSTRY = {
    "gothic_apothecary": ("Plague Doctor's House", (2, 2), apothecary),
    "gothic_laboratory": ("Mad Scholar's Laboratory", (3, 2), laboratory),
    "gothic_clock_tower": ("Stopped Clock Tower", (2, 2), clock_tower),
    "gothic_wax_works": ("Candle and Wax Works", (2, 2), wax_works),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/gothic_industry.py",
#  "items": [
#   {"id": "village:gothic_apothecary", "name": "Plague Doctor's House", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "apothecary",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}},
#   {"id": "village:gothic_clock_tower", "name": "Stopped Clock Tower", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "clock_tower",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}},
#   {"id": "village:gothic_laboratory", "name": "Mad Scholar's Laboratory", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "laboratory",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}},
#   {"id": "village:gothic_wax_works", "name": "Candle and Wax Works", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "wax_works",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}}
#  ]}
# ///
