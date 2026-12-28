"""Draft of Rust models from the building files of `dnd-minis/src/village/`. Used by `port.py draft FILE`.

One run translates the builders of one or more files with all the helpers they reach. A helper that one builder uses goes into
that model's file, one that several use into the kit of its Python file (HOME). KIT lists what Rust has already: add a line when
you port one. Types come from `tracetypes_buildings.py`; expressions are typed from there on. What cannot be translated becomes a
TODO comment with the Python code.

KIT: (module, name): "path name:TYPE=default ... -> TYPE". TYPE as in `tracetypes_buildings.py`, `N3` for ("N", 3), `L:N3` list of points,
`O:I` optional, `U` index or count (usize). `cfg` stands for itself."""
import ast
import io
import os
import re
import tokenize
from collections import namedtuple

import tracetypes_buildings as tt

HOME = {"ud_kit": "underdark", "ud_deepworks": "deepworks", "ud_defense": "cavern", "ud_crossings": "cavern", "ud_market": "cavern", "ud_homes": "cavern",
        "ud_outskirts": "cavern", "ud_temple": "cavern", "ruin_kit": "ruin", "ruin_houses": "ruin_props", "ruin_civic": "ruin_props", "ruin_sacred": "ruin_props", "ruin_sewer": "sewer",
        "ruin_works": "rampart", "jungle_defense": "jungle", "jungle_market": "jungle", "jungle_water": "jungle", "jungle_kit": "jungle", "jungle_homes": "jungle", "jungle_ceremonial": "jungle", "jungle_pyramid": "jungle",
        "arctic_kit": "arctic_village", "arctic_dome": "arctic_village", "arctic_halls": "arctic_village", "arctic_stores": "arctic_village", "arctic_logs": "arctic_village",
        "arctic_lodges": "arctic_village", "arctic_works": "arctic_walls", "arctic_outer": "arctic_shore", "stilts": "village_props", "desert_kit": "desert", "desert_water": "desert",
        "mtn_beacon": "mountain", "mtn_cliff": "mountain", "mtn_terrace": "mountain", **{"swamp_" + q: "swamp" for q in ("dock", "palisade", "tower", "trade", "tree", "walks", "water", "witch")},
        **{q: "rustic_village" for q in ("bakery", "brewhouse", "butcher", "carpenter", "chapel", "cooper", "farmyard", "healer", "pottery", "stable", "tannery", "tollbridge", "village_hall", "weaver")}, **{"coast_" + q: "coast" for q in ("kit", "harbor", "market", "rocks", "shore", "trade", "yard")}, "swamp_tavern": "swamp", "swamp_works": "swamp"}


class Homes(dict):
    """Every other file of the folder but the vkit files is a kit of its own name; vkit has long been ported, see KIT."""
    def __contains__(self, m): return not m.startswith("vkit") and os.path.isfile(os.path.join(VILLAGE, m + ".py"))
    def __missing__(self, m): return m


HERE = os.path.dirname(os.path.abspath(__file__))
VILLAGE = os.path.join(os.path.dirname(HERE), "dnd-minis", "src", "village")
HOME = Homes(HOME)
BOX = "x0:F x1:F y0:F y1:F z0:F z1:F -> M"
KIT = {
    ("vkit", "box"): "village::bx " + BOX,
    ("vkit", "walls"): "village_walls::walls cfg w:F d:F hw:F faces:FACES style:S rng:R plinth:F=0.0 chamfer:F=0.0 t:F=2.4 floor:F=2.0 -> M",
    ("vkit", "floor_flags"): "village_walls::floor_flags w:F d:F z:F rng:R t:F=2.4 size:F=5.0 -> M",
    ("vkit", "shell"): "village_walls::shell w:F d:F hw:F t:F=2.4 floor:F=2.0 chamfer:F=0.0 -> M",
    ("vkit", "lip_frame"): "village_walls::lip_frame w:F d:F z_top:F depth:F t:F=2.4 width:F=1.6 chamfer:F=0.0 -> M",
    ("vkit", "clapboard_texture"): "village_walls::clapboard_texture L:F z0:F z1:F rng:R board:F=3.0 -> M",
    ("vkit", "timber_texture"): "village_walls::timber_texture cfg L:F z0:F z1:F cuts:L:M rng:R -> M",
    ("vkit", "opening_cut"): "village_walls::opening_cut cfg o:OPENREF t:F=2.4 -> M",
    ("vkit", "opening_dress"): "village_walls::opening_dress cfg o:OPENREF style:S t:F=2.4 -> M",
    ("vkit", "roof_rows"): "village_walls::roof_rows cfg length:F slope_len:F kind:S rng:R row:O:F=None -> M",
    ("vkit", "_brace"): "village_walls::brace xa:F za:F xb:F zb:F bw:F -> M",
    ("vkit", "_grow"): "village_walls::grow cuts:L:M g:F -> L:M",
    ("vkit", "_halfspace_y"): "village_walls::halfspace_y s:F y0:F -> M",
    ("vkit", "clean"): "village::clean m:M min_vol:F=0.5 -> M",
    ("vkit_masonry", "rubble_texture"): "coast::rubble_texture cfg L:F z0:F z1:F rng:R proud:F=0.45 course:N2=(2.8,4.2) length:N2=(3.2,6.5) margin:F=0.2 -> M",
    ("buildings", "barrel"): "village_base::barrel cfg x:F y:F z:F r:F=4.2 h:F=11.0 -> M",
    ("buildings", "anvil"): "village_props::anvil cfg x:F y:F z:F -> M",
    ("coast_kit", "shingle_plate"): "coast::shingle_plate cfg hx:F hy:F rng:R keep_out:M n:O:I=None -> M",
    ("coast_kit", "rubble_walls"): "coast::rubble_walls cfg w:F d:F hw:F faces:FACES rng:R t:F=2.4 floor:F=2.0 -> M",
    ("coast_kit", "wall_net"): "coast::wall_net cfg u0:F u1:F z0:F z1:F rng:R floats:B=True -> M",
    ("coast_harbor", "_glass_float"): "coast::resin_float cfg x:F y:F z:F -> M",
    ("coast_harbor", "glass_float"): "coast::resin_float cfg x:F y:F z:F -> M",
    ("coast_yard", "_pebbles"): "coast::pebbles cfg x0:F x1:F y0:F y1:F z:F rng:R keep:M n:I=30 -> M",
    ("coast_rocks", "_stone"): "coast::stone cfg cx:F cy:F cz:F rx:F ry:F rz:F rng:R yaw:O:F=None -> M",
    ("coast_trade", "_barrel"): "village_base::barrel cfg x:F y:F z:F r:F=4.2 h:F=11.0 -> M",
    ("coast_kit", "glass_float"): "coast::glass_float cfg x:F y:F z:F r:F=1.6 -> M",
    ("coast_kit", "lobster_pot"): "coast::lobster_pot cfg L:F=8.0 W:F=5.6 H:F=5.0 rng:SKIP=None -> M",
    ("coast_kit", "pot_stack"): "coast::pot_stack cfg x:F y:F yaw:F=0.0 rng:SKIP=None z:F=2.0 -> M",
    ("coast_kit", "log_pile"): "coast::log_pile cfg x0:F x1:F y0:F y1:F z:F rows:I rng:R -> M",
    ("coast_kit", "chopping_block"): "coast::chopping_block cfg x:F y:F z:F rng:SKIP=None -> M",
    ("coast_kit", "hanging_fish"): "coast::hanging_fish cfg x:F y:F z_top:F L:F=5.6 -> M",
    ("swamp", "_sack"): "swamp::sack cfg x:F y:F z:F r:F rng:SKIP=None -> M",
    ("swamp", "wattle_texture"): "swamp::wattle_texture cfg L:F z0:F z1:F rng:R stake:F=5.0 -> M",
    ("swamp", "_log_x"): "swamp::log_x cfg x0:F x1:F y:F z:F r:F -> M",
    ("swamp", "_window"): "swamp::window cfg face:S u:F z0:F ww:F wh:F w:F d:F -> MM",
    ("swamp", "_doorway"): "swamp::doorway cfg u:F dw:F dh:F w:F d:F mat:B=True post_r:F=1.1 -> MM",
    ("swamp", "_hearth"): "swamp::hearth cfg x:F y:F r:F n:I pot:B=True -> M",
    ("swamp", "_reed_mat"): "swamp::reed_mat cfg x0:F x1:F y0:F y1:F -> M",
    ("swamp", "_ridge_bands"): "swamp::ridge_bands cfg r_top:F xs:L:F r:F=3.4 -> M",
    ("vkit", "cyl_y"): "village::cyl_y cx:F cz:F r:F y0:F y1:F seg:U=48 -> M",
    ("vkit", "cyl_x"): "village::cyl_x cy:F cz:F r:F x0:F x1:F seg:U=48 -> M",
    ("vkit", "rod"): "village::rod a:N3 b:N3 r:F seg:U=24 -> M",
    ("vkit", "U"): "village::union parts:L:M -> M",
    ("vkit", "D"): "village::diff a:M parts:L:M -> M",
    ("vkit", "prism"): "village::prism poly:L:N2 e0:F e1:F -> M",
    ("vkit", "on_face"): "village::on_face m:M face:S w:F d:F -> M",
    ("vkit", "face_len"): "village_walls::face_len face:S w:F d:F -> F",
    ("vkit", "pointed_shape"): "village_walls::pointed_shape cfg u:F z0:F w:F h:F y0:F y1:F grow:F=0.0 seg:O:U=None -> M",
    ("vkit_join", "dogbone_socket"): "village_join::dogbone_socket cfg end:A3 z_top:F depth:F=3.0 bar:F=2.4 r:F=2.2 reach:F=4.0 -> M",
    ("vkit_join", "dogbone_clip"): "village_join::dogbone_clip cfg x:F=0.0 y:F=0.0 z:F=0.0 ang:F=0.0 depth:F=3.0 bar:F=2.4 r:F=2.2 reach:F=4.0 -> M",
    ("ud_kit", "turn"): "underdark::turn m:M x:F y:F ang:F -> M",
    ("ud_kit", "polar"): "underdark::polar x:F y:F r:F ang:F -> N2",
    ("ud_kit", "lathe"): "underdark::lathe cfg prof:L:N2 x:F=0.0 y:F=0.0 z:F=0.0 seg:U=32 -> M",
    ("ud_kit", "ball"): "underdark::ball cfg x:F y:F z:F r:F s:A3=(1,1,1) seg:U=20 -> M",
    ("ud_kit", "rock"): "underdark::rock cfg ops:L:Op h:F=0.3 -> M",
    ("ud_kit", "spire"): "underdark::spire x:F y:F prof:L:N2 seed:I flutes:F=11 amp:F=0.9 lean:N2=(0.0,0.0) -> P",
    ("ud_kit", "cave_plate"): "underdark::cave_plate cfg nx:F ny:F seed:I flat:L:Area=() puddles:L:N4=() spires:L:N4=() ops:VOP=() rough:F=0.7 margin:F=0.2 -> M",
    ("ud_deepworks", "hull"): "village::hull_points pts:L:N3 -> M",
    ("ud_deepworks", "inset"): "underdark::inset r:N4 g:F -> N4",
    ("ud_deepworks", "frustum"): "underdark::frustum a:L:F z0:F b:L:F z1:F -> M",
    ("ud_deepworks", "seat_hole"): "underdark::seat_hole inn:N4 z0:F z1:F g:F=2.2 -> L:M",
    ("ud_deepworks", "seat_plate"): "underdark::seat_plate inn:N4 z:F g:F=2.2 -> M",
    ("ud_deepworks", "lava"): "underdark::lava x0:F x1:F y0:F y1:F z:F rng:R -> M",
    ("ud_outskirts", "shackles"): "underdark::shackles cfg x:F y:F z:F L:F=7.0 ang:F=0.0 -> M",
    ("vkit_arch", "column"): "village_arch::column cfg x:F y:F z0:F z1:F r:F cap_out:F=0.6 -> M",
    ("stilts", "lashing"): "village_props::stilts_lashing cfg x:F y:F z:F r:F turns:I=2 -> M",
    ("stilts", "pin_r"): "village_props::pin_r cfg -> F",
    ("stilts", "_pin"): "village_props::pin cfg x:F y:F z1:F -> M",
    ("stilts", "round_pile"): "swamp::round_pile cfg x:F y:F z0:F z1:F r:F rng:R pin:B=True -> M",
    ("stilts", "plank_platform"): "village_props::plank_platform cfg w:F d:F z0:F rng:R joist_ys:L:F sockets:L:N2=() plank:F=3.0 cx:F=0.0 cy:F=0.0 -> PLAT",
    ("vkit_organic", "bark_trunk"): "village_organic::bark_trunk cfg x:F y:F z0:F z1:F r_of_z:ZF rng:R n_ridge:I=12 z_ridge:O:N2=None -> M",
    ("vkit_organic", "buttress_roots"): "village_organic::buttress_roots cfg x:F y:F r0:F angles:L:F rng:R z_top:F=7.0 reach:F=6.0 z_plate:F=2.0 -> M",
    ("vkit_organic", "chain"): "village::chain pts:L:N3 rs:F1 seg:U -> M",
    ("vkit", "stone_texture"): "village_walls::stone_texture L:F z0:F z1:F rng:R parity:I=0 course:N2=(3.0,3.8) length:N2=(4.0,7.5) gap:F=0.35 proud:N2=(0.15,0.4) quoins:B=True least:F=0.0 -> M",
    ("jungle_kit", "Surface"): "jungle::Surface::new m:M -> Surface",
    ("jungle_kit", "jungle_plate"): "jungle::jungle_plate cfg nx:F ny:F seed:I flat:L:Area=() ops:VOP=() rough:F=0.8 margin:F=0.2 dips:L:N5=() h:F=0.3 -> M",
    ("desert_ruin", "halfspace_cut"): "ruin::halfspace_cut p:N3 n:N3 size:F=80.0 -> M",
    ("desert_ruin", "pits_spalls"): "ruin::pits_spalls cfg pts_pits:L:N3 pts_spalls:L:N3 rng:R rs:F=1.0 -> L:M",
    ("ruin_kit", "course"): "ruin::course cfg -> F",
    ("ruin_kit", "courses"): "ruin::courses cfg h:F -> I",
    ("ruin_kit", "gap"): "ruin::gap cfg -> F",
    ("ruin_kit", "op_cut"): "ruin::op_cut cfg o:Hole t:F=2.4 -> M",
    ("ruin_kit", "op_dress"): "ruin::op_dress cfg o:Hole t:F=2.4 -> M",
    ("ruin_kit", "step_cuts"): "ruin::step_cuts cfg u0:F u1:F prof:L:N2 z0:F z1:F rng:R t:F=2.4 width:O:N2=None half:O:F=None -> L:M",
    ("ruin_kit", "wall"): "ruin::wall cfg L:F z0:F n:I rng:R prof:L:N2=() ops:L:Hole=() parity:I=0 t:F=2.4 inset:F=2.4 cracks:L:L:N2=() quoins:B=True -> M",
    ("ruin_kit", "crack"): "ruin::crack cfg pts:L:N2 y:F=0.0 dep:F=0.7 -> M",
    ("ruin_kit", "sector"): "ruin::sector cfg r0:F r1:F a0:F a1:F z0:F z1:F -> M",
    ("ruin_kit", "round_wall"): "ruin::round_wall cfg R:F z0:F n:I rng:R prof:L:N2=() a0:F=0.0 a1:F=360.0 t:F=2.4 block:O:F=None clear:L:M=() cuts:L:M=() -> M",
    ("ruin_kit", "flags"): "ruin::flags cfg x0:F x1:F y0:F y1:F z0:F z1:F rng:R size:F=6.4 sunk:F=0.12 cracks:F=0.25 dep:O:F=None -> M",
    ("ruin_kit", "paving_plate"): "ruin::paving_plate cfg hx:F hy:F rng:R size:F=6.4 -> M",
    ("ruin_kit", "block"): "ruin::block cfg x:F y:F z:F s:F rng:R tilt:F=25.0 -> M",
    ("ruin_kit", "rubble"): "ruin::rubble cfg zf:XYF bounds:N4 rng:R n:U=30 size:N2=(1.8,3.6) z:F=2.0 spots:L:N4=() rough:F=0.35 keep:L:M=() -> M",
    ("ruin_kit", "mound"): "ruin::mound cx:F cy:F rx:F ry:F h:F -> XYF",
    ("ruin_kit", "column_stump"): "ruin::column_stump cfg x:F y:F z:F h:F r:F rng:R -> M",
    ("ruin_kit", "drum"): "ruin::drum cfg x:F y:F z:F r:F L:F yaw:F rng:N -> M",
    ("ruin_kit", "beam"): "ruin::beam cfg a:N3 b:N3 w:F rng:R broken:BB=(False,True) char:B=False h:O:F=None roll:F=0.0 -> M",
    ("ruin_kit", "creeper"): "ruin::creeper cfg path:L:N2 rng:R R:O:F=None leaf:O:F=None pitch:F=1.7 -> M",
    ("ruin_kit", "tuft"): "ruin::tuft cfg x:F y:F z:F rng:R h:F=2.8 n:O:I=None -> M",
    ("vkit_join", "grid_ends"): "ruin::grid_ends kind:S L:F=25.4 -> L:N3",
    ("hell_kit", "bone"): "infernal::bone cfg p:N3 q:N3 r:F=1.0 -> M",
    ("hell_kit", "skull"): "infernal::horned_skull cfg x:F y:F z:F s:F=2.4 ang:F=0.0 horns:B=True -> M",
    ("ruin_sacred", "_field"): "village::field cfg ops:L:Op h:F pad:F=0.8 -> FL",
    ("vkit_masonry", "ashlar_texture"): "village_masonry::ashlar_texture cfg L:F z0:F z1:F rng:R parity:I=0 quoins:B=True drafted:B=True course:O:N2=None length:N2=(6.0,8.5) -> M",
    ("vkit_arch", "arch_shape"): "village_arch::arch_shape cfg kind:S u:F z0:F w:F h:F y0:F y1:F grow:F=0.0 seg:O:U=None -> M",
    ("vkit_arch", "voussoirs"): "village_arch::voussoirs cfg kind:S u:F z0:F w:F h:F ring:F=2.4 y0:F=-0.6 y1:F=0.3 n:O:F=None key:B=True imposts:B=True seg:O:U=None -> M",
    ("vkit", "bevel_plate"): "village::bevel_plate x0:F x1:F y0:F y1:F h:F bev:F=0.6 -> M",
    ("vkit", "_ccw"): "village::ccw poly:L:N2 -> L:N2",
    ("jungle_homes", "_slab"): "jungle::slab cx:F cy:F ax:F ay:F d:F z0:F z1:F k:I=8 -> M",
    ("vkit", "_planks"): "village_walls::planks x0:F x1:F z0:F z1:F y0:F y1:F vertical:B=True pitch:F=2.6 groove:F=0.3 -> M",
    ("vkit", "_slope_xf"): "village_walls::slope_xf m:M o:N3 x:N3 dir:N3 n:N3 -> M",
    ("vkit", "door_leaf"): "village_walls::door_leaf cfg x0:F x1:F z0:F z1:F -> M",
    ("vkit", "floorboards"): "village_walls::floorboards w:F d:F z:F t:F=2.4 pitch:F=3.0 -> M",
    ("vkit", "gable_roof"): "village_walls::gable_roof cfg w:F d:F hw:F rng:R pitch:F=45.0 kind:S='shingle' oe:F=2.6 og:F=2.0 t:F=2.4 gable:S='plank' gable_ops:O:L:Hole=None chimney:O:N3=None lip_depth:F=3.0 row:O:F=None -> GABLE",
    ("vkit_masonry", "log_texture"): "village_masonry::log_texture cfg L:F z0:F z1:F ext:F offset:F r:F=1.3 pitch:F=2.5 -> M",
    ("vkit_masonry", "log_walls"): "village_masonry::log_walls cfg w:F d:F hw:F r:F=1.3 pitch:F=2.5 ext:F=1.6 -> M",
    ("vkit_organic", "cradle"): "village_organic::cradle cfg x:F y:F r_of_z:ZF z_top:F angles:L:F reach:F rng:R r:F=1.9 fork:F=26.0 gap:F=0.1 -> M",
    ("vkit_organic", "woven_wall"): "village_organic::woven_wall cfg R:F z0:F z1:F n_stakes:U -> M",
    ("vkit_terrain", "snow_plate"): "village_terrain::snow_plate cfg hp:F rng:R keep_out:M drifts:I=4 rocks:I=3 hy:O:F=None -> M",
    ("vkit_terrain", "water_plate"): "swamp::water_plate cfg nx:F ny:F rng:R piles:L:N3=() bank:O:N4=None deep:L:L:N2=() -> M",
    ("snow", "snow_pass"): "snow::snow_pass cfg m:M rng:R -> M",
    ("snow", "icicles"): "snow::icicles cfg p0:N3 p1:N3 rng:R pitch:F=2.0 length:N2=(1.0,2.6) z_min:O:F=None embed:F=0.4 keep:F=0.75 -> M",
    ("stilts", "footing"): "swamp::footing cfg x:F y:F z:F r:F rng:R kind:S='mud' -> M",
    ("stilts", "ladder"): "village_props::ladder cfg p0:A3 p1:A3 width:F rungs:I=5 r_rail:F=0.65 r_rung:F=0.5 extend:F=2.5 -> M",
    ("stilts", "handrail"): "swamp::handrail cfg pts:L:N2 z0:F h:F=8.0 post_r:F=0.7 rail_r:F=0.55 spacing:F=7.0 mid:B=True -> M",
    ("stilts", "cross_brace"): "village_props::cross_brace cfg p:N2 q:N2 z_lo:F z_hi:F r_pile:F rng:SKIP=None lash:B=True -> M",
    ("arctic_kit", "flat_rod"): "village::flat_rod cfg p0:N3 p1:N3 hw:F hh:F normal:N3 -> M",
    ("arctic_kit", "stitch_seam"): "village_props::stitch_seam cfg p0:N3 p1:N3 r:F n:I normal:N3=None -> M",
    ("desert_kit", "basket"): "desert::basket cfg x:F y:F z:F r:F=1.8 h:F=1.6 fill:B=True -> M",
    ("desert_kit", "heap"): "desert::heap cfg x:F y:F z:F r:F hh:F -> M",
    ("desert_kit", "dome_cavity"): "desert::dome_cavity cfg x:F y:F z:F r:F -> M",
    ("desert_kit", "lip"): "desert::lip cfg ix0:F ix1:F iy0:F iy1:F z:F grow:F=0.0 -> M",
    ("desert_kit", "lip_dims"): "desert::lip_dims cfg -> N2",
    ("desert_kit", "lip_gap"): "desert::lip_gap cfg -> F",
    ("desert_kit", "place"): "desert::kit_place m:M side:S c:F -> M",
    ("desert_kit", "ring_lip"): "desert::ring_lip cfg ri:F z:F grow:F=0.0 seg:O:F=None -> M",
    ("desert_kit", "xprism"): "desert::xprism cs:X x0:F x1:F -> M",
    ("desert_water", "_course_grooves"): "desert::course_grooves cfg r:F z0:F z1:F rng:R pitch:F=2.6 -> L:M",
    ("mtn_beacon", "fire_basket"): "mountain::fire_basket cfg cx:F cy:F z0:F rng:R -> M",
    ("mtn_cliff", "barrel"): "mountain::barrel cfg x:F y:F z:F r:F=2.4 h:F=7.6 -> M",
    ("mtn_terrace", "sack"): "mountain::sack cfg x:F y:F z:F rng:SKIP=None sx:F=4.6 sy:F=3.8 h:F=6.5 -> M",
    ("swamp", "lily_pad"): "swamp::lily_pad cfg x:F y:F r:F rng:R -> M",
    ("swamp", "punt"): "swamp::punt cfg x:F y:F z:F L:F=18.0 W:F=7.0 rot:F=0.0 -> M",
    ("swamp", "reeds"): "swamp::reeds cfg cx:F cy:F n:I rng:R z:F=2.4 spread:F=3.0 h:N2=(7.0,12.0) -> M",
    ("swamp", "_jar"): "swamp::jar cfg x:F y:F z:F r:F h:F -> M",
    ("swamp_dock", "_bollard"): "swamp::bollard cfg x:F y:F z:F r:F=1.4 h:F=4.2 -> M",
    ("swamp_dock", "dock_punt"): "swamp::dock_punt cfg x:F y:F z:F L:F=24.0 W:F=8.0 rot:F=0.0 -> M",
    ("swamp_walks", "_basket"): "swamp::basket cfg x:F y:F z:F r0:F r1:F h:F fish:I=0 rng:O:R=None -> M",
    ("swamp_walks", "_coil"): "swamp::coil cfg x:F y:F z:F r_out:F turns:I=3 -> M",
    ("swamp_walks", "_rope"): "village_props::walks_rope cfg a:A3 b:A3 sag:F r:F step:F=2.5 -> M",
    ("swamp_walks", "deck_h"): "village_props::deck_h cfg -> F",
    ("swamp_walks", "_deck"): "village_props::deck cfg rects:L:RECT rng:R z:F=8.0 sockets:L:N2=() -> PLAT",
}
CONST = {("vkit", "FLOOR"): "village::FLOOR", ("vkit", "DRESS"): "village::DRESS", ("coast_kit", "SH"): "coast::SH", ("coast_harbor", "QZ"): "coast::QZ", ("coast_harbor", "COPE"): "coast::COPE", ("ruin_kit", "PH"): "ruin::PH", ("ruin_kit", "STOREY"): "ruin::STOREY", ("ruin_kit", "SEWER_WALK"): "ruin::SEWER_WALK", ("ruin_kit", "SEWER_BED"): "ruin::SEWER_BED", ("ruin_kit", "SEWER_CLIP"): "ruin::SEWER_CLIP",
         ("vkit", "G"): "village::G", ("vkit", "CLEAR"): "village::CLEAR", ("ud_kit", "PH"): "underdark::PH", ("stilts", "PIN_H"): "village_props::PIN_H",
         ("vkit", "T"): "village::T", ("stilts", "SOCKET_EXTRA"): "village_props::SOCKET_EXTRA", ("vkit_terrain", "WATER"): "swamp::WATER",
         ("vkit_terrain", "SNOW"): "village_terrain::SNOW", ("swamp_walks", "Z_P"): "swamp::Z_P", ("swamp_walks", "PR"): "swamp::PR", ("swamp_walks", "WALK_W"): "swamp::WALK_W", ("swamp_walks", "EDGE"): "swamp::EDGE"}
