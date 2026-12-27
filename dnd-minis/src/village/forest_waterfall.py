"""Forest Treetop Village (#314): Waterfall Bathhouse (`forest_waterfall_bath`, #327).

An open-air bath under a waterfall, 2x2 squares (50.8 x 50.8 mm), two prints:

    bath - moss plate. Along the back a cliff of bedded, jointed rock blocks, textured on all four sides, with
           moss cushions, ferns, and leafy vines and roots hanging down it. A stream wells up behind its crest and
           drops in two steps on the right: from the lip to a ledge basin, round a boulder, and on into the
           pool, with foam at both plunges and rings spreading over the water inside a rim of rounded
           stones. Two drifts of steam rise from the pool. At the front left stands the changing
           pavilion: four living-wood posts with locating pins, a plank floor that runs on behind it as the
           bathing deck, a 12 mm doorway with a curtain drawn aside, a woven bamboo panel beside the door,
           a bench with folded towels, and a low bamboo screen with a towel over it on the pool side; on the
           deck a stool, a bucket and a ladle. A tall plank screen closes the left side; the front and the right
           side of the pool have only a low woven bamboo fence, so the fall is seen from the table edge.
    roof - the removable pavilion roof: a 45-degree hip roof clad in overlapping leaf-shaped shingles
           with raised midribs, rolls along the hips and the ridge, acorn finials and a fascia band. The
           sockets for the post pins are inside the roof's own thickness.

Second detail pass (#51): new layout with the pavilion to one side and the fall in view, the cliff and the water
modelled as signed-distance fields instead of hulled ellipsoids.

Frame: front = -Y, z up; everything inside 50.8 x 50.8 mm.
"""
from detailkit import rustmodel


def waterfall_bath():
    return rustmodel.pieces("forest_waterfall_bath")


waterfall_bath.open_view = (("roof",),)
waterfall_bath.open_el = 52.0

FOREST_WATERFALL = {
    "forest_waterfall_bath": ("Waterfall Bathhouse", (2, 2), waterfall_bath),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/forest_waterfall.py",
#  "items": [
#   {"id": "village:forest_waterfall_bath", "name": "Waterfall Bathhouse", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/forest_waterfall_bath.jpg", "function": "waterfall_bath",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}}
#  ]}
# ///
