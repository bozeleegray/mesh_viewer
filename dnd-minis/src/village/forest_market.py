"""Forest Treetop Village (#314): Lantern Market Platform (#329, `forest_lantern_market`, 3x2).

A wide market deck raised on five living-wood posts. Base: moss plate, five barked posts with buttress
roots and locating pins on their tops, a rope ladder from the plate to a cross bar lashed between the two
front posts, and under-deck clutter (two plank-grooved crates, a tied sack, a coil of rope, toadstools and
three field stones). Deck: separate print, plank deck with a living-wood branch rail on the back and both
sides (posts with gnarled knots, a gap left at each side connector), two connector pin pairs per
side edge (sockets for the Sky Bridge, each ringed by a raised leaf-ring marker), and three stalls along
the back. Every stall has a plank-grooved counter, four corner poles with locating pins, a front cross
bar hung with two lanterns, and goods: fruit and vegetables in crates with gourds and a hanging bunch of
herbs (left), five revolved jars and a handled jug (centre), rolled cloth bolts, a folded cloth pile and a
pelt draped over the counter front (right). Two crooked lantern poles at the front corners carry hanging
lanterns on curved arms and a sagging string of five small lanterns between them. Awnings: three separate
prints, one per stall, each a gable prism with 45-degree slopes, four pin sockets in its flat underside to
seat on the stall poles, four staggered rows of overlapping leaf shingles on each slope and a lashed
ridge pole.

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


# ------------------------------------------------------------------ Lantern Market Platform (#329)
def forest_lantern_market():
    """Lantern Market Platform (3x2). Pieces: base, deck, awning_l, awning_c, awning_r."""
    return rustmodel.pieces("forest_lantern_market")


forest_lantern_market.open_view = (("awning_l", "awning_c", "awning_r"), ("awning_l", "awning_c", "awning_r", "deck"))

FOREST_MARKET = {
    "forest_lantern_market": ("Lantern Market Platform", (3, 2), forest_lantern_market),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/forest_market.py",
#  "items": [
#   {"id": "village:forest_lantern_market", "name": "Lantern Market Platform", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/forest_lantern_market.jpg", "function": "forest_lantern_market",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}}
#  ]}
# ///
