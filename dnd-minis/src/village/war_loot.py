"""Goblinoid War Camp (#189), batch 7: the plunder. Modeled in Rust on the set kit kits::war (dnd-models).

`war_loot_store` - Plunder Store (#210, 2x2): a hut of scrap timber whose right wall is a robbed wagon, tipped on its
                   side, with the axles and wheels outside and its side board as a shelf inside. Under the roof lie
                   chests, casks, sacks, a crate, coins and a crown round a stolen statue on its sledge, which wears a
                   pot as a hat. At the front a guard post under a lean-to beside a locked scrap door.
                   Pieces: `base`; `door`, a scrap door with chain and padlock, which stands in the doorway on two pegs
                   and can be taken out; `roof`, a gable of stitched hides.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def loot_store():
    return rustmodel.pieces("war_loot_store")


loot_store.open_view = (("roof",), ("roof", "door"))


WAR_LOOT = {
    "war_loot_store": ("Plunder Store", (2, 2), loot_store),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/war_loot.py",
#  "items": [
#   {"id": "village:war_loot_store", "name": "Plunder Store", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "loot_store",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}}
#  ]}
# ///
