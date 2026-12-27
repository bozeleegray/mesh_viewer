"""Japan-Inspired Village (#230): Shop with Curtains (#245, `jp_shop`, 2x2).

A small two-storey street shop. Ground storey: timber frame with white plaster panels on a stone
footing; the street front is a wide open shopfront whose doorway carries a split fabric curtain
hanging from a rod, beside a two-tier plank display shelf set out in front with bowls, jars and bolts
of cloth; a hanging sign board and a small tiled pent roof run along the front above the shopfront.
Inside: an earth-floor entry, a raised plank sales floor with a low counter and shelves of goods
along the back wall. Upper storey (removable): a low plastered storey with a wide wooden lattice
window on the street and small lattice windows at the sides, floorboards and a locating lip into
the ground storey. Roof (removable): round-tile hip-and-gable (curved roof kit, village_hip::hip_roof,
#136). Three pieces: walls (with base and interior), upper, roof. Original design; not a copy of
a specific building."""
from detailkit import rustmodel


def jp_shop():
    return rustmodel.pieces("jp_shop")


jp_shop.open_view = (("roof",), ("roof", "upper"))

JP_SHOP = {
    "jp_shop": ("Shop with Curtains", (2, 2), jp_shop),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_shop.py",
#  "items": [
#   {"id": "village:jp_shop", "name": "Shop with Curtains", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/jp_shop.jpg", "function": "jp_shop",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
