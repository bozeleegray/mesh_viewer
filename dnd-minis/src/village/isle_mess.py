"""Island Fortress (#1540), batch 4: the kitchen of the garrison, on the set kits `kits::isle` and `kits::isle_life` in dnd-models/.

  isle_mess_hall   Mess Hall and Kitchen (#1552, 3x2): hall with two tables and five benches before a hearth of three arches with a
                   spit in each. Pans and the catch hang from rails on solid brackets. The slate roof with its smoke louver lifts
                   off. The soup, an octopus, stirs itself in the cook's hat.

Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def mess_hall():
    """Mess Hall and Kitchen (#1552), 3x2. Pieces: hall, roof."""
    return rustmodel.pieces("isle_mess_hall")


mess_hall.open_view = (("roof",),)
mess_hall.open_el = 60.0


ISLE_MESS = {
    "isle_mess_hall": ("Mess Hall and Kitchen", (3, 2), mess_hall),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/isle_mess.py",
#  "items": [
#   {"id": "village:isle_mess_hall", "name": "Mess Hall and Kitchen", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "mess_hall",
#    "tags": {
#     "environment": ["coast", "water"],
#     "set": ["island"]}}
#  ]}
# ///