METHOD = {("Surface", "path"): ("pts:L:N2 ang:O:F=None step:F=1.6", ("L", ("T", (("N", 3), ("N", 3))))), ("Surface", "down"): ("pts:L:N2 top:F=200.0", ("L", ("O", ("T", (("N", 3), ("N", 3)))))),
          ("Surface", "side"): ("pts:L:N2 ang:F=0.0 far:F=80.0", ("L", ("O", ("T", (("N", 3), ("N", 3))))))}
WORDS = {"in", "fn", "ref", "type", "move", "loop", "match", "mod", "use", "box", "impl", "let", "mut", "pub", "self", "where", "final", "do", "become", "v", "add", "sub"}
HOLE = ("u", "z0", "w", "h", "arch", "door")  # `dict(...)` of an opening
OPEN = {"kind": "S", "u": "F", "z0": "F", "w": "F", "h": "F", "shutters": "B", "leaf": "S", "carve": "B"}  # {"kind": ...}: an opening of `vkit.walls`
FACES = ("L", ("T", ("S", ("L", "OPEN"))))
COPY = {"M3", "OPEN", "OPENREF", "Hole", "BB", "F", "I", "U", "B", "S", "N"}

E = namedtuple("E", "c t own p", defaults=("v", 10))  # code, type, v value / p place / r reference, precedence
Par = namedtuple("Par", "name t default")


class No(Exception): pass


def ty(s):
    """Type from the short form of KIT."""
    if s[:2] in ("L:", "O:"): return (s[0], ty(s[2:]))
    if s == "ZF": return ("Fn", (Par("z", "F", None),), "F")
    if s == "XYF": return ("Fn", (Par("x", "F", None), Par("y", "F", None)), "F")
    if s == "PLAT": return ("T", ("M", "F"))
    if s == "FACES": return FACES
    if s == "MM": return ("T", ("M", "M"))
    if s == "GABLE": return ("T", ("M", "Gable"))
    if s == "RECT": return ("T", ("F", "F", "F", "F", "S", ("L", "S")))
    return ("N", int(s[1:])) if re.fullmatch(r"N\d", s) else s


def copyable(t): return t in COPY or t[0] == "N" and len(t) == 2 or t[0] == "O" and copyable(t[1]) or t[0] == "T" and all(map(copyable, t[1]))


def rust(t, par=False):
    if t == "R": return "&mut Rng" if par else "Rng"
    if t == "M": return "&Manifold" if par else "Manifold"
    if t == "P": return "impl Prim"
    if t in ("Surface", "Noise3"): return ("&" if par else "") + t
    if isinstance(t, str): return {"F": "f64", "I": "i64", "U": "usize", "B": "bool", "S": "&'static str", "X": "CrossSection", "A3": "[f64; 3]", "M3": "M3", "Op": "Op", "Hole": "Hole", "OPEN": "Opening", "BB": "[bool; 2]", "Area": "Area"}.get(t, "_")
    if t[0] == "N": return "V3" if t[1] == 3 else f"[f64; {t[1]}]"
    if t[0] == "L": return f"&[{rust(t[1])}]" if par else f"Vec<{rust(t[1])}>"
    if t[0] == "O": return f"Option<{rust(t[1], par)}>"
    if t[0] == "T": return "(" + ", ".join(map(rust, t[1])) + ")"
    if t[0] == "Fn": return "&dyn Fn(" + ", ".join(rust(q.t, True) for q in t[1]) + ") -> " + rust(t[2])
    return "_"


def lit(n):
    """Number literal, or None"""
    if isinstance(n, ast.UnaryOp) and isinstance(n.op, ast.USub):
        q = lit(n.operand)
        return None if q is None else -q
    return n.value if isinstance(n, ast.Constant) and type(n.value) in (int, float) else None


def fl(x):
    s = repr(float(x))
    return s[:-2] + ".0" if s.endswith(".0") else s


class Module:
    def __init__(self, src, name):
        with open(os.path.join(src, "village", name + ".py"), encoding="utf-8") as f: self.text = f.read()
        self.name, self.tree = name, ast.parse(self.text)
        self.lines = self.text.splitlines()
        self.defs = {n.name: n for n in self.tree.body if isinstance(n, (ast.FunctionDef, ast.ClassDef))}
        self.consts = {t.id: n.value for n in self.tree.body if isinstance(n, ast.Assign) for t in n.targets if isinstance(t, ast.Name)}
        for n in self.tree.body:
            if isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Tuple) and isinstance(n.value, ast.Tuple):
                self.consts.update({t.id: q for t, q in zip(n.targets[0].elts, n.value.elts)})
        self.names = {q.asname or q.name: (n.module.split(".")[-1], q.name) for n in ast.walk(self.tree) if isinstance(n, ast.ImportFrom) and n.module for q in n.names}
        self.notes = {}  # comments by line: (text, whole line)
        for t in tokenize.generate_tokens(io.StringIO(self.text).readline):
            if t.type == tokenize.COMMENT: self.notes[t.start[0]] = (t.string.lstrip("# ").rstrip(), not t.line[:t.start[1]].strip())


