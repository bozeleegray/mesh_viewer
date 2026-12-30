"""Goblinoid War Camp (#189), batch 2: homes of the goblins and their mounts. Modeled in Rust on the set kit kits::war; the
parts of this batch are in kits::war_goblin (dnd-models). The doors are made for Small figures: 20 to 22 mm high.

`war_goblin_hovel`  - Goblin Hovel Cluster (#193, 2x2): three scrap huts round an alley, under stitched hides, an
                      overturned boat, and a lean-to of planks and iron; a bridge of ropes and planks between two of the
                      roofs, two heaps of junk and rats on a spit. A goblin captain rows the boat, its mate is seasick on
                      the bridge. Pieces: `base`, and `roof`, the hides of the back hut.
`war_goblin_warren` - Goblin Warren Entrance (#194, 3x2): earth mound with two timbered tunnel mouths and a bolt-hole with
                      a lid; in the den three beds, a coin heap, a chest and a fire; an alarm of pots and bones on a line.
                      Pieces: `base`, and `top`, the upper part of the mound with a dead tree and a chimney, a giant
                      mole that has come up there with a present, and a goblin that has fled up the tree.
`war_wolf_pens`     - Wolf and Worg Pens (#195, 3x2): three pens with spiked gates, with a wolf at rest and one that
                      howls, a rail with three goblin saddles, a feeding post and gnawed bones. A goblin and a wolf pup
                      pull at the same bone, another pup sleeps on the sleeping wolf. Pieces: `base`, and `roof`, a
                      lean-to of planks and scrap iron.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def goblin_hovel():
    """Goblin Hovel Cluster (2x2): three scrap huts round an alley, one under an overturned boat, one under a lean-to, with a
    rope bridge between their roofs. A goblin in a captain's hat sits astride the keel of the boat, looks for land through a
    spyglass and rows in the air, with a crow as its figurehead. Its mate hangs over the rail of the bridge, seasick, and the
    anchor lies in the mud. FDM builds have a thicker oar, ropes and spyglass.
    Pieces: base, roof (the hides of the back hut, lifts off)."""
    return rustmodel.pieces("war_goblin_hovel")


def goblin_warren():
    """Goblin Warren Entrance (3x2): an earth mound with two timbered tunnel mouths and a bolt-hole, and in it a den with beds,
    loot and a fire. There is a new neighbor: a giant mole with spectacles has come up through the top of the mound and holds
    out a present, an earthworm with a bow. The goblin on watch has fled up the dead tree and hugs a splinter. FDM builds have
    fewer and thicker claws. Pieces: base, top (lifts off)."""
    return rustmodel.pieces("war_goblin_warren")


def wolf_pens():
    return rustmodel.pieces("war_wolf_pens")


goblin_hovel.open_view = wolf_pens.open_view = (("roof",),)
goblin_warren.open_view = (("top",),)


WAR_GOBLINS = {
    "war_goblin_hovel": ("Goblin Hovel Cluster", (2, 2), goblin_hovel),
    "war_goblin_warren": ("Goblin Warren Entrance", (3, 2), goblin_warren),
    "war_wolf_pens": ("Wolf and Worg Pens", (3, 2), wolf_pens),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/war_goblins.py",
#  "items": [
#   {"id": "village:war_goblin_hovel", "name": "Goblin Hovel Cluster", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "goblin_hovel",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}},
#   {"id": "village:war_goblin_warren", "name": "Goblin Warren Entrance", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "goblin_warren",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}},
#   {"id": "village:war_wolf_pens", "name": "Wolf and Worg Pens", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "wolf_pens",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}}
#  ]}
# ///
