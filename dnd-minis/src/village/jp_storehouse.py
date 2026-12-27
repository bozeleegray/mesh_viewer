"""Japan-Inspired Village (#230): Plastered Storehouse (#241, `jp_storehouse`, 2x2).

A fireproof storehouse: thick (3.2 mm) white plaster walls on a dressed-stone plinth, with a dark
tiled lower band in which square tiles are set diagonally between raised plaster joints, a moulded
plaster band above it and a stepped plaster cornice under the eaves. The heavy door sits in a
three-step plaster surround; its two thick stepped-edge plaster leaves stand open flat against the
wall and a plank inner door is slid half aside. Small barred windows with plaster shutters on the side and back walls. Inside: floorboards, stacked chests, rice bales
and storage jars. A removable round-tile hip-and-gable roof with a near-full gable (curved roof kit,
village_hip::hip_roof, #136) covers it. Two pieces: walls (with base
plate and interior) and roof. Original design; not a copy of a specific building.

Detail pass 2 (#21): the roof's blank fascia carries a row of rafter ends under a moulded band and a disc on the end of
every tile column; ridge-end tiles with a boss and scrolls, bargeboards and a carved pendant on the gables. On the walls
iron hooks on plaster bosses, a fire ladder hung along the back, and a patch on the right where the plaster has fallen off
the bamboo lath. In the yard a staved rain butt with a pyramid of fire buckets, a stack of rice bales waiting to go in,
a pebble drip line under the eaves and moss at the plinth."""
from detailkit import rustmodel


def jp_storehouse():
    return rustmodel.pieces("jp_storehouse")


jp_storehouse.open_view = (("roof",),)
jp_storehouse.open_el = 70.0           # look down past the 36 mm walls onto the floor (#551)

JP_STOREHOUSE = {
    "jp_storehouse": ("Plastered Storehouse", (2, 2), jp_storehouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_storehouse.py",
#  "items": [
#   {"id": "village:jp_storehouse", "name": "Plastered Storehouse", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/jp_storehouse.jpg", "function": "jp_storehouse",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
