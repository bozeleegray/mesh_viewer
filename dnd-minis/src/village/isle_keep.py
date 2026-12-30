"""Island Fortress (#1540), batch 2: keep, house and chapel, on the set kits `kits::isle` and `kits::isle_house` in dnd-models/.

  isle_keep             Sea Keep (#1544, 4x4): plinth cut from the living rock with a cellar in it, hall and solar on floors that
                        lift off, a deck with parapets, four corner turrets of which the rear left one rises over the rest, and a
                        door 13 mm over the court with a timber bridge stair that can be taken away. The arm of something in the
                        cellar well comes through the hatch and takes the roast from the table; the lord is in the tub upstairs.
  isle_castellan_house  Castellan's House (#1545, 3x2): chart room with a table model of the island, a bedchamber that lifts off
                        with an oriel to look out to sea, and a slate roof with dormers. A cat has sunk most of the fleet.
  isle_chapel           Storm Chapel (#1546, 2x3): buttressed walls with narrow lancets, an altar in the form of a ship's prow,
                        tablets of the drowned, and a roof with a storm bell that lifts off. The lectern is a pelican.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def keep():
    """Sea Keep (#1544), 4x4. Pieces: base, bridge, hall, solar, deck, spire."""
    return rustmodel.pieces("isle_keep")


def castellan_house():
    """Castellan's House (#1545), 3x2. Pieces: ground, upper, roof."""
    return rustmodel.pieces("isle_castellan_house")


def chapel():
    """Storm Chapel (#1546), 2x3. Pieces: chapel, roof."""
    return rustmodel.pieces("isle_chapel")


keep.open_view = (("solar", "deck", "spire", "bridge"), ("deck", "spire"), ("hall", "solar", "deck", "spire"))
keep.open_el = 60.0
castellan_house.open_view = (("upper", "roof"), ("roof",))
castellan_house.open_el = 60.0
chapel.open_view = (("roof",),)
chapel.open_el = 60.0


ISLE_KEEP = {
    "isle_keep": ("Sea Keep", (4, 4), keep),
    "isle_castellan_house": ("Castellan's House", (3, 2), castellan_house),
    "isle_chapel": ("Storm Chapel", (2, 3), chapel),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/isle_keep.py",
#  "items": [
#   {"id": "village:isle_castellan_house", "name": "Castellan's House", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "castellan_house",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}},
#   {"id": "village:isle_chapel", "name": "Storm Chapel", "kind": "building", "grid_w": 2, "grid_h": 3, "function": "chapel",
#    "tags": {
#     "environment": ["coast", "temple", "water"],
#     "set": ["island"]}},
#   {"id": "village:isle_keep", "name": "Sea Keep", "kind": "building", "grid_w": 4, "grid_h": 4, "function": "keep",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}}
#  ]}
# ///
