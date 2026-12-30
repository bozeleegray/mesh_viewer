"""Goblinoid War Camp (#189), batch 6: shrine and shaman. Modeled in Rust on kits::war and kits::war_ritual (dnd-models).

`war_war_shrine` - War-God's Shrine (#204, 2x2, one piece): an idol of plate armor and bones with a beast's skull for a head
                   and a crown of blades, an altar with a blood channel, a ring of captured banners and weapons, and two
                   braziers made from skulls.
`war_shaman_hut` - Bone Shaman's Hut (#205, 2x2): a round hut of hides over ribs, with a cauldron, shelves of potion gourds,
                   charms, hanging skulls, and a ritual circle painted at the door, in which a ram stands instead of a
                   demon. Pieces: `base`, and `roof`, hides on ribs that cross over a smoke hole.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def war_shrine():
    """War-God's Shrine (2x2): an idol of plate armor and bones with a beast's skull for a head and a crown of blades, an
    altar with a blood channel, and a ring of captured banners and weapons. Today the god speaks. The voice is a goblin on a
    cask behind the idol, who shouts through a horn past its hip and lives on the offerings: a hen's leg in its belt, a
    cheese with a slice gone at the foot of the cask. A believer on its knees holds up the next roast hen in awe. A goblin
    child on the other side of the altar has seen everything and points. A 25 mm base has room between the braziers. FDM
    builds have thicker fingers, ears and rings. One piece."""
    return rustmodel.pieces("war_war_shrine")


def shaman_hut():
    """Bone Shaman's Hut (2x2): a round hut of stitched hides over the ribs of a giant beast, its door between two crossed
    tusks. The shaman wanted to call up a horned demon. What stands in the ritual circle has horns, but it is a ram, and it
    eats one of the candles. The shaman kneels before it with its arms thrown up; the apprentice looks for the mistake in a
    spellbook that it holds upside down. The demon did come: with the roof off, an imp sits on the drum beside the cauldron
    and eats the stew. FDM builds have thicker fingers, horns and wings. Pieces: base, roof (lifts off)."""
    return rustmodel.pieces("war_shaman_hut")


shaman_hut.open_view = (("roof",),)


WAR_RITUAL = {
    "war_war_shrine": ("War-God's Shrine", (2, 2), war_shrine),
    "war_shaman_hut": ("Bone Shaman's Hut", (2, 2), shaman_hut),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/war_ritual.py",
#  "items": [
#   {"id": "village:war_shaman_hut", "name": "Bone Shaman's Hut", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "shaman_hut",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}},
#   {"id": "village:war_war_shrine", "name": "War-God's Shrine", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "war_shrine",
#    "tags": {
#     "environment": ["hills", "temple"],
#     "set": ["warcamp"]}}
#  ]}
# ///
