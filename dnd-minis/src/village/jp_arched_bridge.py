"""Japan-Inspired Village (#230): Arched Bridge (#244, `jp_arched_bridge`, 3x1).

A high arched timber footbridge over a stream: the plank deck rises 9 mm over a 58 mm span with raised cleats
across it for footing, carried on two curved stringers and two timber pile bents standing in the water.
Railings on both sides, dressed-stone abutments at both ends. One piece. Original design; not a copy of a
specific bridge.
Detail pass (#23): stone steps climb between cheek walls at both ends (the deck used to end in a blank 5 mm
wall); three-rail balustrades with onion-bulb caps on ringed sleeves, iron post shoes and handrail sleeves;
joist ends, strapped stringers and battered, cross-braced piles with wedged ties under lidded cap beams; the
stream is one flowing surface that heaps up against the piles, with a heron on a boulder, koi, lily pads,
water iris and rocks.
"""
from detailkit import rustmodel


def jp_arched_bridge():
    return rustmodel.pieces("jp_arched_bridge")


JP_ARCHED_BRIDGE = {
    "jp_arched_bridge": ("Arched Bridge", (3, 1), jp_arched_bridge),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_arched_bridge.py",
#  "items": [
#   {"id": "village:jp_arched_bridge", "name": "Arched Bridge", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/jp_arched_bridge.jpg", "function": "jp_arched_bridge",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
