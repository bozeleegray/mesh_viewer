"""Royal Capital (#209): City Barracks (`capital_barracks`, #220).

A garrison barracks with its drill yard, 3x2 squares, two prints:

    barracks - flagstone plate (76.2 x 50.8 mm). On the left, a dressed-ashlar barracks block
               (48 x 40 mm, 38 mm high) with an arched, iron-bound entrance (plank leaf standing
               open), a wall-mounted weapon rack of spears and round shields left of the door, a
               free-standing sword rack on the apron in front of the open leaf, and a crested banner
               over the rack. Barred windows on the back and sides; a side doorway opens onto the
               yard. Inside, the bunk room: three two-tier bunks along the back wall (mattresses,
               pillows, folded blankets, the upper berths carried on 45-degree back boards), a
               footlocker before each bunk, a stone hearth with a mantel on the left wall, and a
               mess table between two benches.
               On the right, the drill yard: a sanded yard behind an L-shaped run of dressed-stone
               drill-yard wall (back and right, chamfered coping, a capped gate pier at the open
               end), a straw practice dummy on a post with raised arms, a plain pell post, and an
               archery butt with target rings on a raking back leg.
    roof     - removable 40-degree slate gable roof with stone gables and a chimney over the hearth,
               on the kit's locating lip.

Frame: front = -Y, z up; everything inside 76.2 x 50.8 mm.
"""
from detailkit import rustmodel


# ------------------------------------------------------------------ assembly
def barracks():
    return rustmodel.pieces("capital_barracks")


barracks.open_view = (("roof",),)
barracks.open_el = 62.0

CAPITAL_BARRACKS = {
    "capital_barracks": ("City Barracks", (3, 2), barracks),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_barracks.py",
#  "items": [
#   {"id": "village:capital_barracks", "name": "City Barracks", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_barracks.jpg", "function": "barracks",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
