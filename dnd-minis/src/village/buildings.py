"""Village buildings (#76). Each builder returns {piece_name: Manifold} in assembled position,
plus metadata. Footprints are whole 1 in (25.4 mm) grid squares; walls are inset 4 mm per side
so roof eaves stay inside the footprint."""

import numpy as np
from manifold3d import Manifold

from detailkit import config, rustmodel
from detailkit.config import fdm_min, fdm_pick
from village.vkit import G, D, U, box, cyl, rod

# ------------------------------------------------------------------ cottage
def cottage():
    return rustmodel.pieces("cottage")


cottage.open_view = (("roof",),)


# ------------------------------------------------------------------ tavern
def tavern():
    return rustmodel.pieces("tavern")


tavern.open_view = (("roof",), ("upper", "roof"))


# ------------------------------------------------------------------ general store
def store():
    return rustmodel.pieces("general_store")


store.open_view = (("roof",),)


# ------------------------------------------------------------------ blacksmith forge
def barrel(x, y, z, r=4.2, h=11.0, seg=None):
    seg = seg or config.seg(64)
    from manifold3d import CrossSection
    b = Manifold.revolve(CrossSection([[(float(a), float(c)) for a, c in [(0, 0), (r * 0.86, 0), (r * 0.95, h * 0.25),
                                                                            (r, h * 0.5), (r * 0.95, h * 0.75),
                                                                            (r * 0.86, h), (0, h)]]]), seg)
    # V-grooves between staves (a diamond prism centred on the surface: no thin fins)
    staves = [box(-0.22, 0.22, -0.22, 0.22, 0.4, h - 0.4).rotate((0, 0, 45)).translate((0, r * 0.98, 0)).rotate((0, 0, a))
              for a in np.arange(0, 360, 360 / fdm_pick(16, 10))]
    b = D(b, staves)
    hoops = []
    for zz in (h * 0.14, h * 0.86, h * 0.38, h * 0.62):
        rr = r * (0.9 if zz in (h * 0.14, h * 0.86) else 0.99)
        hh = fdm_min(0.8, 1.2)  # hoop height
        hoops.append(cyl(0, 0, zz - hh / 2, rr + 0.3, hh, seg))
    ri = fdm_pick(r * 0.7, r * 0.86 - 1.2)  # head recess radius inside the chime (rim >= 1.2 mm in FDM)
    slats = [] if config.FDM else [box(-r, r, yy - 0.15, yy + 0.15, h - 0.6, h + 1) for yy in (-1.3, 0, 1.3)]
    lid = D(cyl(0, 0, h - 1.0, ri, 0.6, seg), slats)
    bung = cyl(ri * 0.5, 0, h - 0.6, fdm_min(0.55, 0.7), 0.5, 16)
    return (D(U([b] + hoops), [cyl(0, 0, h - 0.5, ri, 1.0, seg)]) + lid + bung).translate((x, y, z))


def anvil(x, y, z):
    body = box(-2.4, 2.4, -1.2, 1.2, 1.5, 3.4)
    waist = Manifold.batch_hull([box(-1.3, 1.3, -0.9, 0.9, 1.0, 1.1), box(-2.0, 2.0, -1.1, 1.1, 1.5, 1.6)])
    foot = Manifold.batch_hull([box(-2.2, 2.2, -1.5, 1.5, 0, 0.5), box(-1.3, 1.3, -0.9, 0.9, 1.0, 1.05)])
    horn = Manifold.batch_hull([box(2.3, 2.4, -1.0, 1.0, 2.2, 3.4), Manifold.sphere(0.35, 16).translate((5.0, 0, 3.1))])
    face = box(-2.4, 2.4, -1.2, 1.2, 3.3, 3.5)
    hardy = box(-1.9, -1.3, -0.3, 0.3, 3.0, 3.6)
    hammer = rod((-0.6, -0.4, 3.5), (1.8, -0.8, 3.6), config.r_haft(0.45)) + box(-1.7, -0.3, -1.0, 0.2, 3.5, 4.3)
    return D(U([body, waist, foot, horn, face, hammer]), [hardy]).translate((x, y, z))


def forge():
    return rustmodel.pieces("forge")


# ------------------------------------------------------------------ temple
def temple():
    return rustmodel.pieces("temple")


temple.open_view = (("roof",),)


# ------------------------------------------------------------------ watchtower
def watchtower():
    return rustmodel.pieces("watchtower")


watchtower.open_view = (("platform",),)


# ------------------------------------------------------------------ well (one piece)
def well():
    """Well (1x1): an octopus has come up the shaft, and it has wound itself up: one arm turns the crank, and the bucket sits
    upside down on its head as a hat, still tied to the rope. It gives back everything that was dropped in. One arm sets a
    coin on a stack; more coins, a boot with a hole in the toe and a horseshoe lie beside it. Another arm dangles a fish
    over a cat that stands up against the curb. At the back the frog of the well moves out: it sits on an upturned pail with
    its belongings on a stick, and an arm waves after it. The water carrier has fled and left a spilled pail and a clog. The
    curb is of rough stones, the ground cobbled, the posts have braces. FDM builds have no dimples in the suckers, plain
    coins, no staves on the pails, no pegs in the timber, no gills on the fish and no mouth on the frog. One piece."""
    return rustmodel.pieces("well")


# ------------------------------------------------------------------ market stall (one piece)
def market_stall():
    """Market Stall (2x1): the stallkeeper has left his hat on the stool and the dog on guard. The dog sleeps in the shade
    under the counter, and a goat that has chewed through its rope stands with its forefeet on the counter and eats a bolt
    of cloth. A crow on the pole of the canopy has an apple from the crate. On the counter crates of apples and loaves,
    scales and a cheese; in front two trays of cabbages and carrots and the price slate; behind it a rail with sausages,
    onions, a ham and a pan, a barrel with the stallkeeper's supper and a sack of grain. One piece."""
    return rustmodel.pieces("market_stall")


BUILDINGS = {
    "cottage": ("Thatched Cottage", (2, 2), cottage),
    "tavern": ("Tavern / Inn", (3, 2), tavern),
    "general_store": ("General Store", (2, 2), store),
    "forge": ("Blacksmith Forge", (2, 2), forge),
    "temple": ("Temple / Shrine", (2, 3), temple),
    "watchtower": ("Watchtower", (2, 2), watchtower),
    "well": ("Well", (1, 1), well),
    "market_stall": ("Market Stall", (2, 1), market_stall),
}

# Rustic Town set (#146): registered here so build_village.py picks it up
from village.rustic import RUSTIC  # noqa: E402

