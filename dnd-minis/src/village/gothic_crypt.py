"""Haunted Gothic Town (#141), batch 3: Crypt and Catacomb (`gothic_crypt`, #148), 2x2 squares, four prints:

    vault - a block cut out of the ground, 34 mm tall, open at the top: beds of earth, stones, roots, a skull and the end of
            a coffin on its four sides. Inside gabled burial niches with skeletons and heaped skulls in the left wall, six
            pointed niches with skulls, long bones and urns in the back wall, sealed graves in the front wall, a broken
            coffin on the floor, and the stair along the right wall. Four pins on top, one out of line.
    tomb  - the mausoleum on its churchyard: portico of four fluted columns under a pointed arcade, 11 x 30 mm doorway with an
            iron gate, one leaf pushed in; burial chamber with the sarcophagus, urns on shelves, grave tablets and the
            railed way down. Buttresses, dead ivy, a boarded window. Stands on the vault, or on the table without it: the
            doorway is then at table level.
    lid   - lid of the sarcophagus with the figure of a knight, pushed askew over the skeleton; loose.
    roof  - sagging slates with gaps, stone gables, a cross on the front gable; lifts off.

Frame: front = -Y, z up. Units mm."""
from detailkit import rustmodel


def crypt():
    return rustmodel.pieces("gothic_crypt")


crypt.open_view = (("roof",), ("roof", "lid"), ("roof", "lid", "tomb"))

GOTHIC_CRYPT = {
    "gothic_crypt": ("Crypt and Catacomb", (2, 2), crypt),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/gothic_crypt.py",
#  "items": [
#   {"id": "village:gothic_crypt", "name": "Crypt and Catacomb", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "crypt",
#    "tags": {
#     "environment": ["shadowfell", "tomb"],
#     "set": ["gothic"]}}
#  ]}
# ///
