"""Japan-Inspired Village (#230): Warrior's Residence (#246, `jp_samurai_residence`, 3x3).

A walled residence. The front of the plot is closed by a long gatehouse: a plaster-and-timber row
building on a stone footing with barred guard-room windows on the street, and a gate passage through
its middle whose two plank leaves stand open inward. Plastered perimeter walls on stone footings
with tile copings run from the gatehouse round the other three sides. Inside: the main house at the
back right, a timber-and-plaster hall on a footing with a plank veranda along its front and two wide
openings half closed by lattice screens, and a garden on the left with a rock-edged pond, a cloud-pruned pine
(`_res_pine`, placed for this plot), a stone lantern (`jp_teahouse._lantern`), rocks and stepping stones
leading from the gate to the veranda. Inside the house: tatami floor, a raised alcove with a scroll,
an armour stand with a helmet, a sword rack and a chest; the guard rooms hold a bench and a spear
rack. Three pieces: walls (plate, perimeter walls, gatehouse, house, garden) and two removable
roofs, round-tile hip-and-gable with lifted corners (curved roof kit, village_hip::hip_roof, #136).
Original design; not a copy of a specific building.

Detail pass (#577): jointed stone footings and round-tile coping rows on the perimeter walls, a raised
cross gable over the gate passage, a second screen per house opening and two shoe stones, a pine
placed for this plot, raked gravel with rings round the pond, and moss by the pond."""
from detailkit import rustmodel


def jp_samurai_residence():
    return rustmodel.pieces("jp_samurai_residence")


jp_samurai_residence.open_view = (("gate_roof", "house_roof"),)

JP_SAMURAI_RESIDENCE = {
    "jp_samurai_residence": ("Warrior's Residence", (3, 3), jp_samurai_residence),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_samurai_residence.py",
#  "items": [
#   {"id": "village:jp_samurai_residence", "name": "Warrior's Residence", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/jp_samurai_residence.jpg", "function": "jp_samurai_residence",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
