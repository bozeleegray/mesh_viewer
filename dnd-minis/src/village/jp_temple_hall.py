"""Japan-Inspired Village (#230): Temple Main Hall (#235, `jp_temple_hall`, 3x3).

A large timber-and-plaster temple hall on a dressed-stone platform in a raked-gravel square. A plank
veranda with a railing runs round all four sides, reached by a broad flight of steps at the front
between two stone lanterns. Stepped bracket clusters stand on the wall heads under the eaves. The
two-tier roof is one removable piece: a wide round-tile hip roof with lifted corners over the hall
and veranda, a plaster-and-timber clerestory band standing on it, and an upper round-tile
hip-and-gable roof with raised ridge ends (curved roof kit, village_hip::hip_roof, #136). The front
opens across three bays whose lattice doors stand slid aside. Inside: floorboards, four round
interior columns, and at the back an altar dais with a canopy on posts, a lotus-shaped (stepped)
pedestal carrying a gilded orb, two candle stands, two vases of branches, an offering table, a
large incense burner, a drum on a stand and a row of cushions. Two pieces: walls and roof.
Original design; not a copy of a specific building."""
from detailkit import rustmodel


def jp_temple_hall():
    return rustmodel.pieces("jp_temple_hall")


jp_temple_hall.open_view = (("roof",),)

JP_TEMPLE_HALL = {
    "jp_temple_hall": ("Temple Main Hall", (3, 3), jp_temple_hall),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_temple_hall.py",
#  "items": [
#   {"id": "village:jp_temple_hall", "name": "Temple Main Hall", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/jp_temple_hall.jpg", "function": "jp_temple_hall",
#    "tags": {
#     "environment": ["temple", "urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
