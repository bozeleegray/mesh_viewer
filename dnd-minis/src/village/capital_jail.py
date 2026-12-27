"""Royal Capital (#209): City Jail (`capital_jail`, #228).

A stone gaol, 2x2 squares, two prints:

    jail  - flagstone plate with a cobbled apron in front; dressed-stone walls (46 x 38 mm, 34 mm
            high) with an arched, iron-bound entrance (strapped and studded plank leaf standing open,
            the royal crest on a plaque over the arch, a lantern on a bracket),
            barred windows (three bars and a cross bar in a stone frame) to the guard room and to
            both cells. Inside: a guard room along the front with a desk, a stool, a key ring on a
            wall hook and a bench; two cells along the back behind an iron grille, split by a stone
            wall, each with a barred door (the left one standing open into the guard room, the right
            one shut with a lock box), a straw pallet, a bucket and wall shackles.
    roof  - removable slate gable roof with stone gables on a locating lip.

Frame: front = -Y, z up; everything inside 50.8 x 50.8 mm.
"""
from detailkit import rustmodel


def jail():
    return rustmodel.pieces("capital_jail")


jail.open_view = (("roof",),)
jail.open_el = 72.0                     # #1036: steeper, so the cells read

CAPITAL_JAIL = {
    "capital_jail": ("City Jail", (2, 2), jail),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_jail.py",
#  "items": [
#   {"id": "village:capital_jail", "name": "City Jail", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_jail.jpg", "function": "jail",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