BUILDINGS.update(RUSTIC)
from village.stable import STABLE  # noqa: E402

BUILDINGS.update(STABLE)
from village.tannery import TANNERY  # noqa: E402

BUILDINGS.update(TANNERY)
from village.bakery import BAKERY  # noqa: E402

BUILDINGS.update(BAKERY)
from village.butcher import BUTCHER  # noqa: E402

BUILDINGS.update(BUTCHER)
from village.carpenter import CARPENTER  # noqa: E402

BUILDINGS.update(CARPENTER)
from village.chapel import CHAPEL  # noqa: E402

BUILDINGS.update(CHAPEL)
from village.swamp import SWAMP  # noqa: E402

BUILDINGS.update(SWAMP)
from village.cooper import COOPER  # noqa: E402

BUILDINGS.update(COOPER)
from village.village_hall import VILLAGE_HALL  # noqa: E402

BUILDINGS.update(VILLAGE_HALL)
from village.healer import HEALER  # noqa: E402

BUILDINGS.update(HEALER)
from village.weaver import WEAVER  # noqa: E402

BUILDINGS.update(WEAVER)
from village.mountain import MOUNTAIN  # noqa: E402

BUILDINGS.update(MOUNTAIN)
from village.pottery import POTTERY  # noqa: E402

BUILDINGS.update(POTTERY)
from village.tollbridge import TOLL_BRIDGE  # noqa: E402

BUILDINGS.update(TOLL_BRIDGE)
from village.mtn_byre import MTN_BYRE  # noqa: E402

BUILDINGS.update(MTN_BYRE)
from village.mtn_beacon import MTN_BEACON  # noqa: E402

BUILDINGS.update(MTN_BEACON)
from village.farmyard import FARMYARD  # noqa: E402

BUILDINGS.update(FARMYARD)
from village.palisade import PALISADE  # noqa: E402

BUILDINGS.update(PALISADE)
from village.brewhouse import BREWHOUSE  # noqa: E402

BUILDINGS.update(BREWHOUSE)
from village.mtn_cliff import CLIFF  # noqa: E402

BUILDINGS.update(CLIFF)
from village.mtn_smelter import SMELTER  # noqa: E402

BUILDINGS.update(SMELTER)
from village.swamp_walks import WALKS  # noqa: E402

BUILDINGS.update(WALKS)
from village.mtn_mine import MINE  # noqa: E402

BUILDINGS.update(MINE)
from village.swamp_tower import TOWER  # noqa: E402

BUILDINGS.update(TOWER)
from village.swamp_trade import TRADE  # noqa: E402

BUILDINGS.update(TRADE)
from village.swamp_tree import TREE  # noqa: E402

BUILDINGS.update(TREE)
from village.mtn_bridge import MTN_BRIDGE  # noqa: E402

BUILDINGS.update(MTN_BRIDGE)
from village.mtn_forge_hall import FORGE_HALL  # noqa: E402

BUILDINGS.update(FORGE_HALL)
from village.mtn_shrine import SHRINE  # noqa: E402

BUILDINGS.update(SHRINE)
from village.swamp_water import SWAMP_WATER  # noqa: E402

BUILDINGS.update(SWAMP_WATER)

from village.mtn_gatehouse import MTN_GATEHOUSE  # noqa: E402

BUILDINGS.update(MTN_GATEHOUSE)
from village.mtn_mead_hall import MEAD_HALL  # noqa: E402

BUILDINGS.update(MEAD_HALL)

from village.mtn_guard_tower import MTN_GUARD_TOWER  # noqa: E402

BUILDINGS.update(MTN_GUARD_TOWER)

from village.swamp_witch import SWAMP_WITCH  # noqa: E402

BUILDINGS.update(SWAMP_WITCH)

from village.mtn_masons_yard import MTN_MASONS_YARD  # noqa: E402

BUILDINGS.update(MTN_MASONS_YARD)

from village.swamp_dock import SWAMP_DOCK  # noqa: E402

BUILDINGS.update(SWAMP_DOCK)

from village.swamp_palisade import SWAMP_PALISADE  # noqa: E402

BUILDINGS.update(SWAMP_PALISADE)

from village.swamp_tavern import SWAMP_TAVERN  # noqa: E402

BUILDINGS.update(SWAMP_TAVERN)

from village.forest_small import FOREST_SMALL  # noqa: E402

BUILDINGS.update(FOREST_SMALL)

from village.swamp_works import SWAMP_WORKS  # noqa: E402

BUILDINGS.update(SWAMP_WORKS)

from village.mtn_cliff_stair import MTN_CLIFF_STAIR  # noqa: E402

BUILDINGS.update(MTN_CLIFF_STAIR)

from village.mtn_terrace import MTN_TERRACE  # noqa: E402

BUILDINGS.update(MTN_TERRACE)

from village.forest_moonwell import FOREST_MOONWELL  # noqa: E402

BUILDINGS.update(FOREST_MOONWELL)

from village.forest_burrow import FOREST_BURROW  # noqa: E402

BUILDINGS.update(FOREST_BURROW)

from village.forest_woodcarver import FOREST_WOODCARVER  # noqa: E402

BUILDINGS.update(FOREST_WOODCARVER)

from village.forest_greenhouse import FOREST_GREENHOUSE  # noqa: E402

BUILDINGS.update(FOREST_GREENHOUSE)
from village.forest_grove import FOREST_GROVE  # noqa: E402

BUILDINGS.update(FOREST_GROVE)

from village.forest_library import FOREST_LIBRARY  # noqa: E402

BUILDINGS.update(FOREST_LIBRARY)

from village.forest_market import FOREST_MARKET  # noqa: E402

BUILDINGS.update(FOREST_MARKET)

from village.forest_gate import FOREST_GATE  # noqa: E402

BUILDINGS.update(FOREST_GATE)

from village.forest_tree import FOREST_TREE  # noqa: E402

BUILDINGS.update(FOREST_TREE)

# Desert Oasis Town (#272): Domed Bathhouse, Domed Temple, Oasis Well (#279, #280, #281)
from village.desert_civic import DESERT_CIVIC  # noqa: E402

BUILDINGS.update(DESERT_CIVIC)

from village.desert_homes import DESERT_HOMES  # noqa: E402

BUILDINGS.update(DESERT_HOMES)
from village.desert_bazaar import DESERT_BAZAAR  # noqa: E402

BUILDINGS.update(DESERT_BAZAAR)

from village.desert_towers import DESERT_TOWERS  # noqa: E402

BUILDINGS.update(DESERT_TOWERS)