class World:
    def __init__(self, src, runs):
        self.src, self.mods, self.seen = src, {}, tt.trace(src, runs)
        self.sigs, self.users, self.runs = {}, {}, runs

    def mod(self, name):
        if name not in self.mods: self.mods[name] = Module(self.src, name)
        return self.mods[name]

    def find(self, m, name):
        """(module, name) where the name that module m uses is defined"""
        for _ in range(6):
            mod = self.mod(m)
            if (m, name) in KIT or (m, name) in CONST or name in mod.defs or name in mod.consts: return m, name
            if name not in mod.names: return None
            m, name = mod.names[name]
            if not os.path.exists(os.path.join(self.src, "village", m + ".py")): return m, name
        return None

    def stack_hull(self, w):
        """`hull(*solids)`, which is `village::hull`"""
        d = self.mod(w[0]).defs.get(w[1])
        return w[1].strip("_") == "hull" and d is not None and d.args.vararg is not None

    def reach(self, m, name, out):
        """All own functions and constants that a function uses, first uses last."""
        node = self.mod(m).defs.get(name) or self.mod(m).consts.get(name)
        for q in ast.walk(node):
            if isinstance(q, ast.Name) and isinstance(q.ctx, ast.Load) and (w := self.find(m, q.id)) and w not in KIT and w not in CONST and w[0] in HOME and w not in out and not self.stack_hull(w) and w != (m, name):
                out.append(w)
                self.reach(*w, out)
        return out

    def seen_of(self, m, node, lam=None):
        return self.seen.get((m, "<lambda>" if lam else node.name, min([node.lineno] + [d.lineno for d in getattr(node, "decorator_list", [])]), lam or ()))

    def counted(self, m, node, name, depth=0):
        """Whether the whole number `name` is used as a count, index or seed in the function."""
        for q in ast.walk(node):
            has = lambda n: any(isinstance(x, ast.Name) and x.id == name for x in ast.walk(n))
            if isinstance(q, ast.BinOp) and isinstance(q.op, (ast.Mod, ast.FloorDiv)) and has(q.left): return True
            if isinstance(q, ast.Subscript) and has(q.slice): return True
            if isinstance(q, ast.Call):
                f = q.func.id if isinstance(q.func, ast.Name) else getattr(q.func, "attr", "")
                if f in ("range", "seg", "default_rng", "Noise3") and any(map(has, q.args[1:] if f == "Noise3" else q.args)): return True
                if f == "linspace" and has(q.args[2]): return True
                if isinstance(q.func, ast.Name) and depth < 4 and (w := self.find(m, f)) and (w in KIT or w[0] in HOME and f in self.mod(w[0]).defs):
                    s = self.sig(*w, depth + 1)
                    for i, a in enumerate(q.args):
                        if i < len(s[0]) and has(a) and s[0][i].t in ("I", "U", ("O", "U")): return True
                    for k in q.keywords:
                        if has(k.value) and any(p.name == k.arg and p.t in ("I", "U", ("O", "U")) for p in s[0]): return True
        return False

    def params(self, m, node, lam=None, depth=0):
        s, a = self.seen_of(m, node, lam), node.args
        got, out = (s.params if s else {}), []
        defaults = dict(zip([p.arg for p in a.args][len(a.args) - len(a.defaults):], a.defaults))
        for p in a.args + a.kwonlyargs:
            t = got.get(p.arg, "?")
            if p.arg in "XYZ" and len(p.arg) == 1: t = "F"
            if t == "I" and not self.counted(m, node, p.arg, depth): t = "F"
            if t == ("O", "I") and not self.counted(m, node, p.arg, depth): t = ("O", "F")
            if t == ("L", "I"): t = ("L", "F")
            if t == "OPEN" or t == ("O", "OPEN"): t = "OPEN"
            if t == "FACES": t = FACES
            if t == "D": t = ("L", ("T", ("S", ("N", 2))))  # {side: (a, b)}
            if t[0] == "T" and set(t[1]) == {"S"}: t = ("L", "S")
            if t in ("Fn", ("O", "Fn")): t = ("O", ("Fn", (Par("x", "F", None), Par("y", "F", None)), "B"))
            d = defaults.get(p.arg)
            if t == "F" and p.arg == "flip": t = "F"
            if t == "?" and d is not None: t = {float: "F", int: "I", bool: "B", str: "S"}.get(type(lit(d) if lit(d) is not None else getattr(d, "value", None)), "?")
            out.append(Par(p.arg, t, d))
        res = s.result[0] if s else "?"
        return out, FACES if res == "FACES" else res

    def sig(self, m, name, depth=0):
        """(parameters, result, wants cfg, path below kits::)"""
        if (m, name) in self.sigs: return self.sigs[m, name]
        if (m, name) in KIT:
            head, res = KIT[m, name].split("->")
            path, *ps = head.split()
            out = [(lambda n, t, *d: Par(n, ty(t), ast.parse(d[0], mode="eval").body if d else None))(*re.split(r":(?=\w)|=", q, maxsplit=1)[:1], *q.split(":", 1)[1].split("=", 1)) for q in ps if q != "cfg"]
            r = (out, ty(res.strip()), "cfg" in ps, path)
        else:
            node = self.mod(m).defs[name]
            ps, res = self.params(m, node, depth=depth)
            r = (ps, res, self.config(m, name, set()), None)
        self.sigs[m, name] = r
        return r

    def config(self, m, name, seen):
        """Whether a function needs cfg."""
        if (m, name) in seen: return False
        seen.add((m, name))
        for q in ast.walk(self.mod(m).defs[name]):
            if not isinstance(q, ast.Name): continue
            if q.id in ("config", "fdm_pick", "fdm_min"): return True
            if (w := self.find(m, q.id)) and w != (m, name):
                if w in KIT: 
                    if " cfg" in KIT[w] or w == ("vkit", "cyl"): return True
                elif w == ("vkit", "cyl"): return True
                elif w[0] in HOME and w[1] in self.mod(w[0]).defs and self.config(*w, seen): return True
        return False


