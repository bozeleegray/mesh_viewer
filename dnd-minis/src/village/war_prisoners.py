"""Goblinoid War Camp (#189), batch 5: captives. Modeled in Rust (dnd-models), on the set kit kits::war.

`war_prison_cages` - Prisoner Cages (#202, 2x1): a row of three pole cages, the left one with its door open, the middle one
                     under a hide with a captive in it, the right one with a skeleton; a round cage on a chain from the arm
                     of a gibbet; the jailer's stool, whip and keys. The goblin jailer has its head stuck between
                     the bars of the middle cage; the captive holds his soup out of its reach and has it by
                     the nose (#2652). One piece: `base`.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def prison_cages():
    return rustmodel.pieces("war_prison_cages")


WAR_PRISONERS = {
    "war_prison_cages": ("Prisoner Cages", (2, 1), prison_cages),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/war_prisoners.py",
#  "items": [
#   {"id": "village:war_prison_cages", "name": "Prisoner Cages", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "prison_cages",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}}
#  ]}
# ///