from village.desert_gate import DESERT_GATE  # noqa: E402

BUILDINGS.update(DESERT_GATE)

from village.desert_water import DESERT_WATER  # noqa: E402

BUILDINGS.update(DESERT_WATER)

from village.desert_tent import DESERT_TENT  # noqa: E402

BUILDINGS.update(DESERT_TENT)

from village.forest_crafts import FOREST_CRAFTS  # noqa: E402

BUILDINGS.update(FOREST_CRAFTS)

# Desert Oasis Town (#272): Pottery Workshop, Dye Pits, Camel Stable (#287, #288, #290)
from village.desert_works import DESERT_WORKS  # noqa: E402

BUILDINGS.update(DESERT_WORKS)

from village.mtn_bathhouse import MTN_BATHHOUSE  # noqa: E402

BUILDINGS.update(MTN_BATHHOUSE)

from village.mtn_gemcutter import MTN_GEMCUTTER  # noqa: E402

BUILDINGS.update(MTN_GEMCUTTER)

from village.mtn_tomb import MTN_TOMB  # noqa: E402

BUILDINGS.update(MTN_TOMB)

from village.mtn_lift_station import MTN_LIFT_STATION  # noqa: E402

BUILDINGS.update(MTN_LIFT_STATION)

# Arctic Village (#188): Snow-Block Dome House (#189), Hide Tent (#192)
from village.arctic_dome import ARCTIC_DOME  # noqa: E402

BUILDINGS.update(ARCTIC_DOME)

# Arctic Village (#188): Communal Snow Dome (#190), Turf Longhouse (#191), Whalebone Hut (#193)
from village.arctic_halls import ARCTIC_HALLS  # noqa: E402

BUILDINGS.update(ARCTIC_HALLS)

# Arctic Village (#188): Raised Meat Cache (#194), Fish Drying Racks (#195), Ice-Fishing Shelter (#196)
from village.arctic_stores import ARCTIC_STORES  # noqa: E402

BUILDINGS.update(ARCTIC_STORES)

# Arctic Village (#188): Sled Kennel and Shed (#197), Smokehouse (#198), Trading Post (#199)
from village.arctic_logs import ARCTIC_LOGS  # noqa: E402

BUILDINGS.update(ARCTIC_LOGS)

# Arctic Village (#188): Log Cabin (#200), Ice and Stone Watchtower (#201), Shaman's Lodge (#202)
from village.arctic_lodges import ARCTIC_LODGES  # noqa: E402

BUILDINGS.update(ARCTIC_LODGES)

# Arctic Village (#188): Kayak Boathouse (#203), Ice Wall Gate and segment (#204), Sauna Hut (#205)
from village.arctic_works import ARCTIC_WORKS  # noqa: E402

BUILDINGS.update(ARCTIC_WORKS)

# Arctic Village (#188): Half-Buried Storehouse (#206), Cairn Shrine (#207), Frozen Harbor Jetty (#208)
from village.arctic_outer import ARCTIC_OUTER  # noqa: E402

BUILDINGS.update(ARCTIC_OUTER)

# Royal Capital (#209): Castle Gatehouse (#211), Curtain Wall and Wall Tower (#212)
from village.capital_walls import CAPITAL_WALLS  # noqa: E402

BUILDINGS.update(CAPITAL_WALLS)

# Royal Capital (#209): Royal Palace Keep (#210)
from village.capital_palace import CAPITAL_PALACE  # noqa: E402

BUILDINGS.update(CAPITAL_PALACE)

# Coastal Fishing Village (#251): Fisherman's Cottage (#252), Net Loft (#253), Smokehouse (#261)
from village.coastal import COASTAL  # noqa: E402

BUILDINGS.update(COASTAL)

# Coastal Fishing Village (#251): Harbor Master's Office (#254), Lighthouse (#255), Stone Quay (#256)
from village.coast_harbor import COAST_HARBOR  # noqa: E402

BUILDINGS.update(COAST_HARBOR)

# Coastal Fishing Village (#251): Wooden Dock (#257), Boathouse (#258), Shipwright's Slipway (#259)
from village.coast_yard import COAST_YARD  # noqa: E402

BUILDINGS.update(COAST_YARD)

# Coastal Fishing Village (#251): Fish Market (#260), Salt Works (#262), Harbor Tavern (#263)
from village.coast_market import COAST_MARKET  # noqa: E402

BUILDINGS.update(COAST_MARKET)

# Coastal Fishing Village (#251): Chandlery (#264), Customs House (#265), Ropewalk (#266)
from village.coast_trade import COAST_TRADE  # noqa: E402

BUILDINGS.update(COAST_TRADE)

# Coastal Fishing Village (#251): Breakwater Light (#270), Smugglers' Cave (#271)
from village.coast_rocks import COAST_ROCKS  # noqa: E402

BUILDINGS.update(COAST_ROCKS)

# Desert Oasis Town (#272): Fortified Tower House (#284)
from village.desert_kasbah import DESERT_KASBAH  # noqa: E402

BUILDINGS.update(DESERT_KASBAH)

# Coastal Fishing Village (#251): Sea Shrine (#267), Stilt House (#268), Harbor Warehouse (#269)
from village.coast_shore import COAST_SHORE  # noqa: E402

BUILDINGS.update(COAST_SHORE)

# Royal Capital (#209): Grand Townhouse (#214), Row-House Terrace (#215)
from village.capital_houses import CAPITAL_HOUSES  # noqa: E402

BUILDINGS.update(CAPITAL_HOUSES)

# Royal Capital (#209): Cathedral (#213)
from village.capital_cathedral import CAPITAL_CATHEDRAL  # noqa: E402

BUILDINGS.update(CAPITAL_CATHEDRAL)

# Royal Capital (#209): Guildhall (#216)
from village.capital_civic import CAPITAL_CIVIC  # noqa: E402

BUILDINGS.update(CAPITAL_CIVIC)

# Japan-Inspired Village (#230): Thatched Farmhouse (#231), on the curved hip-and-gable roof kit (#136)
from village.jp_farmhouse import JP_FARMHOUSE  # noqa: E402

BUILDINGS.update(JP_FARMHOUSE)

# Royal Capital (#209): Triumphal Arch (#226)
from village.capital_arch import CAPITAL_ARCH  # noqa: E402

BUILDINGS.update(CAPITAL_ARCH)

# Royal Capital (#209): Fountain Plaza (#225)
from village.capital_fountain import CAPITAL_FOUNTAIN  # noqa: E402

BUILDINGS.update(CAPITAL_FOUNTAIN)

