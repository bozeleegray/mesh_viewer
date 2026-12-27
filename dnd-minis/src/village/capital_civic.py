"""Royal Capital (#209): Guildhall (`capital_guildhall`, #216), Counting House (`capital_bank`, #217),
Royal Library (`capital_library`, #218) and Courthouse (`capital_courthouse`, #219).

`capital_guildhall` (3x2, 76.2 x 50.8 mm) - three prints:
    ground  - a flagstone plate and the ground storey. The front is an open arcade of five
              round arches (10 x 30 mm) on piers with engaged columns (moulded bases, 45-degree
              capitals and abaci), archivolts and keystones, and an original guild crest over the
              central arch: a heater shield with a raised rim, a chevron and three coins, on a
              ribbon scroll under a merchant's mark (a cross-topped staff with a "4" pennant).
              The arcade opens into a 10 mm loggia (arched side openings) in front of an ashlar
              inner wall with an arched double door (31 mm, leaves standing open) and four arched
              windows. In the loggia: two stone benches, a notice board with pinned bills and a
              tariff tablet. Inside the hall: flagstones, two counting tables with stools, a
              strongbox, shelves of ledgers on the back wall, a banner on each side wall and two
              floor candelabra.
    upper   - the removable great hall storey (lip, floorboards): five tall arched windows
              (5.5 x 24 mm, mullion and transom, archivolt rings, sills) on the front between
              pilasters, three on each side, five at the back; a string course at the floor line
              and a dentilled cornice at the eaves. Inside: a long feast table with two benches,
              the guildmaster's high-backed chair, a hearth on the back wall and two hanging
              banners with the coin emblem; platters, goblets and jars on the table and a
              sideboard with standing plates on the back wall.
    roof    - the removable 45-degree slate gable roof with stone gables (oculus in the left
              gable), two gabled dormers on each slope and, on the ridge, a clock and bell
              turret: an ashlar clock stage with a dial on all four faces (rim, twelve hour
              marks, two hands, boss), a 45-degree cornice, an open belfry with round arches on
              all four sides and a bell hung from a headstock beam under a 45-degree pyramidal
              vault, and a slate spire on a 45-degree eave flare with a ball and a weather vane.

`capital_bank` (2x2, 50.8 x 50.8 mm) - two prints:
    base    - a flagstone plate, a podium with three front steps and a portico of four fluted
              columns (plinth, torus, 45-degree echinus, abacus; plain shafts in FDM) under an
              entablature ring (architrave fillet, frieze triglyphs) that the roof's lip drops
              inside; antae at the hall front. The ashlar banking hall (40 mm walls, quoins,
              cornice) has a double door standing open and barred windows (mullion, transom and two
              iron bars) on every face. Inside: a chequer of small flagstones, a teller counter with
              a bar grille, two teller windows and raised panels on its public face, scales, two
              teller stools, a strongbox, a waiting bench, a clerk's desk with a ledger and a
              stool, a ledger case on the back wall, and the strongroom in the back corner: 3 mm
              walls, a round door frame ringed with bolt heads and the round vault door swung open
              on its hinge block clear of the counter (locking bolts on the rim, spoked wheel),
              with coin stacks, ingots, a chest, coin sacks and a pigeonhole rack of sacks inside.
    roof    - the removable 45-degree slate gable roof over hall and portico; the front gable is
              the pediment: a horizontal cornice on a cove, a tympanum relief of a coin roundel
              with a key between two laurel sprigs, and an apex acroterion. The rear gable has a
              horizontal and raking cornices, a blind oculus with keystones and its own apex
              acroterion; block-and-ball acroteria stand at the four eave corners.

`capital_courthouse` (3x2, 76.2 x 50.8 mm) - three prints:
    base    - a flagstone plate, a podium with three steps flanked by two lamp posts and a
              portico of four fluted columns under an entablature ring (frieze triglyphs and a
              lettered central tablet); the ashlar hall (40 mm walls, cornice) with an arched
              double door and tall arched windows; at the back middle the clock tower rises from
              the ground through the roof to 90 mm: ashlar, a string course, arched windows above
              the roof, a dial on each face (71-87 mm), a dentilled top cornice, hollow and open at
              the top, with the judge's door (leaf open, three steps) in its back face. Inside the
              courtroom: the judge's dais running into an arched niche in the tower's base, with
              the bench (gavel, books, candle) and a high-backed chair; royal arms over the niche;
              two banners on the back wall; the clerk's table with a ledger, papers and an
              inkwell; the dock
              (panelled, rail posts with ball finials); a raised witness stand; a stepped jury
              box with two benches and a front panel; the bar across the room with a gap; public
              benches with backrests.
    roof    - the removable 45-degree slate gable roof (stone gables, oculus) cut round the tower
              (with a curb under the slab along the cut), joined to the portico roof whose
              ridge runs to the front: the pediment carries the scales of justice between laurel
              sprigs over a cornice, and an apex acroterion.
    spire   - the removable belfry (`belfry_spire`, shared with the guildhall turret) and slate
              spire with ball and weather vane, plugged into the tower top.

`capital_library` (3x2, 76.2 x 50.8 mm) - three prints:
    base    - a flagstone plate and the ashlar reading hall (44 mm walls): an arched double door
              between pilasters under a lettered tablet, tall arched windows (5.5 x 26 mm) with
              archivolts, a plinth band and a dentilled cornice (no dentils in FDM), and bracket
              lanterns on the entrance pilasters. Inside: bookcases on the walls between the
              windows and two pairs of freestanding back-to-back cases (shelves with rows of books
              of varied height), a plan chest with rolled maps on the left wall, a scroll rack on
              the right wall, a library ladder, a globe on a stand, a reading lectern, four
              reading tables with books, candlesticks and stools, and a round reading desk under
              the dome.
    roof    - the removable 45-degree slate gable roof (stone gables, oculus) carrying the drum:
              a 26 mm ring open to the hall below, trimmed to the roof underside, with eight
              arched windows, sills, pilasters and a cornice ring on a 45-degree cove.
    dome    - the removable dome: a 45-degree flare, a hemisphere with eight ribs, a 45-degree
              conical cavity, a plug into the drum, and a lantern with four arched openings, a
              cap, a ball and a spike. Built with the dome kit (`vkit_dome.dome_cap`, #137).

Frame: x across, y deep (front -Y), z up, mm; everything stays inside its footprint box."""
from detailkit import config, rustmodel
from detailkit.config import fdm_pick
from village.vkit import D, U, box


