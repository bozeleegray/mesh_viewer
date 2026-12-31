"""Desert Oasis Town homes (set #272): Adobe Dwelling (#273, `desert_adobe_house`, 2x2), Courtyard House
(#274, `desert_courtyard_house`, 3x3) and Wind-Catcher House (#278, `desert_windcatcher`, 2x2).
Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.

Shared desert kit (dnd-models/src/kits/desert.rs, #466):
- Plans are 2D CrossSections (rounded outer walls, rooms, courtyards) extruded to height, so every
  wall corner is the soft rounded adobe corner of the set style.
- Flat roofs are removable decks that drop inside the parapet and rest on 45-degree ledges round
  the inside of each roofed room; each deck has a raised hatch frame to lift it by.
- Faces: smooth render with patches fallen away to show the mud bricks, protruding palm-trunk
  beam ends (vigas) under the roof line, palm-log lintels, pointed arches.
- Base: a 2 mm plate of wind-rippled sand; courtyards are packed earth with flagstone paths.
"""
from detailkit import rustmodel
from village.vkit_terrain import engrave_key


def adobe_house():
    """Adobe Dwelling: a small flat-roofed mud-brick house with rounded corners and walls rendered
    smooth (patches fallen away show the bricks). Palm-trunk beam ends stand out under the roof line
    front and back; a palm-log lintel and a rolled reed mat over the doorway; pointed windows.
    A pole ladder leans on the east wall up to the roof parapet. Inside: hearth with a pot, quern,
    a mud-brick bench along the back wall with a sleeping mat, jars and a basket. The removable roof
    deck drops inside the parapet onto a 45-degree ledge; on it a hatch (the lifting grip), a mat of
    drying dates and a water jar. Goats are after the dates: one stands on the roof with its cheeks full,
    the second is still on the ladder. Two pieces: house (with the sand base) and roof."""
    pieces = rustmodel.pieces("desert_adobe_house")
    base = 2 * (25.4 - 0.8)      # side of the sand base
    pieces["house"] = engrave_key(pieces["house"], "desert_adobe_house", base, base)
    return pieces


adobe_house.open_view = (("roof",),)


def windcatcher_house():
    """Wind-Catcher House: a flat-roofed adobe house with a tall wind-catcher tower on its back-left
    corner. The tower rises 20 mm above the parapet; each face has two pointed vent slots with
    crossed vanes in the shaft head behind them, under a stepped cornice and a low cap. At the foot
    of the shaft two pointed outlets open into the room over a water basin. The front has a wooden
    lattice window in a projecting oriel on a 45-degree corbel; the east wall a flush lattice
    window. Palm-trunk beam ends, a palm-log lintel and mat roll over the door, render patches
    showing mud brick. Inside: rug, cushions, low table, basin, jars, bench. The removable roof
    deck fits round the tower; on it a hatch (the lifting grip), sleeping rug and cushions, a jar.
    Two pieces: house (with sand base and tower) and roof.

    A goblin thief went down the wind-catcher head first and is stuck in an outlet, hands on the
    floor, a goblet and coins spilled; the house cat pats its nose. On the roof the accomplice calls
    into a vent slot, rope in hand, the empty sack behind."""
    return rustmodel.pieces("desert_windcatcher")


windcatcher_house.open_view = (("roof",),)


def courtyard_house():
    """Courtyard House: rooms round an open courtyard inside a rounded adobe outer wall. A pointed
    gateway in the front wall opens into the courtyard, where a date palm grows from a round
    planter beside a flagstone path. West: a kitchen wing (hearth, quern, jars, sacks) with a
    door and a projecting lattice window onto the courtyard. East: a gallery open to the courtyard
    through an arcade of three pointed arches, with a bench and water jars. Back: a living room
    (rug, cushions, low table, bench) and a store room (sacks, jars), entered from the courtyard and
    the gallery. Three removable roof sections drop inside the parapets onto 45-degree ledges:
    the back one is the rooftop terrace (rug, cushions, low table, potted palm), the west one has
    dates drying on a mat, the east one jars; each has a hatch to lift it by. Four pieces."""
    return rustmodel.pieces("desert_courtyard_house")


courtyard_house.open_view = (("roof_back", "roof_west", "roof_east"),)


DESERT_HOMES = {
    "desert_adobe_house": ("Adobe Dwelling", (2, 2), adobe_house),
    "desert_courtyard_house": ("Courtyard House", (3, 3), courtyard_house),
    "desert_windcatcher": ("Wind-Catcher House", (2, 2), windcatcher_house),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_homes.py",
#  "items": [
#   {"id": "village:desert_adobe_house", "name": "Adobe Dwelling", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "adobe_house",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}},
#   {"id": "village:desert_courtyard_house", "name": "Courtyard House", "kind": "building", "grid_w": 3, "grid_h": 3, "function": "courtyard_house",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}},
#   {"id": "village:desert_windcatcher", "name": "Wind-Catcher House", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "windcatcher_house",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}}
#  ]}
# ///