# Royal Capital (#209): City Jail (#228)
from village.capital_jail import CAPITAL_JAIL  # noqa: E402

BUILDINGS.update(CAPITAL_JAIL)

# Royal Capital (#209): Academy Mage Tower (#223)
from village.capital_mage_tower import CAPITAL_MAGE_TOWER  # noqa: E402

BUILDINGS.update(CAPITAL_MAGE_TOWER)

# Royal Capital (#209): Market Hall (#224)
from village.capital_market_hall import CAPITAL_MARKET_HALL  # noqa: E402

BUILDINGS.update(CAPITAL_MARKET_HALL)

# Japan-Inspired Village (#230): Teahouse (#238)
from village.jp_teahouse import JP_TEAHOUSE  # noqa: E402

BUILDINGS.update(JP_TEAHOUSE)

# Japan-Inspired Village (#230): Temple Bell Tower (#243)
from village.jp_bell_tower import JP_BELL_TOWER  # noqa: E402

BUILDINGS.update(JP_BELL_TOWER)

# Japan-Inspired Village (#230): Fishing Hut and Net Racks (#248)
from village.jp_fishing_hut import JP_FISHING_HUT  # noqa: E402

BUILDINGS.update(JP_FISHING_HUT)

# Japan-Inspired Village (#230): Road Checkpoint (#250)
from village.jp_checkpoint import JP_CHECKPOINT  # noqa: E402

BUILDINGS.update(JP_CHECKPOINT)

# Japan-Inspired Village (#230): Shrine Gate (#234)
from village.jp_gate import JP_GATE  # noqa: E402

BUILDINGS.update(JP_GATE)

# Japan-Inspired Village (#230): Stone Lantern Garden (#249)
from village.jp_lantern_garden import JP_LANTERN_GARDEN  # noqa: E402

BUILDINGS.update(JP_LANTERN_GARDEN)

# Japan-Inspired Village (#230): Plastered Storehouse (#241)
from village.jp_storehouse import JP_STOREHOUSE  # noqa: E402

BUILDINGS.update(JP_STOREHOUSE)

# Japan-Inspired Village (#230): Shop with Curtains (#245)
from village.jp_shop import JP_SHOP  # noqa: E402

BUILDINGS.update(JP_SHOP)

# Japan-Inspired Village (#230): Arched Bridge (#244)
from village.jp_arched_bridge import JP_ARCHED_BRIDGE  # noqa: E402

BUILDINGS.update(JP_ARCHED_BRIDGE)

# Japan-Inspired Village (#230): Shrine (#233)
from village.jp_shrine import JP_SHRINE  # noqa: E402

BUILDINGS.update(JP_SHRINE)

# Japan-Inspired Village (#230): Merchant Townhouse (#232)
from village.jp_townhouse import JP_TOWNHOUSE  # noqa: E402

BUILDINGS.update(JP_TOWNHOUSE)

# Mountain Stone Town (#167): Stone Cistern (#187)
from village.mtn_cistern import MTN_CISTERN  # noqa: E402

BUILDINGS.update(MTN_CISTERN)

# Japan-Inspired Village (#230): Warrior's Residence (#246)
from village.jp_samurai_residence import JP_SAMURAI_RESIDENCE  # noqa: E402

BUILDINGS.update(JP_SAMURAI_RESIDENCE)

# Japan-Inspired Village (#230): Castle Keep (#237)
from village.jp_castle_keep import JP_CASTLE_KEEP  # noqa: E402

BUILDINGS.update(JP_CASTLE_KEEP)

# Japan-Inspired Village (#230): Rice-Wine Brewery (#242)
from village.jp_brewery import JP_BREWERY  # noqa: E402

BUILDINGS.update(JP_BREWERY)
# Japan-Inspired Village (#230): Bathhouse (#240)
from village.jp_bathhouse import JP_BATHHOUSE  # noqa: E402

BUILDINGS.update(JP_BATHHOUSE)
# Japan-Inspired Village (#230): Training Hall (#247)
from village.jp_dojo import JP_DOJO  # noqa: E402

BUILDINGS.update(JP_DOJO)
# Japan-Inspired Village (#230): Inn (#239)
from village.jp_inn import JP_INN  # noqa: E402

BUILDINGS.update(JP_INN)
# Japan-Inspired Village (#230): Temple Main Hall (#235)
from village.jp_temple_hall import JP_TEMPLE_HALL  # noqa: E402

BUILDINGS.update(JP_TEMPLE_HALL)
# Japan-Inspired Village (#230): Three-Storey Pagoda (#236)
from village.jp_pagoda import JP_PAGODA  # noqa: E402

BUILDINGS.update(JP_PAGODA)

# Royal Capital (#209): City Barracks (#220)
from village.capital_barracks import CAPITAL_BARRACKS  # noqa: E402

BUILDINGS.update(CAPITAL_BARRACKS)

# Royal Capital (#209): Grand Inn (#229)
from village.capital_grand_inn import CAPITAL_GRAND_INN  # noqa: E402

BUILDINGS.update(CAPITAL_GRAND_INN)

# Royal Capital (#209): Royal Stables (#227)
from village.capital_royal_stables import CAPITAL_ROYAL_STABLES  # noqa: E402

BUILDINGS.update(CAPITAL_ROYAL_STABLES)

# Royal Capital (#209): Playhouse (#222)
from village.capital_playhouse import CAPITAL_PLAYHOUSE  # noqa: E402

BUILDINGS.update(CAPITAL_PLAYHOUSE)

# Royal Capital (#209): Noble's Manor (#221)
from village.capital_manor import CAPITAL_MANOR  # noqa: E402

BUILDINGS.update(CAPITAL_MANOR)

# Desert Oasis Town (#272): Ruined Desert Temple (#291)
from village.desert_ruin import DESERT_RUIN  # noqa: E402

BUILDINGS.update(DESERT_RUIN)

# Forest Treetop Village (#314): Waterfall Bathhouse (#327)
from village.forest_waterfall import FOREST_WATERFALL  # noqa: E402

BUILDINGS.update(FOREST_WATERFALL)

# Desert Oasis Town (#272): Governor's Palace (#289)
from village.desert_palace import DESERT_PALACE  # noqa: E402

BUILDINGS.update(DESERT_PALACE)

# Fallen City and Sewers (#2619), batch 1: Ruined Townhouse (#2620), Burned-Out Shop (#2621), Shattered Tower (#2622)
from village.ruin_houses import RUIN_HOUSES  # noqa: E402

BUILDINGS.update(RUIN_HOUSES)