def guildhall():
    """Guildhall (#216), 3x2. See the module docstring."""
    return rustmodel.pieces("capital_guildhall")


guildhall.open_view = (("roof",), ("upper", "roof"))
guildhall.open_el = 60.0


def counting_house():
    """Counting House (#217), 2x2. See the module docstring."""
    return rustmodel.pieces("capital_bank")


counting_house.open_view = (("roof",),)
counting_house.open_el = 60.0


def courthouse():
    """Courthouse (#219), 3x2. See the module docstring."""
    return rustmodel.pieces("capital_courthouse")


courthouse.open_view = (("roof",), ("roof", "spire"))
courthouse.open_el = 60.0


def bookcase(x0, x1, y_back, z, h, side=+1, depth=2.6, shelves=4, rng=None):
    """Bookcase against a wall at y = y_back (side=+1: wall behind at +y, case toward -y; -1 the
    reverse): carcass, shelves, rows of books of varied height, a cornice board."""
    s_ = side
    ya, yb = sorted((y_back + 0.01 * s_, y_back - depth * s_))
    case = box(x0, x1, ya, yb, z - 0.4, z + h)
    pitch = (h - 1.2) / shelves
    ft = fdm_pick(0.6, 1.0)
    yo = ya if s_ > 0 else yb                      # open (front) face
    cuts, books = [], []
    for k in range(shelves):
        zb = z + 0.6 + k * pitch
        zt = zb + pitch - ft
        cuts.append(box(x0 + ft, x1 - ft, *sorted((yo - 0.5 * s_, yo + (depth - 0.6) * s_)), zb, zt))
        x = x0 + ft
        while x < x1 - ft - 0.6:
            w = rng.uniform(0.8, 1.15) if not config.FDM else rng.uniform(1.0, 1.4)   # resin: >= 0.65 mm after the gap
            hh = (zt - zb) * rng.uniform(0.6, 0.92)
            if config.FDM:
                hh = zt - zb + 0.01                    # FDM: books run up to the shelf above (no free top edges)
            yy0, yy1 = sorted((yo + 0.25 * s_, yo + (depth - 0.4) * s_))
            if rng.uniform() < 0.9:
                books.append(box(x, min(x + w - 0.15, x1 - ft), yy0, yy1, zb - 0.01, zb + hh))
            x += w
    cor = box(x0 - 0.4, x1 + 0.4, *sorted((y_back, yo - 0.5 * s_)), z + h - 0.01, z + h + fdm_pick(0.8, 1.3))
    return U([D(case, cuts), cor] + books)


def library():
    """Royal Library (#218), 3x2. See the module docstring."""
    return rustmodel.pieces("capital_library")


library.open_view = (("dome",), ("roof", "dome"))
library.open_el = 60.0

CAPITAL_CIVIC = {
    "capital_guildhall": ("Guildhall", (3, 2), guildhall),
    "capital_bank": ("Counting House", (2, 2), counting_house),
    "capital_courthouse": ("Courthouse", (3, 2), courthouse),
    "capital_library": ("Royal Library", (3, 2), library),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_civic.py",
#  "items": [
#   {"id": "village:capital_bank", "name": "Counting House", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_bank.jpg", "function": "counting_house",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}},
#   {"id": "village:capital_courthouse", "name": "Courthouse", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_courthouse.jpg", "function": "courthouse",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}},
#   {"id": "village:capital_guildhall", "name": "Guildhall", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_guildhall.jpg", "function": "guildhall",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}},
#   {"id": "village:capital_library", "name": "Royal Library", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_library.jpg", "function": "library",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
