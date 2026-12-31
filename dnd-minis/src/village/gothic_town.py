"""Haunted Gothic Town (#141), batch 4: Gallows Square (#150), Black Raven Inn (#151). Shared parts of the set: kits::gothic,
kits::gothic_props (dnd-models).

`gothic_gallows_square` - 2x2 squares, one print:
    square - wet cobbles; boarded scaffold 14 mm high with a trapdoor under the noose, lever, seven steps and handrails; iron
             cage on a gibbet, pillory, post with proclamations, coffin, rain butt, basket of apples, two ravens.
             Detail pass (#2802): the hangman is locked in his own pillory; the goblin he meant to put there stands before
             him on a crate in his hood, holds the key out of reach and eats an apple. A note is pinned to his back.
`gothic_tavern` - 3x2 squares, three prints:
    ground - taproom: L-shaped bar with casks, hearth, three tables, stair. The front door is shut and barred, with claw marks
             outside; the yard door at the right is open, 11 x 30 mm. Garlic at the windows, raven sign, lantern.
    upper  - 2.5 mm out over the street: landing, two guest rooms with garlic, beds and chests.
    roof   - sagging slates with gaps, crooked chimney, gable over the street, two ravens; lifts off.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def gallows_square():
    return rustmodel.pieces("gothic_gallows_square")


def tavern():
    return rustmodel.pieces("gothic_tavern")


tavern.open_view = (("roof",), ("roof", "upper"))


GOTHIC_TOWN = {
    "gothic_gallows_square": ("Gallows Square", (2, 2), gallows_square),
    "gothic_tavern": ("Black Raven Inn", (3, 2), tavern),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/gothic_town.py",
#  "items": [
#   {"id": "village:gothic_gallows_square", "name": "Gallows Square", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "gallows_square",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}},
#   {"id": "village:gothic_tavern", "name": "Black Raven Inn", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "tavern",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}}
#  ]}
# ///