# Fallen City and Sewers (#211), batch 2: Broken Keep (#212), Sunken Library (#213), Drained Bathhouse (#214),
# Ruined Amphitheater (#215)
from village.ruin_civic import RUIN_CIVIC  # noqa: E402

BUILDINGS.update(RUIN_CIVIC)

# Fallen City and Sewers (#211), batch 3: Fallen Temple (#216), Broken Statue Plaza (#217), Plundered Tomb Row (#218)
from village.ruin_sacred import RUIN_SACRED  # noqa: E402

BUILDINGS.update(RUIN_SACRED)

# Fallen City and Sewers (#211), batch 5: Scavengers' Camp (#223)
from village.ruin_survivors import RUIN_SURVIVORS  # noqa: E402

BUILDINGS.update(RUIN_SURVIVORS)

# Underdark Cavern City (#99), batch 1: Stalagmite House (#100), Fungus Farm (#101), Noble House Spire (#102)
from village.ud_homes import UD_HOMES  # noqa: E402

BUILDINGS.update(UD_HOMES)

from village.ud_kit import filled  # noqa: E402

# Underdark Cavern City (#99), batch 2: Spider Temple (#103), Sorcerers' Academy (#104)
from village.ud_temple import UD_TEMPLE  # noqa: E402

BUILDINGS.update(filled(UD_TEMPLE))

# Underdark Cavern City (#99), batch 3: Cavern Bazaar (#105), Spider-Silk Weaver (#106), Glowcap Tavern (#107)
from village.ud_market import UD_MARKET  # noqa: E402

BUILDINGS.update(filled(UD_MARKET))

# Underdark Cavern City (#99), batch 4: Magma Forge (#108), Ore Lift and Crusher (#109), Deep-Dwarf Barracks (#110)
from village.ud_deepworks import UD_DEEPWORKS  # noqa: E402

BUILDINGS.update(filled(UD_DEEPWORKS))

# Underdark Cavern City (#99), batch 5: Cavern Gatehouse (#111), Cavern Wall (#112), Watch Spire (#113)
from village.ud_defense import UD_DEFENSE  # noqa: E402

BUILDINGS.update(filled(UD_DEFENSE))

# Underdark Cavern City (#99), batch 6: Chasm Web Bridge (#114), Natural Stone Span (#115), Underground Lake Dock (#116)
from village.ud_crossings import UD_CROSSINGS  # noqa: E402

BUILDINGS.update(filled(UD_CROSSINGS))

# Underdark Cavern City (#99), batch 7: Cave Lizard Stable (#117), Prison Pits (#118), Crystal Garden (#119)
from village.ud_outskirts import UD_OUTSKIRTS  # noqa: E402

BUILDINGS.update(filled(UD_OUTSKIRTS))

# Jungle Temple City (#120), batch 1: Step Pyramid (#121), Sun Altar Platform (#122), Star Observatory (#123)
from village.jungle_pyramid import JUNGLE_PYRAMID  # noqa: E402

BUILDINGS.update(filled(JUNGLE_PYRAMID))

# Jungle Temple City (#120), batch 2: Ball Court (#124), Ruler's Palace (#125), Trophy Skull Rack (#126)
from village.jungle_ceremonial import JUNGLE_CEREMONIAL  # noqa: E402

BUILDINGS.update(filled(JUNGLE_CEREMONIAL))

# Jungle Temple City (#120), batch 3: Thatched Pole House (#127), Clan Longhouse (#128), Canopy Shelter (#129)
from village.jungle_homes import JUNGLE_HOMES  # noqa: E402

BUILDINGS.update(filled(JUNGLE_HOMES))

# Jungle Temple City (#120), batch 4: Plaza Market (#130), Cacao House (#131), Featherworker's Workshop (#132)
from village.jungle_market import JUNGLE_MARKET  # noqa: E402

BUILDINGS.update(filled(JUNGLE_MARKET))

# Jungle Temple City (#120), batch 5: Sacred Sinkhole (#133), Liana Bridge (#134), River Canoe Landing (#135)
from village.jungle_water import JUNGLE_WATER  # noqa: E402

BUILDINGS.update(filled(JUNGLE_WATER))

# Jungle Temple City (#120), batch 6: Jaguar Gate (#136), Jungle Watch Platform (#137), Spirit-Healer's Hut (#138)
from village.jungle_defense import JUNGLE_DEFENSE  # noqa: E402

BUILDINGS.update(filled(JUNGLE_DEFENSE))

# Steppe Nomad Camp (#162), batch 1: Family Felt Tent (#163), Herder's Small Tent (#164), Khan's Great Tent (#165)
from village.steppe_tents import STEPPE_TENTS  # noqa: E402

BUILDINGS.update(filled(STEPPE_TENTS))

# Steppe Nomad Camp (#162), batch 2: Rolling Tent Wagon (#166), Supply Cart Circle (#167)
from village.steppe_wagons import STEPPE_WAGONS  # noqa: E402

BUILDINGS.update(filled(STEPPE_WAGONS))

# Jungle Temple City (#120), batch 7: Overgrown Lost Temple (#139), Colossal Stone Head (#140)
from village.jungle_ruins import JUNGLE_RUINS  # noqa: E402

BUILDINGS.update(filled(JUNGLE_RUINS))

# Steppe Nomad Camp (#162), batch 4: Horn-Bow Maker (#177), Field Forge (#178), Mare's Milk Dairy (#179), Felt-Making Yard (#180)
from village.steppe_crafts import STEPPE_CRAFTS  # noqa: E402

BUILDINGS.update(filled(STEPPE_CRAFTS))

# Steppe Nomad Camp (#162), batch 3: Horse Lines (#168), Horse Corral (#175), Saddler's Tent (#176)
from village.steppe_horses import STEPPE_HORSES  # noqa: E402

BUILDINGS.update(filled(STEPPE_HORSES))

# Steppe Nomad Camp (#162), batch 5: Sky Cairn Shrine (#181), Sky Shaman's Tent (#182), Chieftain's Burial Mound (#183)
from village.steppe_spirit import STEPPE_SPIRIT  # noqa: E402

BUILDINGS.update(filled(STEPPE_SPIRIT))

# Steppe Nomad Camp (#162), batch 6: Festival Ring (#184), Caravan Trade Tent (#185), Camp Kitchen (#186)
from village.steppe_gathering import STEPPE_GATHERING  # noqa: E402

BUILDINGS.update(filled(STEPPE_GATHERING))

# Steppe Nomad Camp (#162), batch 7: Eagle Lookout (#188), Stake Wall and Gate (#187)
from village.steppe_defense import STEPPE_DEFENSE  # noqa: E402

