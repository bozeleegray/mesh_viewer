"""Goblinoid War Camp (#189), batch 3: the hobgoblins' part of the camp. Modeled in Rust; the set kit is kits::war
(dnd-models).

`war_command_tent` - Hobgoblin Command Tent (#196, 2x2): square tent of canvas in even pleats on posts with iron bands,
                     a door 20 mm wide with its flaps tied back, guy ropes, pegs in line, banners and shields. Inside a map
                     table with markers, a folding stool, an armor stand, a banner rack, a camp bed, a strongbox and a
                     brazier. Pieces: `base`, and `roof`, a pyramid of canvas with a dagged valance and a pennant.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def command_tent():
    return rustmodel.pieces("war_command_tent")


command_tent.open_view = (("roof",),)


WAR_DISCIPLINE = {
    "war_command_tent": ("Hobgoblin Command Tent", (2, 2), command_tent),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/war_discipline.py",
#  "items": [
#   {"id": "village:war_command_tent", "name": "Hobgoblin Command Tent", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "command_tent",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}}
#  ]}
# ///
