"""Forest Treetop Village (#314): Moonwell Shrine (#320, `forest_moonwell`, 2x2).

A sacred pool in a forest glade. A moss plate carries a round pool ringed by fitted rim stones; its
water is a flat slab textured with ripple rings spreading from a drop and a faint wind chop, with the
moon's reflection as a shallow crescent and a few floating leaves. Two living boughs grow from
buttress-rooted feet in the four corners and arch diagonally over the pool, crossing in a lashed knot
from which a crescent-moon charm hangs on a cord; a vine winds round each bough and leaf sprays crowd
the upper curves. Five carved standing stones ring the pool (back, sides and two smaller ones
flanking the open front), each with a crescent and a ring of dots cut into its inward face. A
stepping-stone path runs in from the front edge to a kneeling stone; an offering bowl with fruit
stands by the back stone; toadstools, moss tufts and (resin) leaf litter dress the plate.

Detail pass (#2423): a badger on the rim rakes the moon's reflection out of the water, because he takes it
for a cheese, and a mouse with a napkin round its neck holds out the bread. Across the pool a young wolf
howls at the moon charm; the owl on the back stone presses its wings over its ears. The three at the pool
have flat slabs on the rim stones. FDM leaves out the engraved lines (badger's mouth, wolf's eyes), the
hollows of the ears and the feather pattern.

One printed piece (solid scenery: figures stand on the plate and the rim stones). Leaf thickness and
the moss and toadstool forms follow forest_small.py (#331, #317, #322). Units mm, Z up, front = -Y."""
from detailkit import rustmodel


# ------------------------------------------------------------------ Moonwell Shrine (#320)
def forest_moonwell():
    """Moonwell Shrine (2x2). Pieces: base (one print; solid scenery)."""
    return rustmodel.pieces("forest_moonwell")


FOREST_MOONWELL = {
    "forest_moonwell": ("Moonwell Shrine", (2, 2), forest_moonwell),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/forest_moonwell.py",
#  "items": [
#   {"id": "village:forest_moonwell", "name": "Moonwell Shrine", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "forest_moonwell",
#    "tags": {
#     "environment": ["forest", "temple"],
#     "set": ["forest"]}}
#  ]}
# ///
