"""Rustic Town Wayside Chapel (#157, `rustic_chapel`, 2x3).

A small half-timber chapel on a fieldstone plinth, set at the back of a packed-earth churchyard
pad, with its gable end to the path. A covered lychgate stands at the path entrance, flanked by a
low fieldstone churchyard wall, and a flagstone path runs from the gate to a stone step at the
door. The door is a pointed (Gothic) arch with a timber frame; its two plank leaves are swung back
flat against the wall, each cut to its half of the arch. A lancet window with a mullion lights
each side wall. Two headstones stand in the yard.

Inside: flagstone floor, four rows of pews either side of a centre aisle (each pew a seat on a
45-degree wedge off a full-height back board, so it prints without supports), a raised chancel
step, an altar with a frontal cloth and two candlesticks, and a lectern with a 45-degree desk.

Two pieces: `walls` (pad, chapel, lychgate, wall, path, headstones) and a removable 50-degree
wooden-shingle `roof` with a plank gable, a round window in the front gable, a bellcote with a
bell on the front end of the ridge and a cross finial on the back end.
"""
from detailkit import rustmodel


def chapel():
    return rustmodel.pieces("rustic_chapel")


CHAPEL = {"rustic_chapel": ("Wayside Chapel", (2, 3), chapel)}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/chapel.py",
#  "items": [
#   {"id": "village:rustic_chapel", "name": "Wayside Chapel", "kind": "building", "grid_w": 2, "grid_h": 3, "preview": "dnd-minis/previews/village/rustic_chapel.jpg", "function": "chapel",
#    "tags": {
#     "environment": ["temple", "urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
