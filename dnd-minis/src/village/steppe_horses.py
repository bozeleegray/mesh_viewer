"""Steppe Nomad Camp (#162), batch 3: the horse lines, the round corral and the saddler's open-sided
tent, built on the set kit (dnd-models/src/kits/steppe_camp.rs).

  steppe_horse_lines  Horse Lines (#168, 3x1): a high rope line on four posts (forked middle posts,
                      knobbed end posts with guy ropes to pegs); three standings marked by trampled
                      earth with hoof prints, a lead rope with a halter ring and a hanging board with
                      a horse relief each, divided by bail poles on stakes; behind the line a hay
                      heap at each standing, two big hay heaps, a log water trough with a bucket and
                      a saddle rack with three saddles. A boy brushes his hobby horse, which he has tied to
                      the line, a foal sniffs at it, and his sister sits on a saddled ram. One piece.
  steppe_corral       Horse Corral (#175, 3x3): a round pole fence (13 posts, three lashed rails) with
                      a full-height gate swung open on rope hinges between two taller gate posts
                      that carry horsehair tassels; inside, trampled earth sunk into the grass with a
                      deeper worn track, hoof prints and clods, and a snubbing post with a rope wound
                      round it; outside, a tack rail with a saddle, a bridle and a blanket, and two
                      lasso poles leaning on it. The horse breaker has fled to the top of the snubbing
                      post from a foal, which licks his boot; a magpie sits on his hat on a fence post.
                      One piece.
  steppe_saddler      Saddler's Tent (#176, 2x2): an open-sided round tent (six painted posts, a felt
                      valance with a rope band, the felt walls rolled up and tied under it); inside,
                      a saddle on a forming stand, a stitching bench with a clamp holding leather and
                      tools on the seat, a strap rack with straps, a bridle, a rope coil and a flask,
                      a chest with a bare saddle tree, a pallet of hides, a bucket and a rug; outside,
                      two hide stretching frames, a hide pegged out on the ground and a soaking tub.
                      Pieces: base, roof (removable, on the kit's ring lip).

Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def horse_lines():
    return rustmodel.pieces("steppe_horse_lines")


def corral():
    """Horse Corral (3x3): the horse breaker has fled up the snubbing post from a foal. One piece."""
    return rustmodel.pieces("steppe_corral")


def saddler():
    return rustmodel.pieces("steppe_saddler")


STEPPE_HORSES = {
    "steppe_horse_lines": ("Horse Lines", (3, 1), horse_lines),
    "steppe_corral": ("Horse Corral", (3, 3), corral),
    "steppe_saddler": ("Saddler's Tent", (2, 2), saddler),
}

horse_lines.open_view = ((),)
corral.open_view = ((),)
saddler.open_view = (("roof",),)
horse_lines.open_el = corral.open_el = saddler.open_el = 62.0


# /// mesh_viewer
# {"path": "dnd-minis/src/village/steppe_horses.py",
#  "items": [
#   {"id": "village:steppe_corral", "name": "Horse Corral", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "corral",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_horse_lines", "name": "Horse Lines", "kind": "building", "grid_w": 3, "grid_h": 1, "function": "horse_lines",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_saddler", "name": "Saddler's Tent", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "saddler",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}}
#  ]}
# ///
