"""Japan-Inspired Village (#230): Rice-Wine Brewery (#242, `jp_brewery`, 3x2).

A long brewery hall: white plaster walls over a dark board-clad lower band on a stone footing, under
a removable round-tile hip-and-gable roof with lifted corners (curved roof kit, village_hip::hip_roof,
#136). A cedar-ball sign (a shaggy sphere of clipped needles, dimpled all over) hangs from a bracket
arm by the entrance, where a wide plank door stands slid open under a heavy lintel. Inside, on a
packed-earth floor: three large hooped wooden vats with lids along the back wall, a plank walkway on
posts behind them with a ladder up to it, a pressing box with a long lever beam weighted by stones,
a row of small casks on a rack and a ladle on a vat lid. Outside: a pyramid of stacked barrels lying
on chocks, two upright barrels and a handcart. Two pieces: walls (plate, yard, hall and interior)
and roof. Original design; not a copy of a specific building."""
from detailkit import rustmodel


def jp_brewery():
    return rustmodel.pieces("jp_brewery")


jp_brewery.open_view = (("roof",),)

JP_BREWERY = {
    "jp_brewery": ("Rice-Wine Brewery", (3, 2), jp_brewery),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_brewery.py",
#  "items": [
#   {"id": "village:jp_brewery", "name": "Rice-Wine Brewery", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/jp_brewery.jpg", "function": "jp_brewery",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
