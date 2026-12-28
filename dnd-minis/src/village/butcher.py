"""Rustic Town Butcher's Shop (#153, set #146). Open-fronted shop with a fold-down shutter counter, an outside
rail of meat hooks (two hams and a dressed pig carcass) and a chopping block with a cleaver inside.
Builder returns {piece_name: Manifold} in assembled position and is registered in buildings.BUILDINGS."""
from detailkit import rustmodel


def butcher():
    """Half-timber butcher's shop on a fieldstone plinth under a steep, removable shingle roof. The street
    front is a wide shop opening whose lower shutter is let down on chains as the cutting counter;
    beside it an iron rail on braced brackets carries two hams and a dressed pig carcass on hooks.
    Inside are a log chopping block with a cleaver stuck in it, a back bench with a ham and chops,
    a salt barrel, a meat rail with a ham and sausages, a knife rack, an offal bucket and a crate. The door
    is in the east end wall. Two pieces: walls and roof."""
    return rustmodel.pieces("rustic_butcher")


butcher.open_view = (("roof",),)
butcher.open_el = 72.0


BUTCHER = {
    "rustic_butcher": ("Butcher's Shop", (2, 2), butcher),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/butcher.py",
#  "items": [
#   {"id": "village:rustic_butcher", "name": "Butcher's Shop", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_butcher.jpg", "function": "butcher",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
