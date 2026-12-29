"""Goblinoid War Camp (#189), batch 5: the arena. Modeled in Rust; the set kit is kits::war (dnd-models).

`war_fighting_pit` - Fighting Pit (#203, 3x3): a round pit 51 mm across in a bank lined with logs, with a rim of spikes,
                     ledges and benches for the crowd, a way in under a beast's skull, a cell for the beast and the chief's
                     box with a throne. Pieces: `base`, and `gate`, a grate that slides up and out of its slot.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def fighting_pit():
    return rustmodel.pieces("war_fighting_pit")


fighting_pit.open_view = (("gate",),)


WAR_ARENA = {
    "war_fighting_pit": ("Fighting Pit", (3, 3), fighting_pit),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/war_arena.py",
#  "items": [
#   {"id": "village:war_fighting_pit", "name": "Fighting Pit", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "fighting_pit",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}}
#  ]}
# ///
