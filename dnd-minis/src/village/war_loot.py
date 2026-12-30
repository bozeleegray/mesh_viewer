"""Goblinoid War Camp (#189), batch 7: the plunder. Modeled in Rust on the set kit kits::war (dnd-models).

`war_loot_store` - Plunder Store (#210, 2x2): a hut of scrap timber whose right wall is a robbed wagon, tipped on its
                   side, with the axles and wheels outside and its side board as a shelf inside. Under the roof lie
                   chests, casks, sacks, a crate, coins and a crown round a stolen statue on its sledge, which wears a
                   pot as a hat. The big chest is a mimic with a goblin stuck in it, a small mimic sits on the
                   crate. At the front a guard post under a lean-to beside a locked scrap door; the guard
                   covers its ears.
                   Pieces: `base`; `door`, a scrap door with chain and padlock, which stands in the doorway on two pegs
                   and can be taken out; `roof`, a gable of stitched hides.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def loot_store():
    """Plunder Store (2x2): a hut of scrap timber whose right wall is a robbed wagon, tipped on its side. Inside lie chests,
    casks, sacks, coins and a crown round a stolen statue with a pot as a hat. One of the chests is a mimic: a goblin that
    wanted more coins is stuck in it up to the hips and kicks, the mimic's tongue round its shin. A small mimic on the crate
    licks its lips. Outside, beside the locked door, the guard sits under a lean-to and covers its ears. FDM builds have
    thicker teeth, tongues and ears.
    Pieces: base, door (stands on two pegs, can be taken out), roof (lifts off)."""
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
