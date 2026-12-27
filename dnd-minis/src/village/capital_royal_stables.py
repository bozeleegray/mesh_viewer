"""Royal Capital (#209): Royal Stables (`capital_royal_stables`, #227).

The palace stables and carriage house, 3x2 squares (76.2 x 50.8 mm), two prints:

    stables - flagstone plate with a cobbled apron and a dressed-ashlar stable block (72 x 38 mm,
              34 mm to the wall top, quoins). On the right, arched carriage doors (16 x 30 mm, both
              plank leaves standing open) on a carriage bay holding a closed coach: a panelled body
              on a rounded belly with glazed-window recesses, a door panel and a roof rail, a
              raised driver's box with a footboard, coach lamps, four spoked wheels on axles and a
              draught pole resting on the floor. On the left, the stalls along the back wall: three
              loose boxes behind half-height plank partitions with round-topped posts, each with a
              manger on a 45-degree cove and a heap of hay, a saddle on a wall rack and feed sacks.
              A stable door and two barred windows on the left half of the front, windows on the
              sides and back. Outside on the apron: a stone water trough and a hitching post with
              a ring.
    roof    - removable 45-degree slate gable roof with stone gables and, astride the ridge, a
              louvred cupola under a lead pyramid cap carrying a weathervane (an arrow over the
              four compass arms on a ball).

Frame: front = -Y, z up; everything inside 76.2 x 50.8 mm.
"""
from detailkit import rustmodel


def royal_stables():
    return rustmodel.pieces("capital_royal_stables")


royal_stables.open_view = (("roof",),)
royal_stables.open_el = 60.0

CAPITAL_ROYAL_STABLES = {
    "capital_royal_stables": ("Royal Stables", (3, 2), royal_stables),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_royal_stables.py",
#  "items": [
#   {"id": "village:capital_royal_stables", "name": "Royal Stables", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_royal_stables.jpg", "function": "royal_stables",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
