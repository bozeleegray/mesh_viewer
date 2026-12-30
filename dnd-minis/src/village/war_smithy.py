"""Goblinoid War Camp (#189), batch 4: smithy of the war camp. Modeled in Rust; the set kits are kits::war and
kits::war_yard (dnd-models).

`war_war_forge` - War Forge (#199, 3x2): open-fronted shed round a furnace shaped like a tusked head, with bellows, an anvil,
                  a quenching cask, blade molds and a crucible, coal, a heap of scrap and finished blades on a table, in a
                  cask and on the walls; a grindstone in front. The goblin smith stands on the anvil and holds a
                  cleaver out of reach of a young rust monster that begs for it (#2636). Pieces: `base`, and `roof`,
                  sheets of scrap iron with a smoke hole over the chimney.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def war_forge():
    return rustmodel.pieces("war_war_forge")


war_forge.open_view = (("roof",),)


WAR_SMITHY = {
    "war_war_forge": ("War Forge", (3, 2), war_forge),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/war_smithy.py",
#  "items": [
#   {"id": "village:war_war_forge", "name": "War Forge", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "war_forge",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}}
#  ]}
# ///