BUILDINGS.update(filled(STEPPE_DEFENSE))

# Infernal Citadel (#229), batch 1: Fanged Gatehouse (#230), Citadel Wall Segments (#231), Archdevil's Throne Hall (#232)
from village.hell_citadel import HELL_CITADEL  # noqa: E402

BUILDINGS.update(filled(HELL_CITADEL))

# Infernal Citadel (#229), batch 2: Bone Spire (#233), Summoning Tower (#235), Infernal Obelisk (#236)
from village.hell_towers import HELL_TOWERS  # noqa: E402

BUILDINGS.update(filled(HELL_TOWERS))

# Infernal Citadel (#229), batch 3: Soul Prison (#237), Hall of Torment (#238), Blood Arena (#239)
from village.hell_punishment import HELL_PUNISHMENT  # noqa: E402

BUILDINGS.update(filled(HELL_PUNISHMENT))

# Infernal Citadel (#229), batch 4: Soul Forge (#240), War Machine Yard (#241), Contract Archive (#242)
from village.hell_industry import HELL_INDUSTRY  # noqa: E402

BUILDINGS.update(filled(HELL_INDUSTRY))

# Infernal Citadel (#229), batch 5: Legion Barracks (#243), Brimstone Tavern (#244), Fiends' Bazaar (#245)
from village.hell_life import HELL_LIFE  # noqa: E402

BUILDINGS.update(filled(HELL_LIFE))

# Infernal Citadel (#229), batch 6: Altar of Flame (#246), Planar Gate (#247)
from village.hell_sacred import HELL_SACRED  # noqa: E402

BUILDINGS.update(filled(HELL_SACRED))

# Infernal Citadel (#229), batch 7: Chain Bridge over Lava (#248), Ash-Waste Hovels (#249), Lava Pool and Vents (#250)
from village.hell_terrain import HELL_TERRAIN  # noqa: E402

BUILDINGS.update(filled(HELL_TERRAIN))

# Fallen City and Sewers (#211), batch 4: Aqueduct (#219), Collapsed Bridge (#220), City Wall (#222)
from village.ruin_works import RUIN_WORKS  # noqa: E402

BUILDINGS.update(filled(RUIN_WORKS))

# Fallen City and Sewers (#211), batch 6: Sewer Tiles (#225, #226), Sewer Cistern Hall (#227), Black Market (#228)
from village.ruin_sewer import RUIN_SEWER  # noqa: E402

BUILDINGS.update(filled(RUIN_SEWER))

# Fallen City and Sewers (#211), batch 5: Monster's Lair (#224)
from village.ruin_lair import RUIN_LAIR  # noqa: E402

BUILDINGS.update(RUIN_LAIR)

# Ethereal Mist Village (#1496), batch 1: Mist Cottage (#1497), Veil-Weaver's House (#1498), Fading Manor (#1499)
from village.eth_homes import ETH_HOMES  # noqa: E402

BUILDINGS.update(filled(ETH_HOMES))

# Ethereal Mist Village (#1496), batch 3: Spirit Well (#1505), Temple of Dreams (#1504), Ancestors' Garden (#1506)
from village.eth_sacred import ETH_SACRED  # noqa: E402

BUILDINGS.update(filled(ETH_SACRED))

# Ethereal Mist Village (#1496), batch 4: Dreamers' Inn (#1509), Night Market (#1507), Memory Seller's Shop (#1508)
from village.eth_trade import ETH_TRADE  # noqa: E402

BUILDINGS.update(filled(ETH_TRADE))

# Ethereal Mist Village (#1496), batch 5: Star-Lantern Maker (#1511), Library of Unwritten Books (#1512), Crystal Works (#1510)
from village.eth_crafts import ETH_CRAFTS  # noqa: E402

BUILDINGS.update(filled(ETH_CRAFTS))

# Ethereal Mist Village (#1496), batch 2: Stargazer's Spire (#1500), Silent Bell Tower (#1502), Wayfinder Beacon (#1503)
from village.eth_spires import ETH_SPIRES  # noqa: E402

BUILDINGS.update(filled(ETH_SPIRES))

# Ethereal Mist Village (#1496), batch 6: Mist Bridge (#1513), Astral Dock (#1514), Veil Gate (#1515)
from village.eth_crossings import ETH_CROSSINGS  # noqa: E402

BUILDINGS.update(filled(ETH_CROSSINGS))

# River Trading Post (#1518), batch 1: Trading House (#1519), River Warehouse (#1520), Wharf Segments (#1521)
from village.river_post import RIVER_POST  # noqa: E402

BUILDINGS.update(filled(RIVER_POST))

# River Trading Post (#1518), batch 2: Moored Keelboat (#1522), Boatyard (#1524), Floating Gaming House (#1525)
from village.river_boats import RIVER_BOATS  # noqa: E402

BUILDINGS.update(filled(RIVER_BOATS))

# River Trading Post (#1518), batch 3: Wagon Ferry (#1526), Lift Bridge (#1527), River Lock (#1528)
from village.river_crossing import RIVER_CROSSING  # noqa: E402

BUILDINGS.update(filled(RIVER_CROSSING))

# River Trading Post (#1518), batch 4: Auction Yard (#1529), Fur Trader's Store (#1530), Weigh House (#1531)
from village.river_trade import RIVER_TRADE  # noqa: E402

BUILDINGS.update(filled(RIVER_TRADE))

# River Trading Post (#1518), batch 5: Boatmen's Inn (#1532), Porters' Bunkhouse (#1533), Open Cookhouse (#1534)
from village.river_lodging import RIVER_LODGING  # noqa: E402

BUILDINGS.update(filled(RIVER_LODGING))

# River Trading Post (#1518), batch 6: River Sawmill (#1535), Treadwheel Crane (#1536)
from village.river_works import RIVER_WORKS  # noqa: E402

BUILDINGS.update(filled(RIVER_WORKS))

# River Trading Post (#1518), batch 7: River Spirit's Shrine (#1538), Stockade Gate and Walls (#1539)
from village.river_outskirts import RIVER_OUTSKIRTS  # noqa: E402

BUILDINGS.update(filled(RIVER_OUTSKIRTS))

# Ethereal Mist Village (#1496), batch 7: Drifting Isle (#1516), Phase-Spider Ruin (#1517)
from village.eth_outskirts import ETH_OUTSKIRTS  # noqa: E402

BUILDINGS.update(filled(ETH_OUTSKIRTS))

# Clockwork Artificer Town (#1603), batch 1: Tinker's House (#1604), Stacked Flats (#1605), Inventor's Manor (#1606)
from village.cog_homes import COG_HOMES  # noqa: E402