class Fn:
    """Translates one function."""
    def __init__(self, world, m, node, model=None):
        self.w, self.m, self.node, self.model = world, m, node, model
        self.mod, self.env, self.out, self.uses, self.level = world.mod(m), [{}], [], set(), 0
        self.names, self.taken = {}, set()
        for q in ast.walk(node):
            if isinstance(q, ast.Name) and isinstance(q.ctx, ast.Load) and (w := world.find(m, q.id)):
                self.taken.add(KIT[w].split()[0].split("::")[-1] if w in KIT else CONST[w].split("::")[-1] if w in CONST else w[1].strip("_") if w[1].isupper() else w[1].strip("_").lower())
        self.loads = {}
        for q in ast.walk(node):
            if isinstance(q, ast.Name) and isinstance(q.ctx, ast.Load): self.loads.setdefault(q.id, []).append((q.lineno, q.col_offset))
        self.noted = node.body[0].lineno - 1

    # ---- names and scopes
    def name(self, n):
        if n in self.names: return self.names[n]
        r = n.strip("_") or "_"
        if not r.islower():
            r = re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", r).lower()
            if len(n) == 1 and n in "XYZ": r = "g" + r
        while r in WORDS or r in self.names.values() or r in self.taken or r in ("at", "hull", "section", "sphere", "union", "diff", "cyl", "cone", "bx", "cfg", "linspace", "arange", "interp"): r += "_" if not r.endswith("_") else "2"
        self.names[n] = r
        return r

    def get(self, n):
        for s in reversed(self.env):
            if n in s: return s[n]
        return None

    def put(self, n, t, own="p", line=None): self.env[-1][n] = [t, own, line, False]

    def emit(self, s): self.out.append(s)

    def mutate(self, n):
        v = self.get(n)
        if v and v[2] is not None and not v[3]:
            v[3] = True
            self.out[v[2]] = re.sub(r"^let (\(?)", lambda q: q[0], self.out[v[2]])
            self.out[v[2]] = re.sub(rf"(?<![\w.])(?<!mut ){re.escape(self.name(n))}(?=\b)", "mut " + self.name(n), self.out[v[2]], count=1)

    def last(self, n):
        """Whether this is the last look at a variable, not in a loop that starts after its definition."""
        if (n.lineno, n.col_offset) != max(self.loads.get(n.id, [(0, 0)])): return False
        for d in range(len(self.env) - 1, -1, -1):
            if n.id in self.env[d]: return True
            if self.env[d].get("loop!"): return False
        return False

    # ---- conversions
    def par(self, e, p): return e.c if e.p >= p else f"({e.c})"

    def to(self, e, t):
        """e as a value of type t"""
        if t == "?" or e.t == t:
            if e.own != "v" and not copyable(e.t):
                return self.val(e)
            return "*" + e.c if e.own == "r" and copyable(e.t) else e.c
        if t == "F" and e.t in ("I", "U"):
            return e.c + ".0" if re.fullmatch(r"-?\d+", e.c) else self.par(e, 9) + " as f64"
        if t == "F" and e.t == "B": return f"f64::from({e.c})"
        if t in ("I", "U") and e.t in ("I", "U"): return e.c if e.c.isdigit() else self.par(e, 9) + (" as usize" if t == "U" else " as i64")
        if t == "I" and e.t == "B": return f"i64::from({e.c})"
        if t == "I" and e.t == "F": return self.par(e, 9) + " as i64"
        if t[0] == "O": return e.c if e.t[0] == "O" else ("None" if e.t == "N" else f"Some({self.to(e, t[1])})")
        if t == "A3" and e.t == ("N", 3): return "[" + e.c[2:-1] + "]" if e.c.startswith("v(") else self.par(e, 9) + ".0"
        if t[0] == "L" and e.t[0] == "N": return f"vec![{e.c[2:-1]}]" if e.c.startswith("v(") else "vec!" + e.c if e.c[0] == "[" else f"{e.c}.to_vec()"
        if t[0] == "L" and e.t[0] == "L": return self.val(e)
        if t == "S" and e.t == "N": return '""'
        if t == "S" and e.t == ("O", "S"): return e.c + '.unwrap_or("")'
        if t == "P" or e.t == "?": return self.val(e)
        if t[0] == "T" and e.t[0] == "T": return e.c
        if t[0] == "N" and e.t[0] == "L": return f"[{', '.join(f'{e.c}[{i}]' for i in range(t[1]))}]"
        raise No(f"{e.t} as {t}: {e.c[:40]}")

    def val(self, e):
        if e.own == "v" or copyable(e.t): return e.c
        if e.own == "m": return e.c
        return self.par(e, 10) + (".to_vec()" if e.own in "rs" and e.t[0] == "L" else ".clone()")

    def arg(self, n, t):
        """Argument for a parameter of type t"""
        if t == "R":
            e = self.x(n)
            return e.c if e.own == "r" else "&mut " + e.c
        if t[0] == "O" and t[1] == "R":
            if isinstance(n, ast.Constant): return "None"
            return f"Some({self.arg(n, 'R')})"
        if t in ("M", "Surface", "Noise3"): return self.ref(self.x(n))
        if t == "OPENREF": return "&" + self.par(self.x(n), 9)
        if t[0] == "L":
            if isinstance(n, ast.Dict): return "&" + self.x(n, t).c.removeprefix("vec!")
            if isinstance(n, (ast.Tuple, ast.List)) and not any(isinstance(q, ast.Starred) for q in n.elts): return "&" + self.array(n.elts, t[1])
            if isinstance(n, ast.IfExp):
                return f"if {self.cond(n.test)} {{ {self.arg(n.body, t)} }} else {{ {self.arg(n.orelse, t)} }}"
            return self.ref(self.x(n, t))
        if t[0] == "Fn": return "&" + self.x(n).c
        if t == "BB": return "[" + ", ".join(self.x(q).c for q in n.elts) + "]"
        if t == "F1": return f"&[{self.f(n)}]"
        if t == "VOP":
            e = self.x(n, ("L", "Op"))
            return "Vec::new()" if e.c == "vec![]" else self.to(e, ("L", "Op"))
        if t[0] == "O" and t[1][0] == "Fn": return "None" if isinstance(n, ast.Constant) else f"Some(&{self.x(n).c})"
        return self.to(self.x(n, t), t)

    def ref(self, e):
        if e.own == "r": return e.c
        c = e.c
        if e.own == "m": c = c.removesuffix(".clone()")
        return "&" + (c if e.p >= 9 else f"({c})")

    def array(self, elts, t):
        if t == "Area": return "[" + ", ".join(f"Area::Rect({self.x(q).c})" if not isinstance(q, ast.Tuple) else f"Area::{'Disc' if len(q.elts) == 3 else 'Rect'}([{', '.join(map(self.f, q.elts))}])" for q in elts) + "]"
        return "[" + ", ".join(self.to(self.x(q, t), t) for q in elts) + "]"

    def f(self, n): return self.to(self.x(n, "F"), "F")

    def cond(self, n):
        if isinstance(n, ast.BoolOp):
            op = " && " if isinstance(n.op, ast.And) else " || "
            return op.join(f"({c})" if isinstance(q, ast.BoolOp) else c for q in n.values for c in [self.cond(q)])
        if isinstance(n, ast.UnaryOp) and isinstance(n.op, ast.Not):
            c = self.cond(n.operand)
            return "!" + (c if re.fullmatch(r"[\w.]+(\(.*\))?", c) else f"({c})")
        e = self.x(n)
        if e.t == "B": return e.c
        if e.t in ("I", "U"): return e.c + " != 0"
        if e.t == "F": return e.c + " != 0.0"
        if e.t == "S" or e.t[0] == "L": return f"!{self.par(e, 10)}.is_empty()"
        if e.t[0] == "O": return e.c + ".is_some()"
        if e.t == "N": return "false"
        raise No("condition")

    # ---- expressions
    def x(self, n, want="?"):
        r = getattr(self, "x_" + type(n).__name__, None)
        if not r: raise No(type(n).__name__)
        e = r(n, want)
        return E(self.to(e, "F"), "F", "v", 8 if " as f64" in e.c[-7:] or e.t in ("I", "U") and not e.c.isdigit() else 10) if want == "F" and e.t in ("I", "U", "B") else e

    def x_Constant(self, n, want):
        q = n.value
        if q is None: return E("None", "N")
        if isinstance(q, bool): return E(str(q).lower(), "B")
        if isinstance(q, str): return E('"' + q + '"', "S")
        return E(fl(q) if isinstance(q, float) or want == "F" else str(q), "F" if isinstance(q, float) or want == "F" else "I")

    def x_Name(self, n, want):
        v = self.get(n.id)
        if v:
            t, own = v[0], v[1]
            if own == "p" and not copyable(t) and t != "R" and self.last(n): return E(self.name(n.id) + ".clone()" if False else self.name(n.id), t, "v" if own == "p" else own)
            return E(self.name(n.id), t, own)
        w = self.w.find(self.m, n.id)
        if w in CONST:
            self.uses.add(CONST[w])
            return E(CONST[w].split("::")[-1], "F")
        if w and w[1] in self.w.mod(w[0]).consts:
            self.uses.add(w)
            return E(w[1].strip("_"), self.const_type(*w))
        if w: return E(n.id, "Fn")
        raise No("name " + n.id)

    def const_type(self, m, name):
        f = Fn(self.w, m, ast.parse("def f(): pass").body[0])
        t = f.x(self.w.mod(m).consts[name], "?").t
        return "F" if t == "I" else t

    def x_Attribute(self, n, want):
        if isinstance(n.value, ast.Name) and n.value.id == "math" and n.attr == "pi":
            self.uses.add("std::f64::consts::PI")
            return E("PI", "F")
        if isinstance(n.value, ast.Name) and n.value.id == "np" and n.attr == "pi":
            self.uses.add("std::f64::consts::PI")
            return E("PI", "F")
        if isinstance(n.value, ast.Name) and n.value.id == "config" and n.attr == "FDM": return E("cfg.fdm", "B")
        if isinstance(n.value, ast.Name) and n.value.id == "config" and n.attr == "QUALITY": return E('(if cfg.draft { "draft" } else { "full" })', "S")
        raise No("attribute " + n.attr)

    def x_UnaryOp(self, n, want):
        if isinstance(n.op, ast.Not): return E(self.cond(n), "B", "v", 9)
        e = self.x(n.operand, want)
        return E("-" + self.par(e, 8), e.t, "v", 9)

    def x_Compare(self, n, want):
        out, a = [], n.left
        for op, b in zip(n.ops, n.comparators):
            if isinstance(op, (ast.In, ast.NotIn)):
                l = self.x(a)
                if isinstance(b, (ast.Tuple, ast.List)):
                    c = f"matches!({l.c}, {' | '.join(self.x(q).c for q in b.elts)})" if l.t in ("S", "I", "U") else f"{self.array(b.elts, l.t)}.contains(&{l.c})"
                else: raise No("in")
                out.append(("!" if isinstance(op, ast.NotIn) else "") + c)
            elif isinstance(op, (ast.Is, ast.IsNot)):
                e = self.x(a)
                yes = isinstance(op, ast.Is)
                out.append(("true" if yes else "false") if e.t == "N" else e.c + (".is_none()" if yes else ".is_some()") if e.t[0] == "O" else ("false" if yes else "true"))
            else:
                l, r = self.x(a), self.x(b)
                t = "F" if "F" in (l.t, r.t) else l.t
                if l.t == "U" and r.t == "I" and lit(b) is None: t = "I"
                if l.t[0] == "O" and l.t[1] == "S": lc, rc = l.c, f"Some({r.c})"
                else: lc, rc = (self.par(E(self.to(q, t), t, "v", 8 if q.t != t and not q.c.isdigit() else q.p), 5) for q in (l, r))
                if lc.endswith("as i64") or lc.endswith("as f64"): lc = f"({lc})"
                o = {ast.Lt: "<", ast.LtE: "<=", ast.Gt: ">", ast.GtE: ">=", ast.Eq: "==", ast.NotEq: "!="}[type(op)]
                out.append(f"{lc} {o} {rc}")
            a = b
        return E(" && ".join(out), "B", "v", 4 if len(out) == 1 else 3)

    def x_BoolOp(self, n, want):
        if isinstance(n.op, ast.Or) and len(n.values) == 2:
            a = self.x(n.values[0])
            if a.t == "N": return self.x(n.values[1], want)
            if a.t[0] == "O":
                b = self.x(n.values[1], a.t[1])
                return E(f"{a.c}.unwrap_or({self.to(b, a.t[1])})", a.t[1])
            if a.t == "F":
                self.uses.add("village::nonzero")
                return E(f"nonzero({a.c}, {self.f(n.values[1])})", "F")
        return E(self.cond(n), "B", "v", 3 if isinstance(n.op, ast.And) else 2)

    def x_IfExp(self, n, want):
        for test, yes, no in ((n.test, n.body, n.orelse),):  # a if a is not None else b
            flip = isinstance(test, ast.Compare) and isinstance(test.ops[0], ast.Is)
            q = test.left if isinstance(test, ast.Compare) and isinstance(test.ops[0], (ast.Is, ast.IsNot)) else test
            if flip: yes, no = no, yes
            if isinstance(q, ast.Name) and isinstance(yes, ast.Name) and q.id == yes.id and (v := self.get(q.id)) and v[0][0] == "O":
                c = self.to(self.x(no, v[0][1]), v[0][1])
                return E(f"{self.name(q.id)}.unwrap_or{'_else(|| ' if 'rng' in c else '('}{c})", v[0][1])
        c = self.cond(n.test)
        if c in ("true", "false"): return self.x(n.body if c == "true" else n.orelse, want)
        a, b = self.x(n.body, want), self.x(n.orelse, want)
        for q, o in ((a, b), (b, a)):  # numbers, or none of them: a list
            if q.c == "Vec::new()" and o.t[0] == "N" and want == "?": want = ("L", "F")
        t = want if want != "?" and want[0] != "O" else a.t if a.t == b.t else tt.join(a.t, b.t)
        if t[0] == "O" and want[0] != "O" and t[1] in ("I", "F"): t = t
        return E(f"if {c} {{ {self.to(a, t)} }} else {{ {self.to(b, t)} }}", t, "v", 1)

    def x_BinOp(self, n, want):
        op = type(n.op)
        if op is ast.Add and (lst := self.concat(n, want)): return lst
        if op is ast.Pow:
            a, k = self.x(n.left, "F"), lit(n.right)
            if isinstance(k, int): return E(f"{self.recv(a)}.powi({k})", "F")
            return E(f"{self.recv(a)}.powf({self.f(n.right)})", "F")
        a, b = self.x(n.left), self.x(n.right)
        if op is ast.Mult and isinstance(n.left, ast.List) and len(n.left.elts) == 1 and b.t in ("I", "U"):  # [r] * n
            return E(f"vec![{self.f(n.left.elts[0])}; {self.to(b, 'U')}]", ("L", "F"))
        if op is ast.BitOr and {a.t, b.t} <= {"I", "U"}: return E(f"{self.par(a, 5)} | {self.par(b, 5)}", "I", "v", 4)
        sym = {ast.Add: "+", ast.Sub: "-", ast.Mult: "*", ast.Div: "/", ast.Mod: "%", ast.BitXor: "^", ast.FloorDiv: "/"}[op]
        p = {"+": 6, "-": 6, "*": 7, "/": 7, "%": 7, "^": 5}[sym]
        if "M" in (a.t, b.t) or "X" in (a.t, b.t): return E(f"{self.ref(a)} {sym} {self.ref(b)}", a.t, "v", p if sym != "^" else 5)
        vec = [q.t for q in (a, b) if q.t[0] == "N"]
        if vec and vec[0][1] == 2 and all(q.t in (("N", 2), "F", "I", "U") for q in (a, b)):
            if len(vec) == 2 and sym in "+-":
                k = {"+": "add2", "-": "sub2"}[sym]
                self.uses.add("village::" + k)
                return E(f"{k}({a.c}, {b.c})", ("N", 2))
            if len(vec) == 1 and (sym == "*" or sym == "/" and a.t == ("N", 2)):
                if a.t != ("N", 2): a, b = b, a
                self.uses.add("village::scale2")
                return E(f"scale2({a.c}, {self.to(b, 'F') if sym == '*' else '1.0 / ' + self.par(E(self.to(b, 'F'), 'F', 'v', b.p if b.t == 'F' else 8), 8)})", ("N", 2))
        if vec:
            if vec[0][1] != 3 or len(vec) == 2 and vec[1] != vec[0]: raise No("points in the plane")
            if len(vec) == 1:
                if a.t[0] != "N": a, b = b, a
                b = E(self.to(b, "F"), "F", "v", 10 if b.t == "F" and b.p == 10 or b.c.isdigit() else 5)
                if sym not in "*/": raise No("point and number")
            l, r = self.par(a, p), self.par(b, p + 1)
            return E(f"{l} {sym} {r}", vec[0], "v", p)
        num = {"F", "I", "U", "B"}
        for l, o, left in ((a, b, True), (b, a, False)):  # array and number
            if l.t == ("L", "F") and o.t in num:
                k = E(self.to(o, "F"), "F", "v", o.p if o.t == "F" or o.c.isdigit() else 8)
                it = l.c.removesuffix(".collect::<Vec<_>>()") if l.c.endswith(".collect::<Vec<_>>()") else l.c + ".iter()"
                return E(f"{it}.map(|q| {f'q {sym} {self.par(k, p + 1)}' if left else f'{self.par(k, p)} {sym} q'}).collect::<Vec<_>>()", ("L", "F"))
        if a.t not in num or b.t not in num: raise No(f"{a.t} {sym} {b.t}")
        if op is ast.FloorDiv and "F" in (a.t, b.t): return E(f"({self.par(E(self.to(a, 'F'), 'F', 'v', a.p), 7)} / {self.par(E(self.to(b, 'F'), 'F', 'v', b.p), 8)}).floor()", "F")
        t = "F" if "F" in (a.t, b.t) or op is ast.Div or want == "F" and op is not ast.Mod and op is not ast.FloorDiv else "I"
        if {a.t, b.t} <= {"U", "I"} and t == "I" and "U" in (a.t, b.t) and op is not ast.Sub and all(q.t == "U" or q.c.isdigit() for q in (a, b)): t = "U"
        if op is ast.Mod and t == "F":
            self.uses.add("crate::geom::modulo")
            return E(f"modulo({self.to(a, 'F')}, {self.to(b, 'F')})", "F")
        cast = lambda q: E(self.to(q, t), t, "v", q.p if q.t == t or q.c.isdigit() else 8 if q.t != "B" else 10)
        a, b = cast(a), cast(b)
        return E(f"{self.par(a, p)} {sym} {self.par(b, p + 1)}", t, "v", p)

    def concat(self, n, want):
        """a + b + c of lists"""
        parts, q = [], n
        while isinstance(q, ast.BinOp) and isinstance(q.op, ast.Add):
            parts.insert(0, q.right)
            q = q.left
        parts.insert(0, q)
        listy = lambda a: isinstance(a, (ast.List, ast.ListComp)) or isinstance(a, ast.IfExp) and (listy(a.body) or listy(a.orelse)) or isinstance(a, ast.Name) and (v := self.get(a.id)) and v[0][0] == "L" \
            or isinstance(a, ast.Call) and isinstance(a.func, ast.Name) and (a.func.id == "list" or self.result(a)[0] == "L")
        if len(parts) == 2 and isinstance(parts[1], ast.Tuple) and not listy(parts[0]):  # polar(...) + (z,)
            a = self.x(parts[0])
            if a.t == ("N", 2) and len(parts[1].elts) == 1: return self.lift(a, parts[1].elts[0])
        if not any(map(listy, parts)): return None
        el = want[1] if want[0] == "L" else "?"
        es = [self.x(q, ("L", el)) for q in parts]
        for e in es:
            if e.t[0] == "L": el = e.t[1] if el == "?" else el
        cs = [self.to(e, ("L", el)) for e in es]
        if el in ("Op", "P"): return E(f"[{', '.join(cs)}].into_iter().flatten().collect::<Vec<_>>()", ("L", el))
        return E(f"[{', '.join(cs)}].concat()", ("L", el))

    def lift(self, a, z):
        self.uses.add("underdark::up")
        return E(f"up({a.c}, {self.f(z)})", ("N", 3))

    def result(self, n):
        w = self.w.find(self.m, n.func.id)
        v = self.get(n.func.id)
        if v and v[0][0] == "Fn": return v[0][2]
        if w and (w in KIT or w[0] in HOME and w[1] in self.w.mod(w[0]).defs): return self.w.sig(*w)[1]
        return "?"

    def recv(self, e):
        """e before a method call"""
        if e.t == "F" and re.fullmatch(r"-?[\d.]+(e-?\d+)?", e.c): return (e.c + "_f64") if e.c[0] != "-" else f"({e.c}_f64)"
        return self.par(e, 10)

    def x_Tuple(self, n, want):
        if n.elts and isinstance(n.elts[0], ast.Constant) and n.elts[0].value in ("add", "sub") and len(n.elts) == 3:
            self.uses.add("crate::sdf::" + n.elts[0].value)
            return E(f"{n.elts[0].value}({self.x(n.elts[1], 'P').c}, {self.f(n.elts[2])})", "Op")
        if want == "Area": return E(self.array([n], "Area")[1:-1], "Area")
        if len(n.elts) == 2 and isinstance(n.elts[0], ast.Starred) and (a := self.x(n.elts[0].value)).t == ("N", 2): return self.lift(a, n.elts[1])
        if any(isinstance(q, ast.Starred) for q in n.elts):
            flat = []
            for q in n.elts:
                if isinstance(q, ast.Starred):
                    e = self.x(q.value)
                    if e.t[0] != "N" or not re.fullmatch(r"\w+", e.c): raise No("star")
                    flat += [f"{e.c}[{i}]" for i in range(e.t[1])]
                else: flat.append(self.f(q))
            return self.numbers(flat)
        w = want[1] if want[0] == "T" and len(want[1]) == len(n.elts) else ["?"] * len(n.elts)
        es = [self.x(q, a) for q, a in zip(n.elts, w)]
        if want[0] == "L" and want[1] != "F" or len(es) < 2: return self.x_List(n, want)
        if all(e.t in ("F", "I", "U") for e in es) and want[0] != "T": return self.numbers([self.to(e, "F") for e in es])
        if len(es) > 2 and want == "?" and len({str(e.t) for e in es}) == 1: return self.x_List(n, want)
        ts = tuple(a if a != "?" else e.t for e, a in zip(es, w))
        return E("(" + ", ".join(self.to(e, t) for e, t in zip(es, ts)) + ")", ("T", ts))

    def numbers(self, cs):
        if len(cs) == 3:
            self.uses.add("crate::geom::v")
            return E(f"v({', '.join(cs)})", ("N", 3))
        return E(f"[{', '.join(cs)}]", ("N", len(cs)))

    def x_List(self, n, want):
        el = want[1] if want[0] == "L" else "?"
        if any(isinstance(q, ast.Starred) for q in n.elts):  # [a, *b, c]
            parts, q = [], []
            for e in n.elts + [None]:
                if e is not None and not isinstance(e, ast.Starred): q.append(e)
                elif q or e is None and not parts:
                    parts.append(ast.copy_location(ast.List(q, ast.Load()), n))
                    q = []
                if isinstance(e, ast.Starred): parts.append(e.value)
            es = [self.x(q, want) for q in parts]
            el = next((e.t[1] for e in es if e.t[0] == "L" and e.t[1] != "?"), el)
            return E("[" + ", ".join(self.to(e, ("L", el)) for e in es) + "].concat()", ("L", el))
        if el == "?":
            for q in n.elts:
                t = self.x(q).t
                el = tt.join(el, t) if el != "?" else t
            if el == "I" and not (isinstance(n, ast.List) and want == "I"): el = "F"
        if not n.elts: return E("Vec::new()", ("L", el))
        return E("vec!" + self.array(n.elts, el), ("L", el))

    def x_Subscript(self, n, want):
        a = self.x(n.value)
        s = n.slice
        c = self.par(a._replace(own="p") if a.own == "v" else a, 10)
        if isinstance(s, ast.Slice):
            if s.step and lit(s.step) == -1 and not s.lower and not s.upper:
                if isinstance(n.value, (ast.Tuple, ast.List)): return self.x(ast.copy_location(type(n.value)(n.value.elts[::-1], ast.Load()), n.value), want)
                return E(f"{c}.iter().rev().copied().collect::<Vec<_>>()", a.t)
            if s.step: raise No("slice with a step")
            lo, hi = (None if q is None else self.index(a, q) for q in (s.lower, s.upper))
            return E(f"{c}[{lo or ''}..{hi or ''}]", a.t if a.t[0] == "L" else ("L", "F"), "s")
        if a.t[0] == "T":
            return E(f"{c}.{lit(s)}", a.t[1][lit(s)], "p")
        if a.t == "Gable": return E(f"{a.c}.{s.value}", "F", "p")
        if a.t[0] == "D" and isinstance(s, ast.Constant) and s.value.isidentifier(): return E(s.value.lower(), "F", "p")
        if a.t == "OPEN": return E(f"{c}.{s.value}", OPEN[s.value], "p")
        if a.t == "Hole" and s.value in HOLE: return E(f"{a.c}.{s.value}", "B" if s.value in HOLE[4:] else "F", "p")
        if a.t[0] == "D": raise No("dictionary")
        t = a.t[1] if a.t[0] == "L" else "F"
        i = self.index(a, s)
        if isinstance(n.value, ast.Tuple): c = self.array(n.value.elts, t := "F")
        return E(f"{c}[{i}]", t, "p")

    def index(self, a, q):
        k = lit(q)
        if k is not None and k < 0: return str(a.t[1] + k) if a.t[0] == "N" else f"{a.c}.len() - {-k}"
        return self.to(self.x(q), "U")

    # ---- loops
    def it(self, n, names=None):
        """(iterator, bare form for `for`, element type, ownership of elements)"""
        if isinstance(n, ast.Call) and isinstance(n.func, ast.Name):
            f = n.func.id
            if f == "range":
                a = [self.x(q) for q in n.args]
                lo, hi = (("0", a[0]) if len(a) == 1 else (a[0].c, a[1]))
                t = "I" if hi.t == "I" else hi.t
                c = f"{lo}..{self.par(hi, 5)}"
                if len(a) == 3: return *[f"({c}).step_by({self.to(a[2], 'U')})"] * 2, "I", "v"
                return f"({c})", c, t, "v"
            if f == "enumerate":
                c, _, t, own = self.it(n.args[0], names.elts[1] if isinstance(names, ast.Tuple) else None)
                return c + ".enumerate()", c + ".enumerate()", ("T", ("U", t)), own
            if f == "zip" and not any(isinstance(q, ast.Starred) for q in n.args) and len(n.args) in (2, 3):
                its = [self.it(q) for q in n.args]
                c = its[0][0] + "".join(f".zip({i[0] if i[0][0] == '(' else i[1] if i[1][0] != '[' else i[0]})" for i in its[1:])
                t = ("T", (its[0][2], its[1][2])) if len(its) == 2 else ("T", (("T", (its[0][2], its[1][2])), its[2][2]))
                return c, c, t, max(i[3] for i in its) if any(i[3] == "r" for i in its) else "v"
        if isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute) and n.func.attr == "linspace" and n.keywords:
            if ast.unparse(n.keywords[0]) != "endpoint=False" or len(n.keywords) > 1: raise No("linspace")
            c = f"linspace_open({self.f(n.args[0])}, {self.f(n.args[1])}, {self.to(self.x(n.args[2]), 'U')})"
            self.uses.add("village::linspace_open")
            return c, c, "F", "v"
        if isinstance(n, ast.Call) and isinstance(n.func, ast.Attribute) and n.func.attr == "linspace":
            c = f"linspace({self.f(n.args[0])}, {self.f(n.args[1])}, {self.to(self.x(n.args[2]), 'U')})"
            self.uses.add("crate::geom::linspace")
            return c, c, "F", "v"
        if isinstance(n, (ast.Tuple, ast.List)) and n.elts:
            t = self.columns(n.elts, names)
            c = self.array(n.elts, t)
            return c + ".into_iter()", c, t, "v"
        e = self.x(n)
        if e.t[0] == "T" and len(set(map(str, e.t[1]))) == 1 and re.fullmatch(r"\w+", e.c):
            c = "[" + ", ".join(self.val(E(f"{e.c}.{i}", e.t[1][0], "p")) for i in range(len(e.t[1]))) + "]"
            return c + ".into_iter()", c, e.t[1][0], "v"
        if e.t[0] == "N": return e.c + (".0" if e.t[1] == 3 else "") + ".into_iter()", e.c + (".0" if e.t[1] == 3 else ""), "F", "v"
        if e.t[0] != "L": raise No("loop over " + str(e.t))
        t = e.t[1]
        if t == "I": t = "I"
        if e.own == "v" and not isinstance(n, ast.Name): return self.par(e, 10) + ".into_iter()", e.c, t, "v"
        if copyable(t): return f"{e.c}.iter().copied()", f"{e.c}.iter().copied()", t, "v"
        if t[0] in ("T", "O"): return f"{e.c}.iter().cloned()", f"{e.c}.iter().cloned()", t, "v"
        return f"{e.c}.iter()", ("&" if e.own != "r" else "") + e.c, t, "r"

    def columns(self, elts, names):
        """Common type of the elements of a literal; whole numbers become f64 where the names they get are not counts."""
        t = "?"
        us = [self.x(q).t if not isinstance(q, (ast.Tuple, ast.List)) else self.row(q) for q in elts]
        if any(u[0] == "T" for u in us): us = [("T", ("F",) * u[1]) if u[0] == "N" and len(u) == 2 else u for u in us]
        for u in us:
            t = u if t == "?" else tt.join(t, u)
        cnt = lambda a: isinstance(a, ast.Name) and self.w.counted(self.m, self.node, a.id)
        if t == "I" and not cnt(names): t = "F"
        if t[0] == "T": t = ("T", tuple("F" if q == "I" and not (isinstance(names, ast.Tuple) and cnt(names.elts[i])) else q for i, q in enumerate(t[1])))
        if t[0] == "N" and isinstance(names, ast.Tuple) and any(map(cnt, names.elts)):
            t = ("T", tuple("I" if cnt(a) and all(isinstance(lit(q.elts[i]), int) for q in elts) else "F" for i, a in enumerate(names.elts)))
        return t

    def row(self, q):
        ts = [self.x(a).t if not isinstance(a, ast.Tuple) else self.row(a) for a in q.elts]
        if len(ts) > 1 and all(t in ("F", "I", "U") for t in ts): return ("N", len(ts))
        if len(set(map(str, ts))) == 1 and ts[0][0] == "N" and len(ts) > 3 or isinstance(q, ast.List): return ("L", ts[0])
        return ("T", tuple(ts))

    def pattern(self, tg, t, own):
        if isinstance(tg, ast.Name):
            if tg.id == "_": return "_"
            if t == "I" and False: t = "F"
            self.names.pop(tg.id, None) if tg.id in self.names and not self.get(tg.id) else None
            self.put(tg.id, t, "r" if own == "r" and not copyable(t) else "p")
            return self.name(tg.id)
        if isinstance(tg, ast.Tuple):
            if t[0] == "N":
                ps = ", ".join(self.pattern(q, "F", "v") for q in tg.elts)
                if t[1] != 3: return f"[{ps}]"
                self.uses.add("crate::geom::V3")
                return f"V3([{ps}])"
            if t[0] == "T":
                ts = t[1]
                if len(tg.elts) == 3 and len(ts) == 2 and ts[0][0] == "T": return f"(({self.pattern(tg.elts[0], ts[0][1][0], own)}, {self.pattern(tg.elts[1], ts[0][1][1], own)}), {self.pattern(tg.elts[2], ts[1], own)})"
                if len(ts) == len(tg.elts): return "(" + ", ".join(self.pattern(q, a, own) for q, a in zip(tg.elts, ts)) + ")"
        raise No(f"pattern for {t}")

    def simple(self, n, gens):
        """Whether closures can take all they use by copying."""
        own = {q.id for g in gens for q in ast.walk(g.target) if isinstance(q, ast.Name)}
        for q in ast.walk(n):
            if isinstance(q, ast.Name) and isinstance(q.ctx, ast.Load) and q.id not in own and (v := self.get(q.id)) and not copyable(v[0]): return False
        return True

    def x_ListComp(self, n, want):
        el = want[1] if want[0] == "L" else "?"
        g = n.generators
        self.env.append({"loop!": True})
        saved = dict(self.names)
        try:
            if len(g) == 1 and not g[0].ifs or self.simple(n, g) and not any(q.ifs for q in g):
                head, tail = "", ""
                for i, q in enumerate(g):
                    c, _, t, own = self.it(q.iter, q.target)
                    p = self.pattern(q.target, t, own)
                    mv = "move " if i else ""
                    head += f"{c}.{'map' if i == len(g) - 1 else 'flat_map'}({mv}|{p}| "
                    tail += ")"
                e = self.x(n.elt, el)
                t = el if el != "?" else "F" if e.t == "I" and False else e.t
                return E(head + self.to(e, t) + tail + ".collect::<Vec<_>>()", ("L", t))
            out, shut = "{ let mut list = Vec::new(); ", ""
            for q in g:
                _, c, t, own = self.it(q.iter, q.target)
                out += f"for {self.pattern(q.target, t, own)} in {c} {{ "
                shut += "} "
                for i in q.ifs:
                    out += f"if {self.cond(i)} {{ "
                    shut += "} "
            e = self.x(n.elt, el)
            t = el if el != "?" else e.t
            return E(out + f"list.push({self.to(e, t)}); " + shut + "list }", ("L", t))
        finally:
            self.env.pop()

    x_GeneratorExp = x_ListComp

    def x_Dict(self, n, want):
        """{side: (a, b)} as a list of pairs; an opening; the openings of each wall"""
        keys = [k.value if isinstance(k, ast.Constant) else None for k in n.keys]
        if "kind" in keys and set(keys) <= set(OPEN):
            self.uses.add("village::Opening")
            vs = {k: self.to(self.x(q, OPEN[k]), OPEN[k]) for k, q in zip(keys, n.values)}
            rest = "" if len(vs) == len(OPEN) else ", ..Default::default()"
            return E("Opening { " + ", ".join(k if k == q else f"{k}: {q}" for k, q in vs.items()) + rest + " }", "OPEN")
        if keys and set(keys) <= {"front", "right", "back", "left"}:
            cs = [self.x(q, ("L", "OPEN")) for q in n.values]
            if all(e.t == ("L", "OPEN") for e in cs): return E("vec![" + ", ".join(f'("{k}", {self.to(e, e.t)})' for k, e in zip(keys, cs)) + "]", FACES)
        t = ("T", ("S", ("N", 2)))
        vs = [self.x(q) for q in n.values]
        if not vs or any(e.t != t[1][1] for e in vs) or any(self.x(k).t != "S" for k in n.keys): raise No("dictionary")
        return E("vec![" + ", ".join(f"({self.x(k).c}, {e.c})" for k, e in zip(n.keys, vs)) + "]", ("L", t))

    def x_Set(self, n, want): return self.x_List(ast.copy_location(ast.List(n.elts, ast.Load()), n), want)  # sides of a deck, in the order written

    def x_Lambda(self, n, want): return self.closure(n, [ast.Return(n.body)], tuple(a.arg for a in n.args.args), n)

    def x_NoneType(self, n, want): raise No("no value")

    # ---- calls
    def x_Call(self, n, want):
        f = n.func
        if isinstance(f, ast.Name): return self.call(n, f.id, want)
        if isinstance(f, ast.Attribute):
            b = f.value
            if isinstance(b, ast.Name) and b.id in ("math", "np", "config", "Manifold", "CrossSection"): return getattr(self, "m_" + b.id)(n, f.attr, want)
            if isinstance(b, ast.Attribute) and f.attr == "norm": 
                e = self.x(n.args[0])
                if e.t == ("N", 2):
                    self.uses.add("village::len2")
                    return E(f"len2({e.c})", "F")
                if e.t != ("N", 3): raise No("norm")
                return E(self.par(e, 10) + ".len()", "F")
            if isinstance(b, ast.Attribute) and f.attr == "default_rng":
                self.uses.add("crate::rng::Rng")
                s = self.x(n.args[0])
                return E(f"Rng::new({s.c if s.c.isdigit() else self.par(s, 9) + ' as u64'})", "R")
            return self.method(n, b, f.attr, want)
        raise No("call")

    def spread(self, n, ps):
        """Arguments by parameter; a starred point is written out."""
        pre, got, i = "", {}, 0
        for a in n.args:
            if isinstance(a, ast.Starred):
                e = self.x(a.value)
                if e.t[0] != "N": raise No("star")
                c = e.c
                if not re.fullmatch(r"[\w.\[\]]+", c):
                    q = "p" if not pre else f"p{pre.count('let ') + 1}"  # a second starred argument needs its own name
                    pre, c = pre + f"let {q} = {c}; ", q
                for k in range(e.t[1]):
                    got[ps[i].name] = E(f"{c}[{k}]", "F")
                    i += 1
            else:
                if i >= len(ps): raise No("arguments")
                got[ps[i].name] = a
                i += 1
        for k in n.keywords:
            if k.arg: got[k.arg] = k.value
            elif getattr(k.value, "id", "") == "SEWER_CLIP":
                self.uses.add("ruin::SEWER_CLIP")
                got.update({q: E(f"SEWER_CLIP[{j}]", "F") for j, q in enumerate(("bar", "r", "reach"))})
            elif (d := self.get(getattr(k.value, "id", ""))) and d[0][0] == "KW": got.update(d[0][1])
            else: raise No("double star")
        return pre, got

    def put_args(self, n, ps, cfg, skip=()):
        pre, got = self.spread(n, ps)
        if bad := set(got) - {p.name for p in ps}: raise No("argument " + ", ".join(map(str, bad)))
        cs = ["cfg"] * cfg
        for p in ps:
            if p.t in ("N", "SKIP"): continue
            a = got.get(p.name, p.default)
            if a is None: raise No("no value for " + p.name)
            cs.append(a.c if isinstance(a, E) else self.arg(a, p.t))
        return pre, cs

    def call(self, n, f, want):
        v = self.get(f)
        if v and v[0][0] == "Fn":
            if len(v[0]) < 3: raise No("function value")
            pre, cs = self.put_args(n, v[0][1], False)
            for h in v[0][3] if len(v[0]) > 3 else ():
                q = self.get(h)
                cs.append(self.name(h) if q[1] == "r" else "&mut " + self.name(h))
                self.mutate(h)
            return self.wrap(pre, f"{self.name(f)}({', '.join(cs)})", v[0][2])
        if v and v[0] == "Noise3":
            self.uses.add("crate::geom::v")
            return E(f"{self.name(f)}.at(v({', '.join(map(self.f, n.args))}))", "F")
        w = self.w.find(self.m, f)
        if w == ("vkit", "cyl"):
            ps = [Par(q, "F", None) for q in "xyzrh"] + [Par("seg", "O", None), Par("r2", "F", None)]
            pre, got = self.spread(n, ps)
            g = lambda k: got[k].c if isinstance(got[k], E) else self.f(got[k])
            seg = self.to(self.x(got["seg"]), "U") if "seg" in got else "cfg.seg(48)"
            if "r2" in got:
                self.uses.add("village::cone")
                return self.wrap(pre, f"cone({g('x')}, {g('y')}, {g('z')}, {g('r')}, {g('r2')}, {g('h')}, {seg})", "M")
            self.uses.add("village::cyl")
            return self.wrap(pre, f"cyl({g('x')}, {g('y')}, {g('z')}, {g('r')}, {g('h')}, {seg})", "M")
        if w and w[0] == "config" or f in ("fdm_pick", "fdm_min"):
            if f == "fdm_min": return E(f"cfg.fdm_min({self.f(n.args[0])}, {self.f(n.args[1])})", "F")
            a, b = self.x(n.args[0]), self.x(n.args[1])
            t = "F" if "F" in (a.t, b.t) or want == "F" else a.t
            if t != "F" and not (a.t == b.t == "I"): t = tt.join(a.t, b.t)
            return E(f"cfg.{'pick' if t == 'F' else 'choose'}({self.to(a, t)}, {self.to(b, t)})", t)
        if w and w not in KIT and w[0] in HOME and self.w.stack_hull(w):
            self.uses.add("village::hull")
            if len(n.args) == 1 and isinstance(n.args[0], ast.Starred): return E(f"hull({self.arg(n.args[0].value, ('L', 'M'))})", "M")
            return E(f"hull(&{self.array(n.args, 'M')})", "M")
        if w == ("vkit", "prism") and (len(n.args) > 3 or any(k.arg in ("A", "O") for k in n.keywords)):
            self.uses.add("village::prism_on")
            k = {**{q: a for q, a in zip(("poly", "e0", "e1", "A", "O"), n.args)}, **{q.arg: q.value for q in n.keywords}}
            m = self.x(k["A"]) if "A" in k else E("CYC", "M3")
            if "A" not in k: self.uses.add("village::CYC")
            if m.t != "M3": raise No("matrix")
            if "O" not in k: self.uses.add("crate::geom::v")
            return E(f"prism_on({self.arg(k['poly'], ('L', ('N', 2)))}, {self.f(k['e0'])}, {self.f(k['e1'])}, {m.c}, {self.to(self.x(k['O']), ('N', 3)) if 'O' in k else 'v(0.0, 0.0, 0.0)'})", "M")
        if w and (w in KIT or w[0] in HOME and w[1] in self.w.mod(w[0]).defs):
            ps, res, cfg, path = self.w.sig(*w)
            self.uses.add(path.removesuffix("::new") if path else w)
            pre, cs = self.put_args(n, ps, cfg)
            if w in KIT and w[1] in ("cyl_x", "cyl_y", "rod") and "seg" not in self.spread(n, ps)[1]: cs[-1] = f"cfg.seg({'48' if w[1] != 'rod' else cs[-1]})"
            fn = "::".join(path.split("::")[1:]) if path else self.fn_name(w)
            return self.wrap(pre, f"{fn}({', '.join(cs)})", res)
        if w and w[0] == "sdf": return self.prim(n, f)
        return self.builtin(n, f, want)

    def fn_name(self, w): return {"crate": "wooden_crate", "loop": "arrow_loop"}.get(n := w[1].strip("_").lower(), n)

    def wrap(self, pre, c, t): return E(f"{{ {pre}{c} }}" if pre else c, t)

    def prim(self, n, f):
        pt = lambda q: self.to(self.x(q), ("N", 3))
        name = {"Box": "Cuboid"}.get(f, f)
        self.uses.add("crate::sdf::" + name)
        a = n.args
        if f in ("Box", "Ellipsoid"):
            self.uses.add("crate::geom::M3")
            rot = "M3::ID" if len(a) == (3 if f == "Box" else 2) else self.x(a[-1]).c
            return E(f"{name}({pt(a[0])}, {pt(a[1])}, {self.f(a[2]) + ', ' if f == 'Box' else ''}{rot})", "P")
        if f == "Cone": return E(f"Cone({pt(a[0])}, {pt(a[1])}, {self.f(a[2])}, {self.f(a[3])})", "P")
        if f == "Sphere": return E(f"Sphere({pt(a[0])}, {self.f(a[1])})", "P")
        if f == "Displace": return E(f"Displace({self.x(a[0]).c}, {self.x(a[1]).c}.clone(), {self.f(a[2])})", "P")
        if f == "Func": return E(f"Func({self.x(a[0]).c}, {pt(a[1])}, {pt(a[2])})", "P")
        if f == "Noise3": return E(f"Noise3::new({self.f(a[0])}, {self.par(self.x(a[1]), 9)} as u64)", "Noise3") if not self.uses.discard("crate::sdf::Noise3") and not self.uses.add("crate::noise::Noise3") else None
        raise No("primitive " + f)

    def builtin(self, n, f, want):
        a = n.args
        if f in ("min", "max"):
            if len(a) == 1:
                if n.keywords:
                    self.uses.add("crate::mesh::largest")
                    if "volume" in ast.unparse(n.keywords[0]) and ast.unparse(a[0]).endswith(".decompose()"): return E(f"largest({self.val(self.x(a[0].func.value))})", "M")
                    raise No("max by key")
                c, _, t, _ = self.it(a[0]) if not isinstance(a[0], ast.GeneratorExp) else (self.x(a[0]).c.removesuffix(".collect::<Vec<_>>()"), 0, "F", 0)
                return E(f"{c}.fold({'f64::INFINITY' if f == 'min' else 'f64::NEG_INFINITY'}, f64::{f})", "F")
            es = [self.x(q) for q in a]
            t = "F" if any(e.t == "F" for e in es) or want == "F" else "I"
            es = [E(self.to(e, t), t, "v", e.p if e.t == t or e.c.isdigit() else 8) for e in es]
            es.sort(key=lambda e: bool(re.fullmatch(r"-?[\d.]+", e.c)) or e.c.startswith("cfg.pick") and False)
            c = self.recv(es[0])
            for e in es[1:]: c += f".{f}({e.c})"
            return E(c, t)
        if f == "abs":
            e = self.x(a[0])
            return E(self.recv(e) + ".abs()", e.t)
        if f == "len":
            e = self.x(a[0])
            return E(self.par(e, 10) + ".len()", "U")
        if f == "float": return self.x(a[0], "F")
        if f == "int":
            e = self.x(a[0])
            if e.t != "F": return e
            if isinstance(a[0], ast.Call) and getattr(a[0].func, "id", "") == "round": return self.x(a[0])
            return E(self.par(e, 9) + " as i64", "I", "v", 8)
        if f == "round": return E(self.par(self.x(a[0], "F"), 10) + ".round_ties_even() as i64", "I", "v", 8)
        if f == "sorted":
            e = self.x(a[0])
            if e.t == ("N", 2):
                self.uses.add("village::minmax")
                return E(f"minmax{e.c.replace('[', '(', 1)[:-1]})" if e.c[0] == "[" else f"minmax({e.c}[0], {e.c}[1])", ("N", 2))
        if f in ("any", "all") and isinstance(a[0], ast.GeneratorExp) and len(a[0].generators) == 1:
            g = a[0].generators[0]
            self.env.append({})
            c, _, t, own = self.it(g.iter, g.target)
            p = self.pattern(g.target, t, own)
            r = f"{c}.{f}(|{p}| {self.cond(a[0].elt)})"
            self.env.pop()
            return E(r, "B")
        if f == "tuple" and want[0] == "T" and isinstance(a[0], ast.GeneratorExp) and isinstance(a[0].generators[0].iter, ast.Tuple):  # tuple(f(m) for m in (a, b))
            g, cs = a[0].generators[0], []
            for q in g.iter.elts:
                self.env.append({})
                e = self.x(q)
                self.env[-1][g.target.id] = [e.t, e.own, None, False]
                self.names[g.target.id] = e.c
                cs.append(self.x(a[0].elt).c)
                self.env.pop()
            return E(f"({', '.join(cs)})", want)
        if f == "Manifold" and not a: return E("Manifold::empty()", "M")
        if f == "CrossSection":
            self.uses.add("village::section")
            return E(f"section({self.arg(a[0].elts[0], ('L', ('N', 2)))})", "X")
        if f == "tuple" and isinstance(a[0], ast.GeneratorExp) and (q := self.x(a[0].generators[0].iter)).t == ("N", 3):
            c = self.x(a[0], ("L", "F")).c.replace(".into_iter().map(", ".map(", 1).removesuffix(".collect::<Vec<_>>()")
            self.uses.add("crate::geom::V3")
            return E(f"V3({c})", ("N", 3))
        if f == "tuple":
            e = self.x(a[0], ("L", "F")) if not isinstance(a[0], ast.Name) else self.x(a[0])
            return e
        if f == "list":
            if isinstance(a[0], ast.Name): return self.x(a[0])
            c, _, t, _ = self.it(a[0])
            return E(c + ".collect::<Vec<_>>()", ("L", t))
        if f == "sum" and isinstance(a[0], ast.GeneratorExp): return E(self.x(a[0]).c.removesuffix(".collect::<Vec<_>>()") + ".sum::<f64>()", "F")
        if f == "map" or f == "range": raise No(f)
        if f == "dict" and {k.arg for k in n.keywords} <= set(HOLE):
            self.uses.add("ruin::Hole")
            rest = "" if len(n.keywords) == len(HOLE) else ", ..Default::default()"
            return E("Hole { " + ", ".join(f"{k.arg}: {self.x(k.value).c if k.arg in HOLE[4:] else self.f(k.value)}" for k in n.keywords) + rest + " }", "Hole")
        raise No("call of " + f)

    def m_config(self, n, f, want):
        if f in ("fdm_pick", "fdm_min"): return self.call(n, f, want)
        if f == "min_feature": return E("cfg.min_feature()", "F")
        if f == "seg": return E(f"cfg.seg({self.to(self.x(n.args[0]), 'U')})", "U")
        if f in ("r_haft", "r_feature", "vox"): return E(f"cfg.{f}({self.f(n.args[0])})", "F")
        raise No("config." + f)

    def m_math(self, n, f, want):
        a = n.args
        one = {"sin": "sin", "cos": "cos", "tan": "tan", "sqrt": "sqrt", "radians": "to_radians", "degrees": "to_degrees", "acos": "acos", "asin": "asin", "atan": "atan", "exp": "exp", "ceil": "ceil", "floor": "floor"}
        if f in one:
            e = E(f"{self.recv(self.x(a[0], 'F'))}.{one[f]}()", "F")
            return E(e.c + " as i64", "I", "v", 8) if f in ("ceil", "floor") else e
        if f in ("hypot", "atan2", "copysign"): return E(f"{self.recv(self.x(a[0], 'F'))}.{f}({self.f(a[1])})", "F")
        raise No("math." + f)

    def m_np(self, n, f, want):
        a = n.args
        same = {"sqrt": "sqrt", "abs": "abs", "sin": "sin", "cos": "cos", "tan": "tan", "exp": "exp", "radians": "to_radians", "deg2rad": "to_radians", "degrees": "to_degrees", "arcsin": "asin", "arccos": "acos", "arctan": "atan"}
        if f in ("array", "asarray"):
            if isinstance(a[0], ast.List) and len(a[0].elts) == 3 and all(isinstance(q, ast.List) and len(q.elts) == 3 for q in a[0].elts):  # rows; M3 holds columns
                self.uses |= {"crate::geom::M3", "crate::geom::v"}
                return E("M3([" + ", ".join("v(" + ", ".join(self.f(q.elts[i]) for q in a[0].elts) + ")" for i in range(3)) + "])", "M3")
            if isinstance(a[0], (ast.List, ast.Tuple)) and len(a[0].elts) in (2, 3) and not any(isinstance(q, (ast.Starred, ast.List, ast.Tuple)) for q in a[0].elts):
                es = [self.x(q) for q in a[0].elts]
                if all(e.t in ("F", "I", "U") for e in es): return self.numbers([self.to(e, "F") for e in es])
            e = self.x(a[0])
            if e.t[0] == "N" or e.t[0] == "L": return e
            raise No("np.array")
        if f == "eye" and lit(a[0]) == 3:
            self.uses.add("crate::geom::M3")
            return E("M3::ID", "M3")
        if f in same:
            if isinstance(a[0], (ast.Tuple, ast.List)): return E(f"{self.array(a[0].elts, 'F')}.map(f64::{same[f]}).to_vec()", ("L", "F"))
            e = self.x(a[0], "F")
            if e.t == ("L", "F"): return E((e.c.removesuffix(".collect::<Vec<_>>()") if e.c.endswith(".collect::<Vec<_>>()") else self.par(e, 10) + ".into_iter()") + f".map(f64::{same[f]}).collect::<Vec<_>>()", e.t)
            return E(f"{self.recv(e)}.{same[f]}()", "F")
        if f == "sign":
            self.uses.add("village::sign")
            return E(f"sign({self.f(a[0])})", "F")
        if f in ("concatenate", "vstack") and isinstance(a[0], (ast.List, ast.Tuple)):
            es = [self.x(q) for q in a[0].elts]
            if all(e.t == es[0].t and e.t[0] == "L" for e in es): return E(f"[{', '.join(self.to(e, e.t) for e in es)}].concat()", es[0].t)
        if f in ("minimum", "maximum"): return self.builtin(n, f[:3], "F")
        if f == "clip": return E(f"{self.recv(self.x(a[0], 'F'))}.clamp({self.f(a[1])}, {self.f(a[2])})", "F")
        if f == "arctan2": return E(f"{self.recv(self.x(a[0], 'F'))}.atan2({self.f(a[1])})", "F")
        if f in ("zeros_like", "ones_like"): return E("0.0" if f[0] == "z" else "1.0", "F")
        if f == "zeros" and lit(a[0]) == 3: return self.numbers(["0.0"] * 3)
        if f == "where": return E(f"if {self.cond(a[0])} {{ {self.f(a[1])} }} else {{ {self.f(a[2])} }}", "F", "v", 1)
        if f == "linspace": return E(self.it(n)[0] + ".collect::<Vec<_>>()", ("L", "F"))
        if f == "arange":
            if len(a) == 1: return E(f"(0..{lit(a[0])}).map(f64::from).collect::<Vec<_>>()", ("L", "F"))
            self.uses.add("village::arange")
            return E(f"arange({', '.join(map(self.f, a))}{', 1.0' if len(a) == 2 else ''})", ("L", "F"))
        if f == "interp" and len(a) == 2 and re.fullmatch(r"\*zip\(\*.+\)", ast.unparse(a[1])):  # np.interp(z, *zip(*profile))
            self.uses.add("underdark::profile")
            return E(f"profile({self.arg(a[1].value.args[0].value, ('L', ('N', 2)))}, {self.f(a[0])})", "F")
        if f == "interp":
            self.uses.add("crate::geom::interp")
            return E(f"interp({self.f(a[0])}, {self.arg(a[1], ('L', 'F'))}, {self.arg(a[2], ('L', 'F'))})", "F")
        if f == "cross": return E(f"{self.par(self.x(a[0]), 10)}.cross({self.to(self.x(a[1], ('N', 3)), ('N', 3))})", ("N", 3))
        if f == "dot": return E(f"{self.par(self.x(a[0]), 10)}.dot({self.to(self.x(a[1]), ('N', 3))})", "F")
        raise No("np." + f)

    def m_Manifold(self, n, f, want):
        a, kit = n.args, lambda q: self.uses.add("village::" + q)
        if f == "batch_hull":
            kit("hull")
            return E(f"hull({self.arg(a[0], ('L', 'M'))})", "M")
        if f == "hull_points":
            kit("hull_points")
            return E(f"hull_points({self.arg(a[0], ('L', ('N', 3)))})", "M")
        if f == "sphere":
            kit("sphere")
            return E(f"sphere({self.f(a[0])}, {self.to(self.x(a[1]), 'U')})", "M")
        if f == "cylinder":
            kit("cylinder")
            r2 = self.f(a[2]) if len(a) > 2 else self.f(a[1])
            return E(f"cylinder({self.f(a[0])}, {self.f(a[1])}, {r2}, {self.to(self.x(a[3]), 'U')})", "M")
        if f == "extrude" and len(a) == 2 and not n.keywords: return E(f"Manifold::extrude({self.ref(self.x(a[0]))}, {self.f(a[1])})", "M")
        if f == "revolve":
            kit("revolve" if len(a) == 2 else "revolve_part")
            return E(f"revolve{'_part' * (len(a) == 3)}({self.ref(self.x(a[0]))}, {self.to(self.x(a[1]), 'U')}{', ' + self.f(a[2]) if len(a) == 3 else ''})", "M")
        raise No("Manifold." + f)

    def m_CrossSection(self, n, f, want):
        self.uses.add("CrossSection")
        if f == "circle": return E(f"CrossSection::circle({self.f(n.args[0])}, {self.to(self.x(n.args[1]), 'U')} as i32)", "X")
        raise No("CrossSection." + f)

    def method(self, n, b, f, want):
        a = n.args
        if isinstance(b, ast.Name) and f in ("append", "extend") and (v := self.get(b.id)): raise No("statement in an expression")
        r = self.x(b)
        if r.t == FACES and f == "get":
            self.uses.add("village::face_ops")
            return E(f"face_ops({self.ref(r)}, {self.x(a[0]).c})", ("L", "OPEN"), "r")
        if r.t == "OPEN" and f == "get": return E(f"{r.c}.{a[0].value}", OPEN[a[0].value], "p")
        if r.t == "R": return self.random(r, n, f)
        c = self.par(r if r.own != "m" else r, 10)
        if r.t in ("M", "X"):
            if f in ("rotate", "translate", "scale", "mirror"):
                q = a[0]
                k = 3 if r.t == "M" else 2
                if f == "mirror": return E(f"{c}.mirror([{', '.join(map(self.f, q.elts))}])", r.t)
                if isinstance(q, ast.Tuple) and len(q.elts) == k: return E(f"{c}.{f}({', '.join(map(self.f, q.elts))})", r.t)
                if isinstance(q, ast.BinOp) and isinstance(q.op, ast.Mult) and isinstance(q.left, ast.Tuple) and len(q.left.elts) == 1 and lit(q.right) == 3:  # (s,) * 3
                    k_ = self.f(q.left.elts[0])
                    return E(f"{c}.{f}({k_}, {k_}, {k_})" if re.fullmatch(r"[\w.]+", k_) else f"{{ let s = {k_}; {c}.{f}(s, s, s) }}", r.t)
                e = self.x(q)
                if r.t == "X" and e.t == "F": return E(f"{c}.{f}({e.c})", "X")
                if f == "translate" and e.t == ("N", 3):
                    self.uses.add("village::at")
                    return E(f"at({self.ref(r)}, {e.c})", "M")
                if e.t[0] == "N" and re.fullmatch(r"\w+", e.c): return E(f"{c}.{f}({', '.join(f'{e.c}[{i}]' for i in range(k))})", r.t)
            if f == "extrude": return E(f"Manifold::extrude({self.ref(r)}, {self.f(a[0])})", "M")
            if f == "offset" and r.t == "X":
                self.uses.add("manifold_csg::JoinType")
                join = a[1].attr if len(a) > 1 else "Round"
                seg = f"{self.x(a[3]).c} as i32" if len(a) > 3 else "0"
                return E(f"{c}.offset({self.f(a[0])}, JoinType::{join}, {self.f(a[2]) if len(a) > 2 else '2.0'}, {seg})", "X")
            if f == "bounding_box":
                self.uses.add("village::bounds")
                return E(f"bounds({self.ref(r)})", ("N", 6))
            if f == "is_empty": return E(c + ".is_empty()", "B")
            if f in ("translate", "rotate", "scale") and (e := self.x(a[0])).t == ("N", 3): return E(f"{{ let q = {e.c}; {c}.{f}(q[0], q[1], q[2]) }}", "M")
            if f == "volume": return E(c + ".volume()", "F")
            if f == "transform" and (q := re.fullmatch(r"np\.array\(\[\[1, 0, 0, 0\], \[0, 1, (.+?), (.+)\], \[0, 0, 1, 0\]\], float\)", ast.unparse(a[0]))):
                self.uses.add("underdark::shear")
                l = a[0].args[0].elts[1].elts
                return E(f"shear({self.ref(r)}, {self.f(l[2])}, {self.f(l[3])})", "M")
            if f == "transform" and isinstance(a[0], ast.Call) and ast.unparse(a[0].func) == "np.array" and all(isinstance(q, ast.List) and len(q.elts) == 4 for q in a[0].args[0].elts):
                self.uses |= {"village::place", "crate::geom::M3", "crate::geom::v"}
                cs = ["v(" + ", ".join(self.f(q.elts[i]) for q in a[0].args[0].elts) + ")" for i in range(4)]
                return E(f"place({self.ref(r)}, M3([{', '.join(cs[:3])}]), {cs[3]})", "M")
            if f == "decompose": return E(c + ".decompose()", ("L", "M"))
        if r.t == "FL" and f == "to_manifold":
            self.uses.add("village::solid")
            return E(f"solid({r.c})", "M")
        if r.t == "Surface" and (r.t, f) in METHOD:
            ps, res = METHOD[r.t, f]
            ps = [Par(q.split(":")[0], ty(q.split(":", 1)[1].split("=")[0]), ast.parse(q.split("=")[1], mode="eval").body if "=" in q else None) for q in ps.split()]
            return E(f"{c}.{f}({', '.join(self.put_args(n, ps, False)[1])})", res)
        raise No(f"method {f} of {r.t}")

    def random(self, r, n, f):
        a = n.args
        if any(isinstance(q, ast.Starred) for q in a):
            e = self.x(a[0].value)
            return E(f"{r.c}.uniform({e.c}[0], {e.c}[1])", "F")
        if f == "uniform" and not a: return E(f"{r.c}.unit()", "F")
        if f == "choice" and len(a) == 1: return E(f"{r.c}.choice({self.arg(a[0], ('L', 'F'))})", "F")
        if f == "uniform" and len(a) == 2: return E(f"{r.c}.uniform({self.f(a[0])}, {self.f(a[1])})", "F")
        if f == "uniform" and len(a) == 3: return E(f"{r.c}.uniforms({self.f(a[0])}, {self.f(a[1])}, {self.to(self.x(a[2]), 'U')})", ("L", "F"))
        if f == "normal":
            if len(a) == 3: return E(f"{r.c}.normal3({self.f(a[0])}, {self.f(a[1])})", ("N", 3))
            return E(f"{r.c}.normal({self.f(a[0]) if a else '0.0'}, {self.f(a[1]) if a else '1.0'})", "F")
        if f == "integers" and len(a) == 1: return E(f"{r.c}.integers(0, {self.x(a[0]).c})", "I")
        if f == "integers" and len(a) == 2: return E(f"{r.c}.integers({self.x(a[0]).c}, {self.x(a[1]).c})", "I")
        raise No("random " + f)

    # ---- closures
    def closure(self, n, body, lam=None, node=None):
        ps, res = self.w.params(self.m, n, lam)
        ps = tuple(p if p.t != "?" else p._replace(t="F") for p in ps)
        inner = {q.id for q in ast.walk(n) if isinstance(q, ast.Name) and isinstance(q.ctx, ast.Store)} | {p.name for p in ps}
        hidden = []
        for q in ast.walk(n):
            nm = q.id if isinstance(q, ast.Name) and isinstance(q.ctx, ast.Load) and self.get(q.id) and self.get(q.id)[0] == "R" else None
            if isinstance(q, ast.Call) and isinstance(q.func, ast.Attribute) and q.func.attr in ("append", "extend") and isinstance(q.func.value, ast.Name): nm = q.func.value.id
            if isinstance(q, ast.AugAssign) and isinstance(q.target, ast.Name) and q.target.id not in {p.name for p in ps}: nm = q.target.id if self.get(q.target.id) else None
            if nm and nm not in inner - {t.target.id for t in ast.walk(n) if isinstance(t, ast.AugAssign) and isinstance(t.target, ast.Name)} and nm not in hidden: hidden.append(nm)
        grid = [p.name for p in ps] == ["X", "Y", "Z"]
        kept = {p.name: self.names.get(p.name) for p in ps}
        for h in hidden: self.mutate(h)
        old_out, self.out = self.out, []
        self.env.append({"loop!": True})
        for p in ps:
            self.names.pop(p.name, None)
            self.put(p.name, p.t, "r" if p.t in ("M", "R", "Surface") or p.t[0] == "L" else "p")
        for h in hidden: self.env[-1][h] = [self.get(h)[0], "r", None, True]
        names = [self.name(p.name) for p in ps]
        if len(body) == 1 and isinstance(body[0], ast.Return) and lam:
            q = body[0].value
            if isinstance(q, ast.Call) and isinstance(q.func, ast.Attribute) and q.func.attr == "append":  # e = lambda ...: ops.append(...)
                self.stmt(ast.copy_location(ast.Expr(q), q))
                code, res = "{ " + " ".join(self.out) + " }", "N"
            else:
                e = self.x(q)
                res = "F" if e.t == "I" else e.t
                code = self.to(e, res)
        else:
            if res != "?" and res[0] == "N" and res == "N": res = "N"
            self.ret = res
            self.block(body)
            code = "{\n" + "\n".join(self.out) + "\n}"
        self.env.pop()
        self.out = old_out
        for k, q in kept.items():
            if q: self.names[k] = q
        if grid:
            self.uses |= {"crate::geom::V3"}
            code = re.sub(r"^\{\n", "", code) if code.startswith("{\n") else code + " }"
            for g, q in zip(names, "012"): pass
            return E(f"move |V3([{', '.join(names)}]): V3| {{ {code}", ("Fn", ps, "F", ()))
        args = [f"{q}: {rust(p.t, True)}" for q, p in zip(names, ps) if p.t != "N"] + [f"{self.name(h)}: &mut {rust(self.get(h)[0])}" for h in hidden]
        return E(f"|{', '.join(args)}| {code}", ("Fn", ps, res, tuple(hidden)))

    # ---- statements
    def comments(self, upto):
        for k in range(self.noted + 1, upto + 1):
            if k in self.mod.notes:
                t, whole = self.mod.notes[k]
                if t.startswith("noqa") or set(t) <= {"-", "="}: continue
                self.emit("// " + re.sub(r"^-+\s*", "", t))
        self.noted = max(self.noted, upto)

    def block(self, body):
        for i, q in enumerate(body):
            self.comments(q.lineno - 1 if hasattr(q, "lineno") else 0)
            if hasattr(q, "lineno") and not isinstance(q, (ast.For, ast.If, ast.While, ast.FunctionDef)): self.comments(q.end_lineno)
            elif hasattr(q, "lineno"): self.comments(q.lineno)
            mark, env = len(self.out), {k: list(v) if isinstance(v, list) else v for k, v in self.env[-1].items()}
            depth = len(self.env)
            try: self.stmt(q, body[i + 1:])
            except (No, KeyError, IndexError, TypeError, AttributeError, ValueError) as e:
                del self.out[mark:], self.env[depth:]
                self.env[-1].clear()
                self.env[-1].update(env)
                src = ast.unparse(q).splitlines()
                self.emit(f"// TODO ({type(e).__name__ + ': ' if not isinstance(e, No) else ''}{e}):")
                for s in src: self.emit("//   " + s)
                for t in ast.walk(q):
                    if isinstance(t, ast.Name) and isinstance(t.ctx, ast.Store) and not self.get(t.id): self.put(t.id, "?")

    def stmt(self, q, rest=()):
        if isinstance(q, ast.Expr):
            if isinstance(q.value, ast.Constant): return
            c = q.value
            if isinstance(c, ast.IfExp) and isinstance(c.orelse, ast.Constant): return self.stmt(ast.copy_location(ast.If(c.test, [ast.copy_location(ast.Expr(c.body), q)], []), q))
            if isinstance(c, ast.Call) and isinstance(c.func, ast.Attribute) and c.func.attr in ("append", "extend") and isinstance(c.func.value, ast.Name):
                l = c.func.value.id
                t = self.get(l)[0]
                el = t[1] if t[0] == "L" else "?"
                e = self.x(c.args[0], el if c.func.attr == "append" else t)
                if el == "?": self.get(l)[0] = ("L", e.t if c.func.attr == "append" else e.t[1])
                self.mutate(l)
                return self.emit(f"{self.name(l)}.{'push' if c.func.attr == 'append' else 'extend'}({self.to(e, el)});")
            return self.emit(self.x(c).c + ";")
        if isinstance(q, ast.Assign) and len(q.targets) == 1: return self.assign(q.targets[0], q.value, rest)
        if isinstance(q, ast.Assign) and len(q.targets) > 1 and all(isinstance(t, ast.Name) for t in q.targets):  # a = b = 1
            self.assign(q.targets[0], q.value, rest)
            for t in q.targets[1:]: self.assign(t, ast.copy_location(ast.Name(q.targets[0].id, ast.Load()), q), rest)
            return
        if isinstance(q, ast.AugAssign) and isinstance(q.target, ast.Name):
            t, name = self.get(q.target.id)[0], self.name(q.target.id)
            self.mutate(q.target.id)
            if t[0] == "L":
                if isinstance(q.op, ast.Add) and isinstance(q.value, (ast.List, ast.Tuple)) and len(q.value.elts) == 1 and t[1] != "?":
                    return self.emit(f"{name}.push({self.to(self.x(q.value.elts[0], t[1]), t[1])});")
                parts, r = [], q.value
                while isinstance(r, ast.BinOp) and isinstance(r.op, ast.Add):
                    parts.insert(0, r.right)
                    r = r.left
                for r in [r] + parts:
                    if isinstance(r, (ast.List, ast.Tuple)):
                        if not r.elts: continue
                        el = t[1] if t[1] != "?" else self.x_List(r, "?").t[1]
                        self.get(q.target.id)[0] = t = ("L", el)
                        self.emit(f"{name}.extend({self.array(r.elts, el)});")
                    else:
                        e = self.x(r, t)
                        if t[1] == "?": self.get(q.target.id)[0] = t = e.t
                        c = self.to(e, t).removesuffix(".collect::<Vec<_>>()")
                        self.emit(f"{name}.extend({c});")
                return
            op = {ast.Add: "+", ast.Sub: "-", ast.Mult: "*", ast.Div: "/"}[type(q.op)]
            if t[0] == "N" or t == "M":
                e = self.x(ast.copy_location(ast.BinOp(ast.copy_location(ast.Name(q.target.id, ast.Load()), q.target), q.op, q.value), q))
                return self.emit(f"{name} = {e.c};")
            return self.emit(f"{name} {op}= {self.to(self.x(q.value, t), t)};")
        if isinstance(q, ast.For):
            _, c, t, own = self.it(q.iter, q.target)
            self.env.append({"loop!": True})
            self.emit(f"for {self.pattern(q.target, t, own)} in {c} {{")
            self.block(q.body)
            self.env.pop()
            return self.emit("}")
        if isinstance(q, ast.While):
            self.env.append({"loop!": True})
            self.emit(f"while {self.cond(q.test)} {{")
            self.block(q.body)
            self.env.pop()
            return self.emit("}")
        if isinstance(q, ast.If):
            if re.fullmatch(r"(\w+) is None", t := ast.unparse(q.test)) and not q.orelse and len(q.body) == 1 and isinstance(q.body[0], ast.Assign) and ast.unparse(q.body[0].targets[0]) == t[:-8] and (v := self.get(t[:-8]))[0][0] == "O":
                self.emit(f"let {self.name(t[:-8])} = {self.name(t[:-8])}.unwrap_or({self.to(self.x(q.body[0].value, v[0][1]), v[0][1])});")
                return self.put(t[:-8], v[0][1], "p", len(self.out) - 1)
            c = self.cond(q.test)
            if c == "false": return self.block(q.orelse)
            after = {n.id for r in rest for n in ast.walk(r) if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Load)}
            sets = lambda b: {n.id for r in b for n in ast.walk(r) if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Store)}
            new = [] if not q.orelse else sorted(n for n in sets(q.body) & sets(q.orelse) & after if not self.get(n))
            for n in new:
                self.emit(f"let {self.name(n)};")
                self.put(n, "??")
            self.emit(f"if {c} {{")
            self.scoped(q.body)
            o = q.orelse
            while len(o) == 1 and isinstance(o[0], ast.If):
                self.emit(f"}} else if {self.cond(o[0].test)} {{")
                self.scoped(o[0].body)
                o = o[0].orelse
            if o:
                self.emit("} else {")
                self.scoped(o)
            return self.emit("}")
        if isinstance(q, ast.Continue): return self.emit("continue;")
        if isinstance(q, ast.Break): return self.emit("break;")
        if isinstance(q, (ast.Pass, ast.ImportFrom)): return
        if isinstance(q, ast.Assert): return self.emit(f"assert!({self.cond(q.test)}{', ' + self.x(q.msg).c if isinstance(q.msg, ast.Constant) else ''});")
        if isinstance(q, ast.Return): return self.give(q, bool(rest))
        if isinstance(q, ast.FunctionDef):
            old = getattr(self, "ret", None)
            doc = isinstance(q.body[0], ast.Expr) and isinstance(q.body[0].value, ast.Constant)
            e = self.closure(q, q.body[doc:])
            self.ret = old
            self.emit(f"let {self.name(q.name)} = {e.c};")
            return self.put(q.name, e.t, "p", len(self.out) - 1)
        raise No(type(q).__name__)

    def scoped(self, body):
        self.env.append({})
        self.block(body)
        self.env.pop()

    def give(self, q, more):
        if self.model and len(self.env) == 1 and isinstance(q.value, ast.Dict):
            pieces = ", ".join(f'("{k.value}", {self.to(self.x(v), "M")})' for k, v in zip(q.value.keys, q.value.values))
            room = [d for d in self.node.decorator_list if isinstance(d, ast.Call) and d.func.id == "make_room"]
            if room:
                self.uses.add("village::make_room")
                self.emit(f"let mut pieces = vec![{pieces}];")
                kw = {"limit": "60.0", "reach": "80.0", **{k.arg: self.f(k.value) for k in room[0].keywords}}
                for p in room[0].args: self.emit(f'make_room(&mut pieces, "{p.elts[0].value}", "{p.elts[1].value}", {kw["limit"]}, {kw["reach"]});')
            if not self.m.startswith(("eth", "hell", "jungle", "ruin", "steppe", "ud")): return self.emit("Ok(Built { pieces, info: Vec::new() })" if room else f"Ok(Built {{ pieces: vec![{pieces}], info: Vec::new() }})")  # see filled(...) in village/buildings.py
            self.uses.add("underdark::filled")
            return self.emit(f"filled({'pieces' if room else f'vec![{pieces}]'})")
        c = "" if q.value is None else self.to(self.x(q.value, self.ret if self.ret != "N" else "?"), self.ret)
        deep = more or len(self.env) > getattr(self, "base", 1) or not self.tail(q)
        self.emit(f"return {c};" if deep else c)

    def tail(self, q):
        fn = [f for f in ast.walk(self.node) if isinstance(f, ast.FunctionDef) and f.body and f.body[-1] is q] or isinstance(q, ast.Return) and not hasattr(q, "lineno")
        return bool(fn)

    def assign(self, tg, val, rest):
        if isinstance(tg, ast.Tuple) and isinstance(val, ast.Tuple) and len(tg.elts) == len(val.elts):
            if any(isinstance(q, ast.Tuple) for q in tg.elts):
                for t, q in zip(tg.elts, val.elts): self.assign(t, q, rest)
                return
            some = [q for q in tg.elts if isinstance(q, ast.Name) and self.get(q.id) is None]
            if all(isinstance(q, ast.Name) and (some or q.id in self.env[-1] and self.env[-1][q.id][0] != "??") for q in tg.elts):
                es = []
                for t, q in zip(tg.elts, val.elts): es.append(self.first(t.id, q))
                if all(isinstance(q, ast.List) and not q.elts for q in val.elts):
                    for t, q in zip(tg.elts, val.elts): self.assign(t, q, rest)
                    return
                for t in tg.elts: self.fresh(t.id)
                self.emit(f"let ({', '.join(self.name(t.id) for t in tg.elts)}) = ({', '.join(self.to(e, e.t) for e in es)});")
                for t, e in zip(tg.elts, es): self.put(t.id, e.t, "p", len(self.out) - 1)
                return
            if all(isinstance(q, ast.Name) and (self.get(q.id) or [""])[0] == "??" for q in tg.elts):
                es = [self.first(t.id, q) for t, q in zip(tg.elts, val.elts)]
                for t, e in zip(tg.elts, es): self.get(t.id)[0] = e.t
                return self.emit(f"({', '.join(self.name(t.id) for t in tg.elts)}) = ({', '.join(self.to(e, e.t) for e in es)});")
            if all(isinstance(q, ast.Name) for q in tg.elts) and not all(self.get(q.id) for q in tg.elts): raise No("mixed assignment")
            for t in tg.elts: self.mutate(t.id)
            cs = [self.to(self.x(q, self.get(t.id)[0]), self.get(t.id)[0]) for t, q in zip(tg.elts, val.elts)]
            return self.emit(f"({', '.join(self.name(t.id) for t in tg.elts)}) = ({', '.join(cs)});")
        if isinstance(tg, ast.Tuple) and isinstance(val, ast.Call) and getattr(val.func, "attr", "") == "uniform" and len(val.args) == 3 and lit(val.args[2]) == len(tg.elts):  # a, b = rng.uniform(lo, hi, 2)
            one = ast.copy_location(ast.Call(val.func, val.args[:2], []), val)
            return self.assign(tg, ast.copy_location(ast.Tuple([one] * len(tg.elts), ast.Load()), val), rest)
        if isinstance(tg, ast.Tuple):
            e = self.x(val)
            for t in tg.elts:
                if isinstance(t, ast.Name): self.fresh(t.id)
            c = e.c
            if e.t[0] == "L" and isinstance(val, ast.ListComp) and c.startswith("[") and ".into_iter().map(" in c:  # a, b = [f(q) for q in (c, d)]
                e = E(c.replace(".into_iter().map(", ".map(", 1).removesuffix(".collect::<Vec<_>>()"), ("T", (e.t[1],) * len(tg.elts)))
                p = "[" + self.pattern(tg, e.t, "v")[1:-1] + "]"
            else: p = self.pattern(tg, e.t, "v")
            self.emit(f"let {p} = {self.to(e, e.t)};")
            for t in tg.elts:
                if isinstance(t, ast.Name) and t.id != "_": self.env[-1][t.id][2] = len(self.out) - 1
            return
        if isinstance(tg, ast.Subscript) and isinstance(tg.value, ast.Name):
            a = self.x(tg)
            self.mutate(tg.value.id)
            return self.emit(f"{a.c} = {self.to(self.x(val, a.t), a.t)};")
        if not isinstance(tg, ast.Name): raise No("assignment")
        old = self.get(tg.id)
        if isinstance(val, ast.Call) and getattr(val.func, "id", "") == "dict" and not val.args and all(k.arg and not isinstance(k.value, ast.Call) for k in val.keywords) \
                and all(isinstance(q, ast.keyword) or not (isinstance(q, ast.Name) and q.id == tg.id and isinstance(q.ctx, ast.Load)) or any(isinstance(c, ast.keyword) and c.arg is None and c.value is q for c in ast.walk(self.node)) for q in ast.walk(self.node)):
            return self.put(tg.id, ("KW", {k.arg: k.value for k in val.keywords}))  # written out where `**` uses it
        if isinstance(val, ast.BoolOp) and isinstance(val.op, ast.Or) and "default_rng" in ast.unparse(val.values[1]):
            if old[0] == "R": return
            e = self.x(val.values[1])
            if old[0] == "N":
                self.emit(f"let mut {self.name(tg.id)} = {e.c};")
                return self.put(tg.id, "R", "p", None)
            self.emit(f"let mut own = {e.c};")
            self.emit(f"let {self.name(tg.id)} = {self.name(tg.id)}.unwrap_or(&mut own);")
            return self.put(tg.id, "R", "r", None)
        if old and tg.id not in self.env[-1] and (old[0] == "??" or old[0] == "?" or old[1] == "p"):  # set in an outer block
            if old[0] == "??":
                e = self.first(tg.id, val)
                old[0] = e.t
                return self.emit(f"{self.name(tg.id)} = {self.to(e, e.t)};")
            e = self.x(val, old[0])
            if e.t == old[0] or old[0] == "F" or old[0][0] == e.t[0] or old[0] == ("L", "?"):
                if old[0] == ("L", "?"): old[0] = e.t
                self.mutate(tg.id)
                return self.emit(f"{self.name(tg.id)} = {self.to(e, old[0])};")
        e = self.first(tg.id, val)
        if e.t == ("L", "?"): note = ": Vec<_>"
        self.fresh(tg.id)
        self.emit(f"let {'mut ' if e.t == 'R' else ''}{self.name(tg.id)} = {self.to(e, e.t)};")
        self.put(tg.id, e.t, "p", None if e.t == "R" else len(self.out) - 1)

    def fresh(self, n):
        if not self.get(n): self.names.pop(n, None)

    def first(self, name, val):
        """The value of a new variable; a whole number that is no count is an f64."""
        t = "F" if all(isinstance(lit(q), int) for q in ([val.body, val.orelse] if isinstance(val, ast.IfExp) else [val])) and not self.w.counted(self.m, self.node, name) else "?"
        if isinstance(val, ast.IfExp) and t == "?" and lit(val.body) is None and lit(val.orelse) is None: t = "?"
        return self.x(val, t)


