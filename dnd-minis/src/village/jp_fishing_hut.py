"""Japan-Inspired Village (#230): Fishing Hut and Net Racks (#248, `jp_fishing_hut`, 2x1).

A shore hut with net-drying racks on a sand-and-water base: a small thatched hut with a hip-and-gable
thatch roof stands on the sand bank at the back right, bamboo racks with draped nets and hanging fish
dry on the left, and a small boat is pulled up on the shore, moored to a stake at the water's edge
(the front, -Y, is the water side). Two pieces: base (with hut walls, racks and boat) and the
removable roof. Detail pass: a plank jetty with a bucket and a basket of fish by the door. Original design; not a copy of a specific building."""
from detailkit import rustmodel


def jp_fishing_hut():
    return rustmodel.pieces("jp_fishing_hut")


jp_fishing_hut.open_view = (("roof",),)

JP_FISHING_HUT = {
    "jp_fishing_hut": ("Fishing Hut and Net Racks", (2, 1), jp_fishing_hut),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_fishing_hut.py",
#  "items": [
#   {"id": "village:jp_fishing_hut", "name": "Fishing Hut and Net Racks", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/jp_fishing_hut.jpg", "function": "jp_fishing_hut",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
