"""Haunted Gothic Town (#141), batch 7: Fortune Teller's Wagon (#159), Hanging Tree (#160), Blighted Farm (#161).
Shared parts: kits::gothic, kits::gothic_outskirts (dnd-models).

`gothic_hermit_hut` - 2x1 squares, two prints:
    base - tall wagon on spoked wheels, an eye and a moon on each side, door 30 mm high; card table with a crystal ball, two
           stools, bunk, shelf with jars; steps let down on chains, lantern, campfire, tethering post. The donkey from that
           post sits on the front stool and tells fortunes out of the door, in the seer's headscarf, earrings and shawl: its hoof
           lies on the palm of a goblin, whose card it eats and who holds a carrot as the fee. The seer sleeps in her bunk, a
           mask with a third eye over the other two (detail pass, #2794).
    roof - bow roof with hoops, a patch, a stovepipe and a crow; two rails inside the walls hold it; lifts off.
`gothic_hanging_tree` - 1x1, one piece, 75 mm high: twisted dead tree with a face in its trunk, an iron cage on a chain, crows,
    a small grave at the roots with a hand coming out of it. A vampire sleeps upside down on the limb opposite the cage, in a
    sleeping mask and a nightcap, between a bat that hangs and one that sits upright; his shoes and his top hat, with a rat in
    it, stand below.
`gothic_scarecrow_farm` - 3x2 squares, two prints:
    base - half-timbered farmhouse with one furnished room and a 30 mm doorway; five rows of withered corn, rotten pumpkins,
           scarecrow with a crow on its arm; cart that has lost a wheel; empty pen with a broken rail.
    roof - sagging slates with gaps and boards nailed over the holes, crooked chimney; lifts off.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def hermit_hut():
    return rustmodel.pieces("gothic_hermit_hut")


def hanging_tree():
    return rustmodel.pieces("gothic_hanging_tree")


def scarecrow_farm():
    return rustmodel.pieces("gothic_scarecrow_farm")


hermit_hut.open_view = (("roof",),)
scarecrow_farm.open_view = (("roof",),)


GOTHIC_OUTSKIRTS = {
    "gothic_hermit_hut": ("Fortune Teller's Wagon", (2, 1), hermit_hut),
    "gothic_hanging_tree": ("Hanging Tree", (1, 1), hanging_tree),
    "gothic_scarecrow_farm": ("Blighted Farm", (3, 2), scarecrow_farm),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/gothic_outskirts.py",
#  "items": [
#   {"id": "village:gothic_hanging_tree", "name": "Hanging Tree", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "hanging_tree",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}},
#   {"id": "village:gothic_hermit_hut", "name": "Fortune Teller's Wagon", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "hermit_hut",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}},
#   {"id": "village:gothic_scarecrow_farm", "name": "Blighted Farm", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "scarecrow_farm",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}}
#  ]}
# ///