BUILDINGS.update(filled(COG_HOMES))

# Clockwork Artificer Town, batch 2: Great Clock Hall (#1607), Artificers' Academy (#1608), Orrery Observatory (#1609)
from village.cog_civic import COG_CIVIC  # noqa: E402

BUILDINGS.update(filled(COG_CIVIC))

# Clockwork Artificer Town, batch 3: Brass Foundry (#1610), Automaton Works (#1611), Alchemist's Laboratory (#1612)
from village.cog_industry import COG_INDUSTRY  # noqa: E402

BUILDINGS.update(filled(COG_INDUSTRY))

# Clockwork Artificer Town, batch 4: Boiler House (#1613), Lightning Tower (#1614), Water Tower (#1615)
from village.cog_power import COG_POWER  # noqa: E402

BUILDINGS.update(filled(COG_POWER))

# Clockwork Artificer Town, batch 5: Piston and Pint Tavern (#1616), Gadget Shop (#1617), Message-Tube Office (#1618)
from village.cog_trade import COG_TRADE  # noqa: E402

BUILDINGS.update(filled(COG_TRADE))

# Clockwork Artificer Town, batch 6: Airship Dock (#1619), Tram Station (#1620), Raised Rail (#1621), Raised Rail, Curve
# (#1621)
from village.cog_transport import COG_TRANSPORT  # noqa: E402

BUILDINGS.update(filled(COG_TRANSPORT))

# Clockwork Artificer Town, batch 7: Cog Gate (#1622), Scrapyard (#1623)
from village.cog_defense import COG_DEFENSE  # noqa: E402

BUILDINGS.update(filled(COG_DEFENSE))

# Feywild Court (#1582), batch 1: Teapot House (#1584), Bellflower Cottage (#1583), Acorn Row (#1585)
from village.fey_homes import FEY_HOMES  # noqa: E402

BUILDINGS.update(filled(FEY_HOMES))

# Feywild Court (#1582), batch 2: Summer Hall (#1586), Winter Throne (#1587), Revel Ring (#1588)
from village.fey_court import FEY_COURT  # noqa: E402

BUILDINGS.update(filled(FEY_COURT))

# Feywild Court (#1582), batch 3: Hut on Bird Legs (#1589), Fey Crossing (#1590), Wishing Pool (#1591)
from village.fey_magic import FEY_MAGIC  # noqa: E402

BUILDINGS.update(filled(FEY_MAGIC))

# Feywild Court (#1582), batch 7: Leaf Bridge (#1601), Hedge Maze (#1602)
from village.fey_wilds import FEY_WILDS  # noqa: E402

BUILDINGS.update(filled(FEY_WILDS))

# Feywild Court (#1582), batch 4: Goblin Market (#1592), Upside-Down Tavern (#1593), Moonbeam Tailor (#1594)
from village.fey_trade import FEY_TRADE  # noqa: E402

BUILDINGS.update(filled(FEY_TRADE))

# Feywild Court (#1582), batch 6: Thorn Gate (#1598), Thorn Wall and its corner (#1599), Toadstool Watchtower (#1600)
from village.fey_defense import FEY_DEFENSE  # noqa: E402

BUILDINGS.update(filled(FEY_DEFENSE))

# Feywild Court (#1582), batch 5: Gingerbread Cottage (#1595), Baroness's Sugar Hall (#1596), Confectioner's Kitchen
# (#1597)
from village.fey_candy import FEY_CANDY  # noqa: E402

BUILDINGS.update(filled(FEY_CANDY))

# Island Fortress (#1540), batch 1: Sea Gate (#1541), Sea Wall Segments (#1542), Round Bastion (#1543)
from village.isle_walls import ISLE_WALLS  # noqa: E402

BUILDINGS.update(filled(ISLE_WALLS))

# Island Fortress (#1540), batch 2: Sea Keep (#1544), Castellan's House (#1545), Storm Chapel (#1546)
from village.isle_keep import ISLE_KEEP  # noqa: E402

BUILDINGS.update(filled(ISLE_KEEP))

# Island Fortress (#1540), batch 3: Galley Shed (#1547), Harbor Chain Tower (#1548), Cliff Landing (#1549)
from village.isle_harbor import ISLE_HARBOR  # noqa: E402

BUILDINGS.update(filled(ISLE_HARBOR))

# Island Fortress (#1540), batch 4: Garrison Barracks (#1550), Armory (#1551), Mess Hall and Kitchen (#1552)
from village.isle_garrison import ISLE_GARRISON  # noqa: E402
from village.isle_mess import ISLE_MESS  # noqa: E402

BUILDINGS.update(filled(ISLE_GARRISON))
BUILDINGS.update(filled(ISLE_MESS))

# Island Fortress (#1540), batch 5: Ballista Tower (#1553), Signal Tower (#1554), Causeway Drawbridge (#1555)
from village.isle_defense import ISLE_DEFENSE  # noqa: E402

BUILDINGS.update(filled(ISLE_DEFENSE))

# Island Fortress (#1540), batch 6: Rain Cistern (#1556), Siege Storehouse (#1557), Fortress Smithy (#1558)
from village.isle_stores import ISLE_STORES  # noqa: E402

BUILDINGS.update(filled(ISLE_STORES))

# Island Fortress (#1540), batch 7: Tidal Dungeon (#1559), Outlying Sea Stack (#1560)
from village.isle_depths import ISLE_DEPTHS  # noqa: E402

BUILDINGS.update(filled(ISLE_DEPTHS))

# Sunken Reef Town (#1561), batch 1: Living Coral House (#1563), Nautilus Villa (#1564)
from village.reef_homes import REEF_HOMES  # noqa: E402

BUILDINGS.update(filled(REEF_HOMES))

# Sunken Reef Town (#1561), batch 2: Pearl Vault (#1567), Sea Ruler's Palace (#1565), Temple of the Tides (#1566)
from village.reef_palace import REEF_PALACE  # noqa: E402

BUILDINGS.update(filled(REEF_PALACE))

# Sunken Reef Town (#1561), batch 3: Coral Market (#1568), Air Bell Inn (#1569), Sea Witch's Apothecary (#1570)
from village.reef_trade import REEF_TRADE  # noqa: E402

BUILDINGS.update(filled(REEF_TRADE))

# Sunken Reef Town (#1561), batch 4: Vent Forge (#1571), Oyster Beds (#1572), Kelp Farm (#1573)
from village.reef_crafts import REEF_CRAFTS  # noqa: E402

BUILDINGS.update(filled(REEF_CRAFTS))

