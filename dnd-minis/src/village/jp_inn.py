"""Japan-Inspired Village (#230): Inn (#239, `jp_inn`, 3x2).

A two-storey timber-and-plaster travellers' inn on a stone footing over a packed-earth plate, under a
removable round-tile hip-and-gable roof with lifted corners (curved roof kit, village_hip::hip_roof,
#136). Ground storey: a curtained entrance (three-panel split curtain, `jp_shop._curtain`) under a
heavy lintel, two paper lanterns hanging from bracket arms either side of it, a standing box lantern
on legs and a stepping stone in the street, lattice windows. Inside: an earth-floor entry with a shoe
stone, a raised plank floor with an edge beam, a reception counter with a ledger and a bell, a chest
staircase up the back wall, a low table with cushions and a floor lamp. Upper storey (removable, lip):
the front opens across lattice screens slid aside onto a cantilevered balcony with a railing (posts,
three rails, capped end posts; 45-degree underside), lattice windows on the other faces, tatami floor
divided into two guest rooms by a partition, bedding rolls, low tables and a lamp. Detail pass (#566):
the counter, a shelf and the lamp moved to the back wall where the open view shows them; a nine-step
staircase rising to a railed hatch in the upper floor; balusters and 45-degree brackets on the balcony;
raised abstract marks on the lanterns and a vertical sign board beside the entrance; a pent roof on
brackets along the back over stacked firewood; a street bench with a bundle, a travel chest and a straw
hat. Three pieces:
walls, upper and roof. Original design; not a copy of a specific building."""
from detailkit import rustmodel


def jp_inn():
    return rustmodel.pieces("jp_inn")


jp_inn.open_view = (("roof",), ("roof", "upper"))

JP_INN = {
    "jp_inn": ("Inn", (3, 2), jp_inn),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_inn.py",
#  "items": [
#   {"id": "village:jp_inn", "name": "Inn", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/jp_inn.jpg", "function": "jp_inn",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