def doc(node, indent=""):
    d = ast.get_docstring(node) if isinstance(node, (ast.FunctionDef, ast.Module)) else None
    return "".join(f"/// {s}".rstrip() + "\n" for s in re.sub(r"\bcentre", "center", re.sub(r"\bcentred", "centered", d)).splitlines()) if d else ""


def function(world, m, name, model=None):
    """(Rust code, things it uses)"""
    node = world.mod(m).defs[name]
    f = Fn(world, m, node, model)
    ps, res, cfg, _ = world.sig(m, name)
    body = node.body[1:] if isinstance(node.body[0], ast.Expr) and isinstance(node.body[0].value, ast.Constant) else node.body
    f.noted, f.ret = body[0].lineno - 1, res
    for k in range(node.lineno, body[0].lineno):
        if k in world.mod(m).notes: f.noted = min(f.noted, k - 1)
    args = ["cfg: &Cfg"] * bool(cfg or model)
    if model:
        head = "pub fn build(cfg: &Cfg) -> Result<Built> {"
        f.put("seed", "I")
        f.emit(f"let seed = {ps[0].default.value};")
    else:
        for p in ps:
            if p.t == "N":
                f.put(p.name, "N")
                continue
            f.put(p.name, p.t, "r" if p.t in ("M", "R", "Surface") or p.t[0] in ("L", "Fn") else "p")
            args.append(f"{f.name(p.name)}: {rust(p.t, True)}")
        head = f"pub fn {f.fn_name((m, name))}({', '.join(args)})" + (f" -> {rust(res)}" if res != "N" else "") + " {"
    start = len(f.out)
    f.block(body)
    code = "\n".join(f.out)
    for p in ps:  # parameters that change
        n = f.name(p.name) if p.t != "N" and not model else None
        if n and re.search(rf"^{n} [-+*/]?= ", code, re.M): head = re.sub(rf"\b{n}: ", f"mut {n}: ", head, count=1)
    if model: code = re.sub(r"^let mut rng = Rng::new\(seed as u64\);", "let mut rng = Rng::new(seed);", code, flags=re.M) if "seed" not in code.split("Rng::new(seed as u64)", 1)[-1] else code
    del start
    return doc(node) + head + "\n" + code + "\n}\n", f.uses


