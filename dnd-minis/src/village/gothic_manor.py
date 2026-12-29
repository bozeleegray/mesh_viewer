"""Haunted Gothic Town (#141), batch 2: Vampire's Manor (#145), Ruined Castle Tower (#146).
Shared parts of the set: kits::gothic (dnd-models).

`gothic_vampire_manor` - 3x3 squares, four prints:
    crypt     - plate with railing, family graves and a dead tree; steep front stair between two gargoyles; burial vault with
                the lord asleep in his open coffin, coffins on ledges, skulls, and the stair up to the hall.
    hall      - the floor over the crypt with everything on it: pointed porch with gargoyles, great hall with a long table,
                portraits (some slashed), stair and gallery; library with hearth and bookcases. 30 mm doorways.
    roof      - sagging slates of the main block with iron cresting and a crooked chimney; lifts off first.
    roof_wing - roof of the library, its high side under the eave of the main roof; lifts off after the roof.
`gothic_castle_tower` - 2x2 squares, three prints:
    ground - plate with the fallen piece of wall and its rubble; round tower, 30 mm doorway, prison cell behind a grille,
             solid winding stair.
    first  - floor and wall of the alchemist's room: still, furnace, shelf, second winding stair; the wall is breached.
    top    - floor and broken wall open to the sky; the floor has broken off on one side, bats sleep under its edge.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def vampire_manor():
    return rustmodel.pieces("gothic_vampire_manor")


def castle_tower():
    return rustmodel.pieces("gothic_castle_tower")


vampire_manor.open_view = (("roof", "roof_wing"), ("roof", "roof_wing", "hall"))
castle_tower.open_view = (("top",), ("top", "first"))


GOTHIC_MANOR = {
    "gothic_vampire_manor": ("Vampire's Manor", (3, 3), vampire_manor),
    "gothic_castle_tower": ("Ruined Castle Tower", (2, 2), castle_tower),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/gothic_manor.py",
#  "items": [
#   {"id": "village:gothic_castle_tower", "name": "Ruined Castle Tower", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "castle_tower",
#    "tags": {
#     "environment": ["ruins", "shadowfell", "tomb"],
#     "set": ["gothic"]}},
#   {"id": "village:gothic_vampire_manor", "name": "Vampire's Manor", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "vampire_manor",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}}
#  ]}
# ///
