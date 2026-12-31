"""Desert Oasis Town (#272): Domed Bathhouse (#279, `desert_bathhouse`, 2x2), Domed Temple (#280,
`desert_temple`, 3x3) and Oasis Well (#281, `desert_oasis_well`, 2x2).

Built on the shared desert kit (dnd-models/src/kits/desert.rs, #466, #480): the rounded-shell variants crbox,
rring_lip, ripple_plate, coursing_cuts, pointed_lattice, drum_dome, dome_cavity and star_skylights, and
the kit vigas, jar and bench. Module-local pieces:
  _adobe          rounded-corner mud-brick wall shell: coursing, a floor slab, and openings cut on
                  the four straight faces
  _door           pointed arched opening with a raised plaster frame band
  _roof_lid       flat walkable roof lid with the rring_lip groove, parapet (or merlons) and spouts
Lids (roof slab with parapet and domes) print in their assembled orientation, flat underside down;
the groove ceiling is the only bridge (1.8 mm). Units mm, Z up, front = -Y."""
from detailkit import rustmodel


def desert_bathhouse():
    """Domed Bathhouse (2x2). Pieces: base (plate, walls, rooms), roof (flat roof with the domes).
    A young hippo has taken the plunge pool: chin on the rim, eyes shut, a folded towel on its head. The attendant
    stands with one foot on the rim and scrubs its back with a broom; a duckling swims in the corner. The guest who
    was there first has drawn his feet up on the bench. In the cool room four huge slippers stand in a row."""
    return rustmodel.pieces("desert_bathhouse")


desert_bathhouse.open_view = (("roof",),)
desert_bathhouse.open_el = 60.0


def desert_temple():
    """Domed Temple (3x3). Pieces: base (plate, courtyard, minaret, prayer hall), roof (hall roof and
    the great dome)."""
    return rustmodel.pieces("desert_temple")


desert_temple.open_view = (("roof",),)
desert_temple.open_el = 60.0


def desert_oasis_well():
    """Oasis Well (2x2): a stone well with a pulley frame under a cloth canopy, two water troughs, jars and date palms.
    A camel calf has taken the front trough as a bathtub: eyes closed, a folded cloth on its head, its hind legs
    crossed on the end wall. A thirsty fennec leans on the tub and licks the water off the hoof that hangs over the
    rim. At the side trough a tortoise stands on another tortoise to reach the water. FDM builds have thicker ears,
    eyes and engraved lines. Pieces: base (one print; solid scenery)."""
    return rustmodel.pieces("desert_oasis_well")


DESERT_CIVIC = {
    "desert_bathhouse": ("Domed Bathhouse", (2, 2), desert_bathhouse),
    "desert_temple": ("Domed Temple", (3, 3), desert_temple),
    "desert_oasis_well": ("Oasis Well", (2, 2), desert_oasis_well),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_civic.py",
#  "items": [
#   {"id": "village:desert_bathhouse", "name": "Domed Bathhouse", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "desert_bathhouse",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}},
#   {"id": "village:desert_oasis_well", "name": "Oasis Well", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "desert_oasis_well",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}},
#   {"id": "village:desert_temple", "name": "Domed Temple", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "desert_temple",
#    "tags": {
#     "environment": ["desert", "temple"],
#     "set": ["desert"]}}
#  ]}
# ///