def heading(uses, here, world, code):
    """The `use` lines for what a file needs."""
    paths = set()
    for u in uses:
        if isinstance(u, tuple):
            home = world.place.get(u)
            if home != here: paths.add(f"crate::kits::{home}::{u[1].strip('_') if u[1].isupper() else u[1].strip('_').lower()}")
        elif u.startswith(("crate::", "std::", "manifold_csg::")): paths.add(u)
        elif u == "CrossSection": paths.add("manifold_csg::CrossSection")
        elif u.split("::")[0] != here: paths.add("crate::kits::" + "::".join(u.split("::")[:2]))
    for word, path in (("Rng", "crate::rng::Rng"), ("Op", "crate::sdf::Op"), ("Prim", "crate::sdf::Prim"), ("V3", "crate::geom::V3"), ("Area", "crate::kits::underdark::Area"), ("Surface", "crate::kits::jungle::Surface"), ("Noise3", "crate::noise::Noise3")):
        if re.search(rf"\b{word}\b", code) and path.split("::")[-2] != here: paths.add(path)
    top = [w for w in ("Built", "Cfg", "Manifold", "Result") if re.search(rf"\b{w}\b", code)]
    if top: paths.add("crate::{" + ", ".join(top) + "}")
    by = {}
    for p in sorted(paths):
        if "{" in p: by[p] = None
        else: by.setdefault(p.rsplit("::", 1)[0], []).append(p.rsplit("::", 1)[1])
    return "".join(f"use {k};\n" if v is None else f"use {k}::{{{', '.join(sorted(v))}}};\n" for k, v in by.items())