# Sunken Reef Town (#1561), batch 5: Whalebone Gate (#1574), Reef Wall Segments (#1575), Watch Spire (#1576)
from village.reef_defense import REEF_DEFENSE  # noqa: E402

BUILDINGS.update(filled(REEF_DEFENSE))

# Sunken Reef Town (#1561), batch 6: Sea-Horse Stable (#1577), Shark Arena (#1578)
from village.reef_beasts import REEF_BEASTS  # noqa: E402

BUILDINGS.update(filled(REEF_BEASTS))

# Sunken Reef Town (#1561), batch 7: Trench Lair (#1581), Drowned Colossus (#1579), Sunken Ship (#1580)
from village.reef_wilds import REEF_WILDS  # noqa: E402

BUILDINGS.update(filled(REEF_WILDS))

# Goblinoid War Camp (#189), batch 3: Hobgoblin Command Tent (#196), Barracks Tent Row (#197), Training Yard (#198)
from village.war_discipline import WAR_DISCIPLINE  # noqa: E402

BUILDINGS.update(WAR_DISCIPLINE)

# Goblinoid War Camp (#189), batch 4: War Forge (#199)
from village.war_smithy import WAR_SMITHY  # noqa: E402

BUILDINGS.update(WAR_SMITHY)

# Goblinoid War Camp (#189), batch 1: Warchief's Hall (#190), Orc Longhut (#191), Ogre's Den (#192)
from village.war_halls import WAR_HALLS  # noqa: E402

BUILDINGS.update(WAR_HALLS)

# Goblinoid War Camp (#189), batch 2: Goblin Hovel Cluster (#193), Goblin Warren Entrance (#194), Wolf and Worg Pens (#195)
from village.war_goblins import WAR_GOBLINS  # noqa: E402

BUILDINGS.update(WAR_GOBLINS)

# Goblinoid War Camp (#189), batch 4: Siege Workshop (#200), Grog Pit (#201)
from village.war_industry import WAR_INDUSTRY  # noqa: E402

BUILDINGS.update(WAR_INDUSTRY)

# Goblinoid War Camp (#189), batch 5: Prisoner Cages (#202)
from village.war_prisoners import WAR_PRISONERS  # noqa: E402

BUILDINGS.update(WAR_PRISONERS)

# Goblinoid War Camp (#189): Fighting Pit (#203), War-God's Shrine (#204), Bone Shaman's Hut (#205)
from village.war_arena import WAR_ARENA  # noqa: E402
from village.war_ritual import WAR_RITUAL  # noqa: E402

BUILDINGS.update(WAR_ARENA)
BUILDINGS.update(WAR_RITUAL)

# Goblinoid War Camp (#189), batch 7: Spiked War Gate (#207), Spike Wall Segments (#208), Rickety Watchtower (#209)
from village.war_defense import WAR_DEFENSE  # noqa: E402

BUILDINGS.update(WAR_DEFENSE)

# Goblinoid War Camp (#189), batch 7: Plunder Store (#210)
from village.war_loot import WAR_LOOT  # noqa: E402

BUILDINGS.update(WAR_LOOT)

# Model key under every ground piece that does not carry one yet (#1240). Keep this last.
from village.vkit_terrain import engraved  # noqa: E402

# Haunted Gothic Town (#141), batch 1: Crooked House (#142), Shuttered Row Houses (#143), Undertaker's Shop (#144)
from village.gothic_homes import GOTHIC_HOMES  # noqa: E402

BUILDINGS.update(GOTHIC_HOMES)

# Haunted Gothic Town (#141), batches 2 and 3: Vampire's Manor (#145), Ruined Castle Tower (#146), Desecrated Church (#147)
from village.gothic_manor import GOTHIC_MANOR  # noqa: E402
from village.gothic_church import GOTHIC_CHURCH  # noqa: E402

BUILDINGS.update(GOTHIC_MANOR)
BUILDINGS.update(GOTHIC_CHURCH)

# Haunted Gothic Town (#141), batches 4 and 5: Plague Doctor's House (#152), Laboratory (#153), Clock Tower (#154), Wax Works (#155)
from village.gothic_industry import GOTHIC_INDUSTRY  # noqa: E402

BUILDINGS.update(GOTHIC_INDUSTRY)

# Haunted Gothic Town (#141), batch 6: Iron Town Gate (#156)
from village.gothic_defense import GOTHIC_DEFENSE  # noqa: E402

BUILDINGS.update(GOTHIC_DEFENSE)

# Haunted Gothic Town (#141), batch 3: Crypt and Catacomb (#148)
from village.gothic_crypt import GOTHIC_CRYPT  # noqa: E402

BUILDINGS.update(GOTHIC_CRYPT)
# Haunted Gothic Town (#141), batch 6: Covered Bridge (#157), Lamplit Street (#158)
from village.gothic_streets import GOTHIC_STREETS  # noqa: E402

BUILDINGS.update(GOTHIC_STREETS)

# Haunted Gothic Town (#141), batch 7: Fortune Teller's Wagon (#159), Hanging Tree (#160), Blighted Farm (#161)
from village.gothic_outskirts import GOTHIC_OUTSKIRTS  # noqa: E402

BUILDINGS.update(GOTHIC_OUTSKIRTS)

# Haunted Gothic Town (#141), batch 3: Graveyard Segments (#149); batch 4: Gallows Square (#150), Black Raven Inn (#151)
from village.gothic_yard import GOTHIC_YARD  # noqa: E402
from village.gothic_town import GOTHIC_TOWN  # noqa: E402

BUILDINGS.update(GOTHIC_YARD)
BUILDINGS.update(GOTHIC_TOWN)

BUILDINGS.update(engraved(BUILDINGS))


# /// mesh_viewer
# {"path": "dnd-minis/src/village/buildings.py",
#  "items": [
#   {"id": "village:cottage", "name": "Thatched Cottage", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "cottage",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:forge", "name": "Blacksmith Forge", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "forge",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:general_store", "name": "General Store", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "store",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:market_stall", "name": "Market Stall", "kind": "building", "grid_w": 2, "grid_h": 1, "function": "market_stall",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:tavern", "name": "Tavern / Inn", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "tavern",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:temple", "name": "Temple / Shrine", "kind": "building", "grid_w": 2, "grid_h": 3, "function": "temple",
#    "tags": {
#     "environment": ["temple", "urban"],
#     "set": ["rustic"]}},
#   {"id": "village:watchtower", "name": "Watchtower", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "watchtower",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}},
#   {"id": "village:well", "name": "Well", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "well",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
