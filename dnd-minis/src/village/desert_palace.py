"""Desert Oasis Town (#272): Governor's Palace (`desert_palace`, #289).

The governor's palace behind its garden, 4x3 squares (101.6 x 76.2 mm), two prints:

    base - sand plate. At the back, the audience hall: a rounded mud-brick shell (38 x 26 mm, 36 mm,
           coursed) with a 12 x 31 mm pointed doorway in a raised plaster frame, pointed lattice
           windows in the side walls, palm-trunk beam ends under the roof line and the lid's locating
           lip on the wall top. Inside: a dais with two steps, the governor's high-backed seat with a
           cushion under a pointed canopy back, two braziers on the dais, rugs and floor cushions for
           petitioners. Either side of the hall a round tower with coursed walls, a balcony on a
           45-degree corbel with a turned-post railing, a pointed door onto it, a crenellated top and
           a small dome. In front, the arcaded garden: a pointed arcade along each side and across
           the front, its middle bay a tall gateway; an eight-pointed star fountain with rippled
           water, a pedestal bowl and a jet, four water channels running out from it along the axes,
           a date palm in each quarter bed with low shrubs, and a flagstone terrace before the hall.
    roof - the removable audience-hall roof: a flat walkable lid with parapet, rain spouts and the
           groove that seats on the wall-top lip, carrying the great dome on a drum with blind niches
           and a finial (hollowed from below by a 45-degree cavity).

Detail pass (#52, Personal#614): a pishtaq frame round the hall doorway rising above the roof line,
with a recessed inscription band; battered tower bases; lattice screens in the balcony doors; wall
rugs and lamps in the hall.

Detail pass 2 (#52): the side arcades become covered walks (a second arcade on the garden side under a flat roof coved at
45 degrees); the gateway gains corner colonettes, an inscription band, spandrel rosettes and a merloned crest; the great
dome is ribbed; diamond tile bands on the towers and round the hall; three blind lattice arches in the hall's bare back
wall; a star-and-cross tiled hall floor; the channels end in round pools and coped ends; kerbed beds with flowering
bushes in place of plain balls; behind the towers a servants' yard with jars, a mat of drying dates and a resting camel.
The towers stay solid: their upper room would be 7 mm wide, too small for any figure's base.

Frame: front = -Y, z up; everything inside 101.6 x 76.2 mm.
"""
from detailkit import rustmodel


def palace():
    return rustmodel.pieces("desert_palace")


palace.open_view = (("roof",),)
palace.open_el = 60.0

DESERT_PALACE = {
    "desert_palace": ("Governor's Palace", (4, 3), palace),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_palace.py",
#  "items": [
#   {"id": "village:desert_palace", "name": "Governor's Palace", "kind": "building", "grid_w": 4, "grid_h": 3, "preview": "dnd-minis/previews/village/desert_palace.jpg", "function": "palace",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}}
#  ]}
# ///