def constant(world, m, name):
    f = Fn(world, m, ast.parse("def f(): pass").body[0])
    n = world.mod(m).consts[name]
    t = f.const_type(m, name)
    if t == "M3": return f"pub const {name.strip('_')}: M3 = {f.x(n, t).c};\n", f.uses
    if t[0] == "L" and not hasattr(n, "elts"): raise No("a computed list")
    if t[0] == "L": return f"pub const {name.strip('_')}: &[{rust(t[1])}] = &{f.array(n.elts, t[1])};\n", f.uses
    note = world.mod(m).notes.get(n.lineno)
    return (f"/// {note[0]}\n" if note else "") + f"pub const {name.strip('_')}: {rust(t)} = {f.to(f.x(n, t), t)};\n", f.uses


def ported(home, code):
    """Whether the kit has a function of that name already. Its parameters may differ: the compiler says so."""
    path, name = os.path.join(HERE, "src", "kits", home + ".rs"), re.search(r"\bfn (\w+)", code)
    if not name or not os.path.isfile(path): return False
    with open(path, encoding="utf-8") as f: return re.search(rf"\bpub fn {name[1]}\b", f.read()) is not None


def translate(src, runs, keys):
    """{path below src/: code} for the builders runs = [(module, function), ...] with their keys; kits hold what several share."""
    w = World(src, runs)
    need = {r: w.reach(*r, []) for r in runs}
    owners = {}
    for r, us in need.items():
        for u in us: owners.setdefault(u, []).append(r)
    w.place = {u: keys[rs[0]] if len(rs) == 1 and u[0] not in ("ud_kit", "jungle_kit") else HOME[u[0]] for u, rs in owners.items()}
    files = {}
    order = lambda u: (u[0], getattr(w.mod(u[0]).defs.get(u[1]) or w.mod(u[0]).consts.get(u[1]), "lineno", 0))
    for u in sorted(owners, key=order):
        fn = isinstance(w.mod(u[0]).defs.get(u[1]), ast.FunctionDef)
        try: code, uses = function(w, *u) if fn else constant(w, *u)
        except No as e:
            if fn: raise
            code, uses = "".join(f"// TODO {s}\n" for s in [f"constant ({e}):", *ast.unparse(w.mod(u[0]).consts[u[1]]).splitlines()]).replace("):\n", f"): {u[1]} =\n", 1), set()
        if fn and ported(w.place[u], code): continue
        if fn or all(code != q[1] for q in files.get(w.place[u], [])): files.setdefault(w.place[u], []).append((not fn, code, uses))
    for r in runs: files.setdefault(keys[r], []).insert(0, (False, *function(w, *r, model=keys[r])))
    out = {}
    for name, parts in files.items():
        parts.sort(key=lambda p: not p[0])
        code = "".join(p[1] for p in parts if p[0]) + "\n" + "\n".join(p[1] for p in parts if not p[0])
        model = name in keys.values()
        if model: code = re.sub(r"^pub (fn (?!build)|const)", r"\1", code, flags=re.M)
        code = heading(set().union(*(p[2] for p in parts)), name, w, code) + "\n" + code
        if model:
            r = next(r for r in runs if keys[r] == name)
            d = ast.get_docstring(w.mod(r[0]).defs[r[1]]) or name
            code = "".join(f"//! {s}".rstrip() + "\n" for s in d.splitlines()) + code.replace(doc(w.mod(r[0]).defs[r[1]]), "", 1)
        out[("models/" if model else "kits/") + name + ".rs"] = code
    return out
