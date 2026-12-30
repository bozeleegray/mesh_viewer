"""Goblinoid War Camp (#189), batch 1: halls of the warchief, the orcs and the ogre. Modeled in Rust; the set kit is
kits::war (dnd-models).

`war_chief_hall`  - Warchief's Hall (#190, 3x3): scrap-timber hall with its gable to the front, a throne of weapons and
                    bones on a dais, a fire trench with a boar on the spit between two feast tables, grog, a plunder
                    chest, trophy poles and stakes at the door. Pieces: `base`, and `roof`, patched hides with tusks at the
                    ridge ends and the skull of a giant beast over the door. A kitchen goblin on the throne plays
                    the chief, a soup pot over its eyes; a wolf howls to its speech.
`war_orc_longhut` - Orc Longhut (#191, 3x2): clan hut with a door 36 mm high, three sleeping places, a weapon rack, a
                    hearth with a pot, and trophy poles at the door. Mice have taken it: an orc has fled onto its bed,
                    on tiptoe with its kilt pulled up, from a mouse with a bone for a club; a second one eats the ham,
                    a third keeps watch on a skull outside. Pieces: `base`, and `roof`, stitched hides with a smoke hole
                    and the clan's cat, which has fled to the ridge.
`war_ogre_den`    - Ogre's Den (#192, 2x2): boulder walls with a door 45 mm high between standing stones, a huge stew pot,
                    a bone heap, a bed of hides and a cage with a captive gnome,
                    whose friend stands on a chopping block and picks the lock with a bent bone. Pieces: `base`, and `roof`, lashed logs.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def chief_hall():
    """Warchief's Hall (3x3): a hall of scrap timber with a throne of weapons and bones, a fire trench with a boar on the spit,
    two feast tables, grog and plunder. The warchief is out, so a kitchen goblin sits on his throne and gives a speech, with a
    soup pot for a crown and a ladle for a scepter. The pot has slipped over its eyes; it does not see that only a wolf
    listens, and howls. FDM builds have fewer and thicker fingers. Pieces: base, roof (lifts off)."""
    return rustmodel.pieces("war_chief_hall")


def orc_longhut():
    return rustmodel.pieces("war_orc_longhut")


def ogre_den():
    return rustmodel.pieces("war_ogre_den")


for _f in (chief_hall, orc_longhut, ogre_den):
    _f.open_view = (("roof",),)


WAR_HALLS = {
    "war_chief_hall": ("Warchief's Hall", (3, 3), chief_hall),
    "war_orc_longhut": ("Orc Longhut", (3, 2), orc_longhut),
    "war_ogre_den": ("Ogre's Den", (2, 2), ogre_den),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/war_halls.py",
#  "items": [
#   {"id": "village:war_chief_hall", "name": "Warchief's Hall", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "chief_hall",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}},
#   {"id": "village:war_ogre_den", "name": "Ogre's Den", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "ogre_den",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}},
#   {"id": "village:war_orc_longhut", "name": "Orc Longhut", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "orc_longhut",
#    "tags": {
#     "environment": ["hills"],
#     "set": ["warcamp"]}}
#  ]}
# ///
