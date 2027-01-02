"""Identification engraving on the underside of a detailed model's base.

Each base gets the figure's name and, where a stat block applies, its hit points, cut 0.4 mm into
the bottom face and mirrored so that it reads correctly when the miniature is turned over.

Hit points come from the System Reference Document monster data published by 5e-bits/5e-database
(src/2014/en/5e-SRD-Monsters.json for SRD 5.1, src/2024/en/5e-SRD-Monsters.json for SRD 5.2):
  1. a stat block with the figure's exact name in SRD 5.1;
  2. otherwise a stat block with the exact name in SRD 5.2 (Goblin Boss, Guard Captain);
  3. otherwise the SRD 5.1 stat block whose description covers the figure (the stat-block name is
     engraved in parentheses, e.g. "HP 4 (Commoner)": the SRD 5.1 Commoner covers "peasants, serfs,
     slaves, servants, pilgrims, merchants, artisans, and hermits").
Player characters have no fixed hit points and are marked "Player character". Figures with no SRD
stat block and no clear stand-in (Green Ooze, Twig Blight, Hooded Stranger) carry the name only.

The caller may add more stats ("AC 13", "CR 1/4"; the viewer's export window offers them). They are left out,
with a line in the output, where the base has no room for them.
"""
import functools

import numpy as np
from manifold3d import CrossSection, JoinType, Manifold

from . import config
from .bases import base_dims
from .fonts import truetype

DEPTH = 0.4  # engraving depth into the base bottom (mm)
MIN_SCALE = 0.6  # smallest text, relative to _em()
MIN_STAT_SCALE = 0.7  # optional stats must not push the text below this

# key -> second line. None: name only.
HP = {
    "primeval_owlbear": None,  # no SRD stat block: name only
    # monsters, SRD 5.1 exact name
    "giant_spider": "HP 26", "wolf": "HP 11", "dire_wolf": "HP 37", "giant_rat": "HP 7", "boar": "HP 11",
    "giant_bat": "HP 22", "owlbear": "HP 59", "ogre": "HP 59", "young_dragon": "HP 136", "ghost": "HP 45",
    "adult_green_dragon": "HP 207",  # SRD 5.2
    "ancient_green_dragon": "HP 402",  # SRD 5.2
    "bandit_captain": "HP 65", "zombie": "HP 22", "cultist": "HP 9", "bugbear": "HP 27", "mimic": "HP 58",
    "cultist_fanatic": "HP 44",  # SRD 5.2
    "cultist_hierophant": "HP 144",  # Monster Manual 2024
    "aberrant_cultist": "HP 137",  # Monster Manual 2024
    "death_cultist": "HP 127",  # Monster Manual 2024
    "elemental_cultist": "HP 135",  # Monster Manual 2024
    "fiend_cultist": "HP 127",  # Monster Manual 2024
    "giant_frog": "HP 18", "giant_crab": "HP 13", "giant_centipede": "HP 4", "giant_snake": "HP 11",
    "rust_monster": "HP 27", "stirge": "HP 2", "cockatrice": "HP 27", "gnoll": "HP 22", "lizardfolk": "HP 22", "imp": "HP 10", "ghoul": "HP 22", "darkmantle": "HP 22", "violet_fungus": "HP 18", "animated_armor": "HP 33", "gargoyle": "HP 52", "bullywug": "HP 11", "hobgoblin": "HP 11", "sahuagin": "HP 22", "satyr": "HP 31", "grick": "HP 27", "death_dog": "HP 39", "quasit": "HP 7", "wererat": "HP 33", "flying_sword": "HP 17", "shadow": "HP 16", "will_o_wisp": "HP 22", "gelatinous_cube": "HP 84", "werewolf": "HP 58", "worg": "HP 26", "reef_shark": "HP 22", "brown_bear": "HP 34", "panther": "HP 13", "mastiff": "HP 5", "swarm_of_rats": "HP 24", "giant_goat": "HP 19", "hyena": "HP 5", "pseudodragon": "HP 7", "harpy": "HP 38", "aarakocra_aeromancer": "HP 13 (Aarakocra)", "troglodyte": "HP 13",
    "sahuagin_priest": "HP 38",  # Monster Manual 2024
    "sahuagin_baron": "HP 76",  # Monster Manual 2024
    "rug_of_smothering": "HP 33", "giant_octopus": "HP 52", "giant_scorpion": "HP 52", "crocodile": "HP 19",
    "giant_wasp": "HP 13", "lemure": "HP 13", "constrictor_snake": "HP 13", "ankheg": "HP 39",
    "giant_lizard": "HP 19", "giant_badger": "HP 13", "giant_fire_beetle": "HP 4", "giant_weasel": "HP 9",
    "hell_hound": "HP 45", "jackal": "HP 3", "black_bear": "HP 19", "lion": "HP 26",
    "blink_dog": "HP 22",
    "minotaur": "HP 76",
    "mummy": "HP 58",
    "magma_mephit": "HP 22",
    "shambling_mound": "HP 136",
    "basilisk": "HP 52",
    "dorotabo": "Folklore",
    "manticore": "HP 68",
    "gibbering_mouther": "HP 67",
    "otyugh": "HP 114",
    "roper": "HP 93",
    "bulette": "HP 94",
    "bulette_pup": None,  # no SRD stat block
    "wyvern": "HP 110",
    "ettin": "HP 85",
    "hill_giant": "HP 105",  # SRD 5.1 and 5.2
    "cyclops_sentry": "HP 138",  # Monster Manual 2024
    "cyclops_oracle": "HP 207",  # Monster Manual 2024
    "killer_whale": "HP 90",  # SRD 5.1 exact name
    "chimera": "HP 114",
    "hydra": "HP 172",
    "treant": "HP 138",
    "gorgon": "HP 114",
    "wight": "HP 45",
    "medusa": "HP 127",
    "green_hag": "HP 82",
    "troll": "HP 84",
    "amanojaku": "Folklore",
    "lich": "HP 135",
    "salamander": "HP 90",
    "salamander_fire_snake": "HP 27",  # Monster Manual 2024
    "salamander_inferno_master": "HP 256",  # Monster Manual 2024
    "yuan_ti_malison_1": "HP 66",  # Monster Manual 2024
    "yuan_ti_malison_2": "HP 66",  # Monster Manual 2024
    "yuan_ti_malison_3": "HP 66",  # Monster Manual 2024
    "yuan_ti_abomination": "HP 127",  # Monster Manual 2024
    "riding_horse": "HP 13",
    "draft_horse": "HP 15",  # SRD 5.2
    "pony": "HP 11",
    "giant_squid": "HP 120",  # Monster Manual 2024
    "dracolich": "HP 225",  # Monster Manual 2024
    "shuten_doji": "Folklore",
    "flesh_golem": "HP 93",
    "yamata_no_orochi": "Myth",
    "griffon": "HP 59",
    "fujin": "Myth",
    "vampire": "HP 144",
    "vampire_familiar": "HP 65",  # SRD 5.2
    "vampire_nightbringer": "HP 142",  # Monster Manual 2024
    "vampire_umbral_lord": "HP 187",  # Monster Manual 2024
    "chuul": "HP 93",
    "satori": "Folklore",
    "xorn": "HP 73",
    "raijin": "Myth",
    "ice_mephit": "HP 21",
    "uwan": "Folklore",
    "stone_golem": "HP 178",
    "keukegen": "Folklore",
    "spirit_naga": "HP 75",
    "yamajijii": "Folklore",
    "rakshasa": "HP 110",
    "arcanaloth": None,  # no SRD stat block
    "mezzoloth": None,  # no SRD stat block
    "scout_captain": None,  # no SRD stat block
    "nycaloth": None,  # no SRD stat block
    "jar_jinni": None,  # folklore, no SRD stat block
    "bakeneko": "Folklore",
    "barbed_devil": "HP 110",
    "spined_devil": None,  # no SRD stat block
    "marid": None,  # no SRD stat block
    "merfolk_wavebender_crest": "HP 97",
    "dao": None,  # no SRD stat block
    "shadow_demon": None,  # no SRD stat block
    "bake_kani": "Folklore",
    "oni": "HP 110",
    "nuribotoke": "Folklore",
    "hezrou": "HP 136",
    "chasme": None,  # no SRD stat block
    "barlgura": None,  # no SRD stat block
    "fomorian": None,  # no SRD stat block
    "yochlol": None,  # no SRD stat block
    "gas_spore_fungus": None,  # no SRD stat block
    "violet_fungus_necrohulk": None,  # no SRD stat block
    "grick_ancient": None,  # no SRD stat block
    "ultroloth": None,  # no SRD stat block
    "poltergeist": None,  # no SRD stat block
    "brazen_gorgon": None,  # no SRD stat block
    "cambion": None,  # no SRD stat block
    "cockatrice_regent": None,  # no SRD stat block
    "ghast_gravecaller": None,  # no SRD stat block
    "lacedon_ghoul": None,  # no SRD stat block
    "revenant": None,  # no SRD stat block
    "graveyard_revenant": "HP 161",  # Monster Manual 2024
    "haunting_revenant": "HP 203",  # Monster Manual 2024
    "bullywug_bog_sage": None,  # no SRD stat block
    "kuo_toa": None,  # no SRD stat block
    "kuo_toa_whip": "HP 45",  # Monster Manual 2024
    "kuo_toa_monitor": "HP 65",  # Monster Manual 2024
    "kuo_toa_archpriest": "HP 105",  # Monster Manual 2024
    "larva": "HP 9",  # Monster Manual 2024
    "swarm_of_larvae": "HP 22",  # Monster Manual 2024
    "lizardfolk_geomancer": "HP 33",  # Monster Manual 2024
    "lizardfolk_sovereign": "HP 78",  # Monster Manual 2024
    "noble_prodigy": None,  # no SRD stat block
    "thri_kreen_psion": None,  # no SRD stat block
    "death_knight_aspirant": None,  # no SRD stat block
    "modron_tridrone": None,  # no SRD stat block
    "akashita": "Folklore",
    "vrock": "HP 104",
    "satyr_revelmaster": None,  # no SRD stat block
    "centaur_warden": None,  # no SRD stat block
    "shojo": "Folklore",
    "mage_apprentice": "HP 49",  # Monster Manual 2024
    "archmage": "HP 170",  # SRD 5.2
    "manes": "HP 9",  # Monster Manual 2024
    "manes_vaporspawn": "HP 19",  # Monster Manual 2024
    "myconid_spore_servant": "HP 37",  # Monster Manual 2024
    "dretch": "HP 18",
    "nure_onna": "Folklore",
    "bearded_devil": "HP 52",
    "kubikajiri": "Folklore",
    "cloaker": "HP 78",
    "ippon_datara": "Folklore",
    "djinni": "HP 161",
    "mujina": "Folklore",
    "efreeti": "HP 200",
    "jinmenju": "Folklore",
    "iron_golem": "HP 210",
    "ubagabi": "Folklore",
    "androsphinx": "HP 199",
    "hihi": "Folklore",
    "couatl": "HP 97",
    "okiku": "Folklore",
    "ettercap": "HP 44",
    "yanari": "Folklore",
    "merrow": "HP 45",
    "hone_onna": "Folklore",
    "weretiger": "HP 120",
    "night_hag": "HP 112",
    "shiro_uneri": "Folklore",
    "wraith": "HP 67",
    "mummy_lord": "HP 97",
    "tsuchinoko": "Folklore",
    "glabrezu": "HP 157",
    "nalfeshnee": "HP 184",
    "hyosube": "Folklore",
    "marilith": "HP 189",
    "demogorgon": "Demon prince",
    "chain_devil": "HP 85",
    "tenjoname": "Folklore",
    "bone_devil": "HP 142",
    "horned_devil": "HP 178",
    "katawaguruma": "Folklore",
    "clay_golem": "HP 133",
    "erinyes": "HP 153",
    "onamazu": "Folklore",
    "ice_devil": "HP 180",
    "aboleth": "HP 135",
    "drider": "HP 123",
    "lamia": "HP 97",
    "yeti": "HP 51",
    "abominable_yeti": None,  # no SRD stat block
    "water_weird": "HP 58",
    "dryad": "HP 22",
    "shield_guardian": "HP 142",
    "young_remorhaz": "HP 93",
    "wereboar": "HP 78",
    "pit_fiend": "HP 300",
    "deva": "HP 136",
    "sea_hag": "HP 52",
    "minotaur_skeleton": "HP 67",
    "doppelganger": "HP 52",
    "vampire_spawn": "HP 82",
    "ogre_zombie": "HP 85",
    "ogrillon_ogre": "HP 52",  # Monster Manual 2024
    "specter": "HP 22",
    "sprite": "HP 2",
    "spy": "HP 27",  # SRD stat block (5.1 and 5.2 agree)
    "spy_master": "HP 137",  # Monster Manual 2024
    "elemental_cataclysm": "HP 370",  # Monster Manual 2024
    "empyrean": "HP 346",  # Monster Manual 2024
    "empyrean_iota": "HP 22",  # Monster Manual 2024
    "githyanki_knight": "HP 117",  # Monster Manual 2024
    "githyanki_dracomancer": "HP 255",  # Monster Manual 2024
    "githzerai_zerth": "HP 84",  # Monster Manual 2024
    "githzerai_psion": "HP 169",  # Monster Manual 2024
    "gnoll_pack_lord": "HP 49",  # Monster Manual 2024
    "gnoll_fang_of_yeenoghu": "HP 71",  # Monster Manual 2024
    "gnoll_demoniac": "HP 135",  # Monster Manual 2024
    "hobgoblin_captain": "HP 58",  # SRD 5.2
    "hobgoblin_warlord": "HP 112",  # Monster Manual 2024
    "questing_knight": "HP 202",  # Monster Manual 2024
    "planetar": "HP 200",
    "sage_animal_lord": "HP 323",  # Monster Manual 2024
    "hunter_animal_lord": "HP 323",  # Monster Manual 2024
    "forager_animal_lord": "HP 323",  # Monster Manual 2024
    "incubus": "HP 66",
    "succubus": "HP 71",  # SRD 5.2
    "dire_worg": None,  # no SRD stat block
    "magmin": "HP 9",
    "winter_wolf": "HP 75",
    "ghast": "HP 36",
    "banshee": "HP 58",
    "phase_spider": "HP 32",
    "guardian_naga": "HP 127",
    "scarecrow": "HP 36",
    "werebear": "HP 135",
    "steam_mephit": "HP 21",
    "dust_mephit": "HP 17",
    "gynosphinx": "HP 136",
    "nightmare": "HP 68",
    "centaur": "HP 45",
    "unicorn": "HP 67",
    "pegasus": "HP 59",
    "hippogriff": "HP 19",
    "smoke_mephit": "HP 22",
    "mud_mephit": "HP 27",
    "young_red_dragon": "HP 178",
    "adult_red_dragon": "HP 256",  # SRD 5.2
    "ancient_red_dragon": "HP 507",  # SRD 5.2
    "young_blue_dragon": "HP 152",
    "adult_blue_dragon": "HP 212",  # SRD 5.2
    "ancient_blue_dragon": "HP 481",  # SRD 5.2
    "young_black_dragon": "HP 127",
    "adult_black_dragon": "HP 195",  # SRD 5.2
    "ancient_black_dragon": "HP 367",  # SRD 5.2
    "young_white_dragon": "HP 133",
    "adult_white_dragon": "HP 200",  # SRD 5.2
    "ancient_white_dragon": "HP 333",  # SRD 5.2
    "young_brass_dragon": "HP 110",
    "adult_brass_dragon": "HP 172",  # SRD 5.2
    "ancient_brass_dragon": "HP 332",  # SRD 5.2
    "young_bronze_dragon": "HP 142",
    "adult_bronze_dragon": "HP 212",  # SRD 5.2
    "ancient_bronze_dragon": "HP 444",  # SRD 5.2
    "young_copper_dragon": "HP 119",
    "adult_copper_dragon": "HP 184",  # SRD 5.2
    "ancient_copper_dragon": "HP 367",  # SRD 5.2
    "young_gold_dragon": "HP 178",
    "adult_gold_dragon": "HP 243",  # SRD 5.2
    "ancient_gold_dragon": "HP 546",  # SRD 5.2
    "young_silver_dragon": "HP 168",
    "adult_silver_dragon": "HP 216",  # SRD 5.2
    "ancient_silver_dragon": "HP 468",  # SRD 5.2
    "warhorse": "HP 19",
    "warhorse_skeleton": "HP 22",
    "azer": "HP 39",
    "azer_pyromancer": None,  # no SRD stat block
    "vine_blight": "HP 26",
    "solar": "HP 243",
    "black_pudding": "HP 85",
    "duergar": "HP 26",
    "invisible_stalker": "HP 104",
    "drow": "HP 13",
    "needle_blight": "HP 11",
    "red_dragon_wyrmling": "HP 75",
    "green_dragon_wyrmling": "HP 38",
    "blue_dragon_wyrmling": "HP 52",
    "black_dragon_wyrmling": "HP 33",
    "white_dragon_wyrmling": "HP 32",
    "brass_dragon_wyrmling": "HP 16",
    "bronze_dragon_wyrmling": "HP 32",
    "copper_dragon_wyrmling": "HP 22",
    "gold_dragon_wyrmling": "HP 60",
    "silver_dragon_wyrmling": "HP 45",
    "merfolk": "HP 11",
    "merfolk_wavebender": None,  # no SRD stat block
    "merfolk_wavebender_breaker": "HP 97",
    "kyokotsu": "Folklore",
    "shrieker": "HP 13",
    "deep_gnome": "HP 16",
    "kosode_no_te": "Folklore",
    "ochre_jelly": "HP 45",
    "grimlock": "HP 11",
    "biwa_bokuboku": "Folklore",
    "homunculus": "HP 5",
    "awakened_shrub": "HP 10",
    "omukade": "Folklore",
    "half_red_dragon_veteran": "HP 65",
    "gray_ooze": "HP 22",
    "psychic_gray_ooze": "HP 37",
    "sagari": "Folklore",
    "jackalwere": "HP 18",
    "kudan": "Folklore",
    "faerie_dragon": "HP 14",
    "swarm_of_crawling_claws": "HP 49",  # SRD 5.2
    "swarm_of_venomous_snakes": "HP 36",  # SRD 5.2
    "swarm_of_stirges": "HP 22 (Swarm of Bats)",  # not in the SRD
    "swarm_of_bats": "HP 22",
    "swarm_of_ravens": "HP 11",  # SRD 5.2
    "swarm_of_dretches": "HP 45",  # Monster Manual 2024
    "swarm_of_lemures": "HP 45",  # Monster Manual 2024
    "swarm_of_piranhas": "HP 28",  # SRD 5.2
    "swarm_of_insects": "HP 19",  # SRD 5.2
    "wendigo": "Folklore",
    "hyakume": "Folklore",
    "death_knight": "Undead knight",
    "headless_horseman": "Folklore",
    "krampus": "Folklore",
    "bogeyman": "Folklore",
    "kasha": "Folklore",
    "bone_golem": "Construct",
    "snow_golem": "Construct",
    "goblin_shaman": "Goblin caster",
    "kappa": "Folklore",
    "hitotsume_kozo": "Folklore",
    "draugr": "Folklore",
    "tenome": "Folklore",
    "tengu": "Folklore",
    "ittan_momen": "Folklore",
    "nuckelavee": "Folklore",
    "shokera": "Folklore",
    "skeleton_mage": "Undead caster",
    "kuchisake_onna": "Folklore",
    "redcap": "Folklore",
    "abura_sumashi": "Folklore",
    "leshy": "Folklore",
    "kodama": "Folklore",
    "kasa_obake": "Folklore",
    "chochin_obake": "Folklore",
    "clockwork_soldier": "Construct",
    "plague_zombie": "Undead",
    "namahage": "Folklore",
    "kitsune": "Folklore",
    "nurikabe": "Folklore",
    "tatzelwurm": "Folklore",
    "sunakake_baba": "Folklore",
    "wolpertinger": "Folklore",
    "onyudo": "Folklore",
    "rusalka": "Folklore",
    "jorogumo": "Folklore",
    "amphisbaena": "Myth",
    "kiyohime": "Folklore",
    "lamassu": "Myth",
    "shisa": "Folklore",
    "cerberus": "Myth",
    "inugami": "Folklore",
    "kelpie": "Folklore",
    "sazae_oni": "Folklore",
    "siren": "Myth",
    "amabie": "Folklore",
    "vodyanoy": "Folklore",
    "tofu_kozo": "Folklore",
    "bog_mummy": "Undead",
    "konaki_jiji": "Folklore",
    "orc_shaman": "Orc caster",
    "nue": "Folklore",
    "bakezori": "Folklore",
    "jiangshi": "Undead",
    "azukiarai": "Folklore",
    "hippocampus": "Myth",
    "qilin": "Myth",
    "nian": "Myth",
    "huli_jing": "Myth",
    "xiezhi": "Myth",
    "pixiu": "Myth",
    "longgui": "Myth",
    "chinese_dragon": "Myth",
    "taotie": "Myth",
    "okubi": "Folklore",
    "girtablilu": "Myth",
    "girtablilu_warden": "Myth",
    "ubume": "Folklore",
    "baku": "Folklore",
    "yuki_onna": "Folklore",
    "ao_andon": "Folklore",
    "topiary_lion": "Construct",
    "jersey_devil": "Folklore",
    "gaki": "Folklore",
    "chupacabra": "Cryptid",
    "mothman": "Cryptid",
    "nurarihyon": "Folklore",
    "bean_nighe": "Folklore",
    "black_shuck": "Folklore",
    "zashiki_warashi": "Folklore",
    "domovoi": "Folklore",
    "mikoshi_nyudo": "Folklore",
    "kobold_sorcerer": "Kobold caster",
    "enenra": "Folklore",
    "peryton": "Myth",
    "gremlin": "Folklore",
    "kamikiri": "Folklore",
    "ammit": "Myth",
    "anubis": "Myth",
    "sobek": "Myth",
    "apep": "Myth",
    "medjed": "Myth",
    "set_animal": "Myth",
    "bennu": "Myth",
    "serpopard": "Myth",
    "pazuzu": "Myth",
    "lamashtu": "Myth",
    "kusarikku": "Myth",
    "mushhushshu": "Myth",
    "bull_of_heaven": "Myth",
    "anzu": "Myth",
    "humbaba": "Myth",
    "tikbalang": "Folklore",
    "oboroguruma": "Folklore",
    "gashadokuro": "Undead",
    "rokurokubi": "Folklore",
    "tsurube_otoshi": "Folklore",
    "tsuchigumo": "Folklore",
    "ushi_oni": "Folklore",
    "nekomata": "Folklore",
    "mokumokuren": "Folklore",
    "nopperabo": "Folklore",
    "nuppeppo": "Folklore",
    "umibozu": "Folklore",
    "wanyudo": "Folklore",
    "mapinguari": "Folklore",
    "nemean_lion": "Myth",
    "catoblepas": "Myth",
    "leucrotta": "Myth",
    "cynocephalus": "Myth",
    "sciapod": "Myth",
    "vegetable_lamb": "Myth",
    "blemmyes": "Myth",
    "panotti": "Myth",
    "bonnacon": "Myth",
    "myrmecoleon": "Myth",
    "yale": "Myth",
    "giant_snail": "Myth",
    "questing_beast": "Myth",
    "aspidochelone": "Myth",
    "peluda": "Myth",
    "kallikantzaros": "Folklore",
    "barnacle_goose_tree": "Folklore",
    "barbegazi": "Folklore",
    "nisse": "Folklore",
    "befana": "Folklore",
    "dahu": "Folklore",
    "dokkaebi": "Folklore",
    "tizzie_whizie": "Folklore",
    "ovinnik": "Folklore",
    "elwetritsch": "Folklore",
    "flying_head": "Folklore",
    "baykok": "Folklore",
    "kushtaka": "Folklore",
    "pukwudgie": "Folklore",
    "dzunukwa": "Folklore",
    "gaasyendietha": "Folklore",
    "piasa": "Folklore",
    "wampus_cat": "Folklore",
    "yule_cat": "Folklore",
    "lou_carcolh": "Folklore",
    "alicanto": "Folklore",
    "tio_de_nadal": "Folklore",
    "habergeiss": "Folklore",
    "perchta": "Folklore",
    "buggane": "Folklore",
    "gulon": "Myth",
    "yamauba": "Folklore",
    "kamaitachi": "Folklore",
    "akaname": "Folklore",
    "bake_kujira": "Undead",
    "wulver": "Folklore",
    "tesso": "Folklore",
    "ahool": "Cryptid",
    "selkie": "Folklore",
    "ningyo": "Folklore",
    "puca": "Folklore",
    "lindworm": "Folklore",
    "nixie": "Folklore",
    "fachan": "Folklore",
    "cu_sith": "Folklore",
    "each_uisge": "Folklore",
    "cat_sith": "Folklore",
    "cailleach": "Folklore",
    "sluagh": "Folklore",
    "shellycoat": "Folklore",
    "brownie": "Folklore",
    "blue_men_of_the_minch": "Folklore",
    "baobhan_sith": "Folklore",
    "baba_yaga": "Folklore",
    "likho": "Folklore",
    "zmey": "Folklore",
    "kapre": "Folklore",
    "aswang": "Folklore",
    "tiyanak": "Folklore",
    "nuno_sa_punso": "Folklore",
    "sigbin": "Folklore",
    "sarimanok": "Folklore",
    "berberoka": "Folklore",
    "drop_bear": "Folklore",
    "tiddalik": "Folklore",
    "tokoloshe": "Folklore",
    "anansi": "Folklore",
    "frost_giant": "HP 149",  # SRD 5.2
    "fire_giant": "HP 162",  # SRD 5.2
    "stone_giant": "HP 126",  # SRD 5.2
    "storm_giant": "HP 230",  # SRD 5.2
    "pirate_captain": "HP 84",  # SRD 5.2
    "performer": "HP 27",  # Monster Manual 2024
    "performer_maestro": "HP 110",  # Monster Manual 2024
    "performer_legend": "HP 162",  # Monster Manual 2024
    "pirate": "HP 33",  # SRD 5.2
    "pirate_admiral": "HP 182",  # Monster Manual 2024
    "pixie": "HP 9",  # Monster Manual 2024
    "pixie_wonderbringer": "HP 60",  # Monster Manual 2024
    "intellect_devourer": None,  # no SRD stat block
    "nothic": None,  # no SRD stat block
    "behir": "HP 168",
    "umber_hulk": None,  # no SRD stat block
    "modron_monodrone": None,  # no SRD stat block
    "modron_quadrone": None,  # no SRD stat block
    "modron_pentadrone": None,  # no SRD stat block
    "modron_duodrone": None,  # no SRD stat block
    "crawling_claw": None,  # no SRD stat block
    "displacer_beast": None,  # no SRD stat block
    "dragon_turtle": "HP 356",  # SRD 5.2, the edition issue #1124 names
    "hook_horror": None,  # no SRD stat block
    "arch_hag": None,  # no SRD stat block
    "roc": "HP 248",
    "purple_worm": "HP 247",
    "carrion_crawler": None,  # no SRD stat block
    "remorhaz": "HP 195",
    "balor_demon": "HP 287",
    "goristro": None,  # no SRD stat block
    "galeb_duhr": None,  # no SRD stat block
    "barghest": "Folklore",
    "grendel": "Folklore",
    "abhartach": "Folklore",
    # SRD 5.2 exact name (no such stat block in SRD 5.1)
    "troll_limb": "HP 14", "bugbear_stalker": "HP 65",
    "oillipheist": "Folklore",
    "balor": "Folklore",
    "fear_gorta": "Folklore",
    "leprechaun": "Folklore",
    "knocker": "Folklore",
    "yara_ma_yha_who": "Folklore",
    "yowie": "Folklore",
    "mimi": "Folklore",
    "muldjewangk": "Folklore",
    "whowie": "Folklore",
    "lightning_bird": "Folklore",
    "inkanyamba": "Folklore",
    "adze": "Folklore",
    "asanbosam": "Folklore",
    "ninki_nanka": "Folklore",
    "nandi_bear": "Folklore",
    "mokele_mbembe": "Folklore",
    "hoop_snake": "Folklore",
    "hodag": "Folklore",
    "squonk": "Folklore",
    "jackalope": "Folklore",
    "hidebehind": "Folklore",
    "splintercat": "Folklore",
    "teakettler": "Folklore",
    "gumberoo": "Folklore",
    "cactus_cat": "Folklore",
    "axehandle_hound": "Folklore",
    "fur_bearing_trout": "Folklore",
    "queensland_tiger": "Folklore",
    "rainbow_serpent": "Folklore",
    "adnoartina": "Folklore",
    "grindylow": "Folklore",
    "dobhar_chu": "Folklore",
    "fenrir": "Myth",
    "jormungandr": "Myth",
    "nidhogg": "Myth",
    "sleipnir": "Myth",
    "ratatoskr": "Myth",
    "normal_squirrel": "HP 1",  # comic outlier: the numbers of the SRD 5.1 Weasel, see dnd/other_stat_blocks.json
    "hulder": "Folklore",
    "kraken": "Folklore",
    "valkyrie": "Myth",
    "yamabiko": "Folklore",
    "firebird": "Folklore",
    "yatagarasu": "Myth",
    "thunderbird": "Myth",
    "raiju": "Folklore",
    "bunyip": "Folklore",
    "basan": "Folklore",
    "bakunawa": "Myth",
    "grootslang": "Cryptid",
    "kijimuna": "Folklore",
    "mari_lwyd": "Folklore",
    "kurobozu": "Folklore",
    "ahuizotl": "Folklore",
    "cadejo": "Folklore",
    "la_llorona": "Folklore",
    "curupira": "Folklore",
    "camazotz": "Myth",
    "tzitzimitl": "Myth",
    "saci": "Folklore",
    "hoko": "Folklore",
    "manananggal": "Folklore",
    "futakuchi_onna": "Folklore",
    "saber_toothed_tiger": "HP 52",
    "axe_beak": "HP 19",
    "giant_axe_beak": None,  # no SRD stat block
    "giant_owl": "HP 19",
    "allosaurus": "HP 51",
    "wrestler": "HP 11 (Tribal Warrior)",
    "mountain_hermit": "HP 4 (Commoner)",
    "winter_storyteller": "HP 4 (Commoner)",
    "longhouse_chief": "HP 9 (Noble)",
    "armorer": "HP 4 (Commoner)",
    "terrace_farmer": "HP 4 (Commoner)",
    "mountain_guide": "HP 16 (Scout)",
    "smelter_worker": "HP 4 (Commoner)",
    "gladiator": "HP 112",
    "knight": "HP 52",
    "berserker": "HP 67",
    "berserker_commander": "HP 136",  # Monster Manual 2024
    "goblin_hexer": "HP 45",  # Monster Manual 2024
    "bandit_deceiver": "HP 130",  # Monster Manual 2024
    "bandit_crime_lord": "HP 169",  # Monster Manual 2024
    "tough": "HP 32",  # SRD 5.2
    "tough_boss": "HP 82",  # SRD 5.2
    "warrior_infantry": "HP 9",  # SRD 5.2
    "warrior_veteran": "HP 65",  # SRD 5.2
    "warrior_commander": "HP 161",  # Monster Manual 2024
    "pteranodon": "HP 13",
    "rhinoceros": "HP 45",
    "tarrasque": "HP 697",  # SRD 5.2
    "triceratops": "HP 114",
    "tyrannosaurus_rex": "HP 136",
    "mammoth": "HP 126",
    "elephant": "HP 76",
    "giant_elk": "HP 42",
    "deer": "HP 4",
    "badger": "HP 3",  # SRD 5.1; 5 in SRD 5.2
    "weasel": "HP 1",
    "rat": "HP 1",
    "bat": "HP 1",
    "giant_hyena": "HP 45",
    "giant_vulture": "HP 22",  # SRD 5.1; 25 in SRD 5.2
    "giant_boar": "HP 42",
    "goat": "HP 4",
    "frog": "HP 1",
    "lizard": "HP 2",
    "giant_toad": "HP 39",
    "hippopotamus": "HP 82",
    "giant_ape": "HP 168",  # SRD 5.2
    "awakened_tree": "HP 59",  # SRD 5.2 (SRD 5.1 has the same)
    "ankylosaurus": "HP 68",
    "plesiosaurus": "HP 68",  # SRD 5.2 (SRD 5.1 has the same)
    "assassin": "HP 97",  # SRD 5.2
    "cloud_giant": "HP 200",  # SRD 5.2 (SRD 5.1 has the same)
    "bake_danuki": "Folklore",
    "air_elemental": "HP 90", "earth_elemental": "HP 126", "fire_elemental": "HP 102", "water_elemental": "HP 114",
    # monsters, SRD 5.1 stat block of the base creature
    "bandit_dagger": "HP 11 (Bandit)", "bandit_crossbow": "HP 11 (Bandit)",
    "skeleton_warrior": "HP 13 (Skeleton)", "skeleton_archer": "HP 13 (Skeleton)",
    "orc_warrior": "HP 15 (Orc)", "kobold_spear": "HP 5 (Kobold)", "kobold_dagger": "HP 5 (Kobold)",
    "goblin_scimitar": "HP 7 (Goblin)", "goblin_archer": "HP 7 (Goblin)",
    # SRD 5.2 exact name
    "goblin_boss": "HP 21", "guard_captain": "HP 75",
    # villagers, SRD 5.1 stand-in stat blocks
    "beacon_keeper": "HP 11 (Guard)", "jailer": "HP 11 (Guard)", "temple_abbot": "HP 27 (Priest)",
    "beekeeper": "HP 4 (Commoner)",
    "dove_keeper": "HP 4 (Commoner)",
    "rice_farmer": "HP 4 (Commoner)", "glyph_carver": "HP 4 (Commoner)",
    "miner": "HP 4 (Commoner)", "goblin_minion": "HP 7", "vulture": "HP 5", "eagle": "HP 3",
    "alchemist": "HP 4 (Commoner)",
    "ferryman": "HP 4 (Commoner)",
    "potter": "HP 4 (Commoner)",
    "ice_fisher": "HP 4 (Commoner)",
    "snow_block_builder": "HP 4 (Commoner)",
    "kayak_hunter": "HP 11 (Tribal Warrior)",
    "fish_smoker": "HP 4 (Commoner)",
    "signal_watcher": "HP 11 (Guard)",
    "hide_scraper": "HP 4 (Commoner)",
    "bone_carver": "HP 4 (Commoner)",
    "fur_trader": "HP 4 (Commoner)",
    "trapper": "HP 16 (Scout)",
    "cacao_grinder": "HP 4 (Commoner)",
    "featherworker": "HP 4 (Commoner)",
    "blowgun_hunter": "HP 16 (Scout)",
    "bridge_weaver": "HP 4 (Commoner)",
    "canoe_paddler": "HP 4 (Commoner)",
    "treetop_sentinel": "HP 16 (Scout)",
    "living_gate_warden": "HP 11 (Guard)",
    "council_speaker": "HP 9 (Noble)",
    "lorekeeper": "HP 4 (Commoner)",
    "archery_instructor": "HP 16 (Scout)",
    "elk_groom": "HP 4 (Commoner)",
    "grove_keeper": "HP 27 (Druid)",
    "basket_weaver": "HP 4 (Commoner)",
    "gate_sentry": "HP 11 (Guard)",
    "temple_scholar": "HP 9 (Acolyte)",
    "nomad_chieftain": "HP 9 (Noble)",
    "bath_attendant": "HP 4 (Commoner)",
    "ball_player": "HP 11 (Tribal Warrior)",
    "star_reader": "HP 9 (Acolyte)",
    "spice_merchant": "HP 4 (Commoner)",
    "dyer": "HP 4 (Commoner)",
    "caravanserai_keeper": "HP 4 (Commoner)",
    "sun_king": "HP 9 (Noble)",
    "altar_priestess": "HP 27 (Priest)",
    "spirit_healer": "HP 27 (Druid)",
    "weaver": "HP 4 (Commoner)",
    "tanner": "HP 4 (Commoner)",
    "village_brewer": "HP 4 (Commoner)",
    "shipwright": "HP 4 (Commoner)",
    "woodcarver": "HP 4 (Commoner)",
    "stablehand": "HP 4 (Commoner)",
    "horn_bowyer": "HP 4 (Commoner)",
    "milk_churner": "HP 4 (Commoner)",
    "field_smith": "HP 4 (Commoner)",
    "horse_herder": "HP 4 (Commoner)",
    "sky_shaman": "HP 27 (Druid)",
    "great_khan": "HP 9 (Noble)",
    "bowyer": "HP 4 (Commoner)",
    "rice_wine_brewer": "HP 4 (Commoner)",
    "banker": "HP 4 (Commoner)",
    "baker": "HP 4 (Commoner)",
    "fishmonger": "HP 4 (Commoner)",
    "carpenter": "HP 4 (Commoner)",
    "midwife": "HP 4 (Commoner)",
    "goatherd": "HP 4 (Commoner)",
    "skald": "HP 4 (Commoner)",
    "tea_master": "HP 4 (Commoner)",
    "inn_hostess": "HP 4 (Commoner)",
    "silk_merchant": "HP 4 (Commoner)",
    "shrine_maiden": "HP 9 (Acolyte)",
    "sworn_retainer": "HP 52 (Knight)",
    "castle_lord": "HP 9 (Noble)",
    "checkpoint_officer": "HP 11 (Guard)",
    "umbrella_maker": "HP 4 (Commoner)",
    "tomb_guardian": "HP 58 (Veteran)",
    "sword_master": "HP 58 (Veteran)",
    "moon_priestess": "HP 27 (Priest)",
    "lift_operator": "HP 4 (Commoner)",
    "miller": "HP 4 (Commoner)",
    "sauna_keeper": "HP 4 (Commoner)",
    "fruit_vendor": "HP 4 (Commoner)",
    "village_chaplain": "HP 9 (Acolyte)",
    "bishop": "HP 27 (Priest)",
    "magistrate": "HP 9 (Noble)",
    "bell_ringer": "HP 4 (Commoner)",
    "retired_sailor": "HP 4 (Commoner)",
    "harbor_master": "HP 9 (Noble)",
    "swineherd": "HP 4 (Commoner)",
    "stonemason": "HP 4 (Commoner)",
    "gem_cutter": "HP 4 (Commoner)",
    "lantern_maker": "HP 4 (Commoner)",
    "crystal_tender": "HP 4 (Commoner)",
    "shopkeeper": "HP 4 (Commoner)",
    "ship_chandler": "HP 4 (Commoner)",
    "dockhand": "HP 4 (Commoner)",
    "rope_maker": "HP 4 (Commoner)",
    "smuggler": "HP 11 (Bandit)",
    "flower_seller": "HP 4 (Commoner)",
    "salt_raker": "HP 4 (Commoner)",
    "pearl_diver": "HP 4 (Commoner)",
    "dairymaid": "HP 4 (Commoner)",
    "toll_collector": "HP 4 (Commoner)",
    "net_mender": "HP 4 (Commoner)",
    "glowcap_barkeep": "HP 4 (Commoner)",
    "lizard_handler": "HP 4 (Commoner)",
    "sled_driver": "HP 16 (Scout)",
    "ice_shaman": "HP 27 (Druid)",
    "camel_driver": "HP 16 (Scout)",
    "pit_warden": "HP 11 (Guard)",
    "silk_spinner": "HP 4 (Commoner)",
    "drow_matron": "HP 9 (Noble)",
    "fungus_farmer": "HP 4 (Commoner)",
    "black_lake_boatman": "HP 4 (Commoner)",
    "ore_crusher": "HP 4 (Commoner)",
    "guildmaster": "HP 9 (Noble)",
    "pass_warden": "HP 11 (Guard)",
    "palisade_sentry": "HP 11 (Guard)",
    "mushroom_gatherer": "HP 4 (Commoner)",
    "reed_cutter": "HP 4 (Commoner)",
    "swamp_guide": "HP 16 (Scout)",
    "bog_smith": "HP 4 (Commoner)",
    "trap_fisher": "HP 11 (Tribal Warrior)",
    "bog_trader": "HP 4 (Commoner)",
    "duergar_runesmith": "HP 26 (Duergar)",
    "cooper": "HP 4 (Commoner)", "librarian": "HP 4 (Commoner)", "baboon": "HP 3",
    "scorpion": "HP 1",
    "spider": "HP 1",
    "blood_hawk": "HP 7",
    "giant_eagle": "HP 26",
    "hawk": "HP 1",
    "mule": "HP 11",
    "camel": "HP 15",  # SRD 5.1; 17 in SRD 5.2
    "crab": "HP 2",  # SRD 5.1; 3 in SRD 5.2
    "piranha": "HP 1",  # SRD 5.2; the Quipper of SRD 5.1 has the same
    "ape": "HP 19",
    "hunter_shark": "HP 45",
    "giant_shark": "HP 126",  # SRD 5.1; 92 in SRD 5.2
    "giant_crocodile": "HP 85",
    "flying_snake": "HP 5",
    "venomous_snake": "HP 5",  # SRD 5.2; 2 in SRD 5.1 (Poisonous Snake)
    "giant_constrictor_snake": "HP 60",
    "sphinx_of_wonder": "HP 24",
    "juvenile_shadow_dragon": "HP 45",  # Monster Manual 2024
    "shadow_dragon": "HP 189",  # Monster Manual 2024
    "slaad_tadpole": "HP 7",  # Monster Manual 2024
    "red_slaad": "HP 93",  # Monster Manual 2024
    "blue_slaad": "HP 133",  # Monster Manual 2024
    "green_slaad": "HP 144",  # Monster Manual 2024
    "gray_slaad": "HP 150",  # Monster Manual 2024
    "death_slaad": "HP 178",  # Monster Manual 2024
    "sphinx_of_secrets": "HP 136",  # Monster Manual 2024
    "hedge_witch": "HP 27 (Druid)",
    "octopus": "HP 3",
    "giant_seahorse": "HP 16",
    "seahorse": "HP 1",
    "giant_wolf_spider": "HP 11",
    "archelon": "HP 90",  # SRD 5.2
    "drow_tutor": "HP 40 (Mage)",
    "spider_priestess": "HP 27 (Priest)",
    "vizier": "HP 9 (Noble)",
    "playwright": "HP 4 (Commoner)",
    "coachman": "HP 4 (Commoner)",
    "night_market_dealer": "HP 4 (Commoner)",
    "sea_priest": "HP 27 (Priest)",
    "dressmaker": "HP 4 (Commoner)",
    "town_crier": "HP 4 (Commoner)",
    "court_herald": "HP 9 (Noble)",
    "queen": "HP 9 (Noble)",
    "tomb_robber": "HP 11 (Bandit)",
    "gravedigger": "HP 4 (Commoner)", "leech_collector": "HP 4 (Commoner)", "fisherman": "HP 4 (Commoner)", "lighthouse_keeper": "HP 4 (Commoner)",
    "moonshiner": "HP 4 (Commoner)",
    "sunken_shrine_keeper": "HP 9 (Acolyte)",
    "eel_catcher": "HP 4 (Commoner)", "wagon_driver": "HP 4 (Commoner)", "long_road_trader": "HP 4 (Commoner)",
    "crocodile_hunter": "HP 11 (Tribal Warrior)",
    "customs_officer": "HP 11 (Guard)",
    "jaguar_warrior": "HP 11 (Tribal Warrior)",
    "eagle_hunter": "HP 16 (Scout)",
    "camp_cook": "HP 4 (Commoner)",
    "cat": "HP 2",
    "tiger": "HP 37", "butcher": "HP 4 (Commoner)", "saddler": "HP 4 (Commoner)", "butler": "HP 4 (Commoner)",
    "carpet_seller": "HP 4 (Commoner)", "owl": "HP 1", "elk": "HP 13", "raven": "HP 2",
    "water_carrier": "HP 4 (Commoner)", "polar_bear": "HP 42",
    "beggar": "HP 4 (Commoner)", "lamplighter": "HP 4 (Commoner)", "child": "HP 4 (Commoner)", "herbalist": "HP 4 (Commoner)",
    "executioner": "HP 58 (Veteran)",
    "farmer": "HP 4 (Commoner)", "merchant": "HP 4 (Commoner)", "village_elder": "HP 4 (Commoner)",
    "blacksmith": "HP 4 (Commoner)", "barmaid": "HP 4 (Commoner)", "innkeeper": "HP 4 (Commoner)",
    "cormorant_fisher": "HP 4 (Commoner)",
    "plague_doctor": "HP 4 (Commoner)", "mayor": "HP 9 (Noble)", "priestess": "HP 27 (Priest)", "hunter": "HP 16 (Scout)",
    "priest_acolyte": "HP 11",  # SRD 5.2
    "archpriest": "HP 240",  # Monster Manual 2024
    "court_jester": "HP 4 (Commoner)",
    "town_guard_halberd": "HP 11 (Guard)", "town_guard_spear": "HP 11 (Guard)", "horse_line_guard": "HP 11 (Guard)",
    "wizard_mentor": "HP 40 (Mage)",
    # player characters
    "human_fighter": "Player character", "elf_wizard": "Player character", "dwarf_cleric": "Player character",
    "dwarf_fighter": "Player character", "halfling_rogue": "Player character",
    "half_elf_sorcerer": "Player character", "human_druid": "Player character", "tabaxi_rogue": "Player character",
    "half_orc_barbarian": "Player character", "tiefling_warlock": "Player character",
    "dragonborn_paladin": "Player character", "gnome_bard": "Player character", "elf_ranger": "Player character",
    "human_monk": "Player character",
    "tabaxi_storm_cleric_hammer": "Player character", "tabaxi_storm_cleric_lightning": "Player character",
    # candy realm (#481), SRD 5.1 stand-ins chosen for play
    "candy_confectioner": "HP 4 (Commoner)",
    "candy_gumball_seer": "HP 27 (Priest)",
    "candy_gingerbread_guard": "HP 11 (Guard)",
    "candy_gingerbread_scout": "HP 16 (Scout)",
    "candy_corn_gremlin": "HP 7 (Goblin)",
    "candy_jelly_bean_swarm": "HP 24 (Swarm of Rats)",
    "candy_cupcake_mimic": "HP 58 (Mimic)",
    "candy_licorice_serpent": "HP 13 (Constrictor Snake)",
    "candy_gummy_bear": "HP 34 (Brown Bear)",
    "candy_jawbreaker_beetle": "HP 39 (Ankheg)",
    "candy_taffy_ooze": "HP 45 (Ochre Jelly)",
    "candy_spun_sugar_wraith": "HP 67 (Wraith)",
    "candy_rock_candy_elemental": "HP 126 (Earth Elemental)",
    "candy_marshmallow_golem": "HP 133 (Clay Golem)",
    "candy_bitter_baroness": "HP 40 (Mage)",
    "candy_caramel_dragon": "HP 119 (Young Copper Dragon)",
    # no SRD stat block
    "ooze": None, "twig_blight": None, "hooded_stranger": None,
    "flameskull": None,  # no SRD stat block
    "flaming_skeleton": None,  # no SRD stat block
    "quaggoth": None,  # no SRD stat block
    "quaggoth_thonot": "HP 67",  # Monster Manual 2024
    "tree_blight": None,  # no SRD stat block
    "gulthias_blight": "HP 264",  # Monster Manual 2024
    "demilich": None,  # no SRD stat block
    "death_tyrant": None,  # no SRD stat block
    "bone_naga": None,  # no SRD stat block
    "helmed_horror": None,  # no SRD stat block
    "winged_kobold": None,  # no SRD stat block
    "animated_broom": None,  # no SRD stat block
    "mind_flayer": None,  # no stat block in SRD 5.1 or SRD 5.2 (5e-bits/5e-database)
    "mind_flayer_arcanist": None,  # no SRD stat block
    "beholder": None,  # no SRD stat block
    "beholder_zombie": None,  # no SRD stat block
    "spectator": None,  # no SRD stat block
    "piercer": None, "grell": None, "flumph": None,  # no SRD stat block
    "myconid_sovereign": None,  # no SRD stat block
    "myconid_adult": None,  # no SRD stat block
    "myconid_sprout": None,  # no SRD stat block
    "colossus": None,  # no SRD stat block
    "blob_of_annihilation": None,  # no SRD stat block
}


@functools.lru_cache(maxsize=256)
def _glyphs(text, px):
    """Filled outline of one line of text as polygons in font pixels (y up, baseline at 0)."""
    from PIL import Image, ImageDraw
    from skimage import measure
    font = truetype(px, bold=True)
    x0, y0, x1, y1 = ImageDraw.Draw(Image.new("L", (8, 8))).textbbox((0, 0), text, font=font)
    pad = 4
    img = Image.new("L", (x1 - x0 + 2 * pad, y1 - y0 + 2 * pad), 0)
    ImageDraw.Draw(img).text((pad - x0, pad - y0), text, fill=255, font=font)
    a = np.pad(np.asarray(img, dtype=float) / 255.0, 1)
    ascent = font.getmetrics()[0]
    polys = []
    for c in measure.find_contours(a, 0.5):
        if len(c) < 4:
            continue
        x = c[:, 1] - 1 - pad + x0
        y = ascent - (c[:, 0] - 1 - pad + y0)
        polys.append(np.stack([x, y], 1))
    if hasattr(CrossSection, "even_odd"):
        return CrossSection.even_odd(polys), font
    from manifold3d import FillRule  # manifold3d < 4 has no even_odd()
    return CrossSection(polys, FillRule.EvenOdd), font


def _layout(lines, em_mm, px=160):
    """Centered block of lines (font em = em_mm) as a CrossSection in mm, reading normally from above."""
    s = em_mm / px
    pitch = 1.22 * em_mm
    out = CrossSection()
    n = len(lines)
    for i, t in enumerate(lines):
        cs, font = _glyphs(t, px)
        cs = cs.scale((s, s))
        b = cs.bounds()  # (xmin, ymin, xmax, ymax)
        cap = 0.73 * em_mm
        y = (n - 1) / 2.0 * pitch - i * pitch - cap / 2.0
        out = out + cs.translate((-(b[0] + b[2]) / 2.0, y))
    return out


def _scale(lines, em, rmax):
    """Largest text scale (1.0 down to MIN_SCALE) at which the lines stay within rmax of the center; None if none does."""
    pts = np.concatenate([np.asarray(p) for p in _layout(lines, em).to_polygons()])
    r = float(np.sqrt((pts ** 2).sum(1)).max())
    return next((float(k) for k in np.linspace(1.0, MIN_SCALE, 17) if r * k + 0.1 <= rmax), None)


def _wrap(words, n):
    """Split words into n lines with the longest line as short as possible (by characters)."""
    if n == 1 or len(words) < n:
        return [" ".join(words)]
    best = None
    import itertools
    for cuts in itertools.combinations(range(1, len(words)), n - 1):
        parts = [" ".join(words[a:b]) for a, b in zip((0,) + cuts, cuts + (len(words),))]
        w = max(len(p) for p in parts)
        if best is None or w < best[0]:
            best = (w, parts)
    return best[1]


def _tails(key, stats, hp):
    """Ways to break what follows the name into lines: hit points, the other stats, then the stand-in or note."""
    line = HP.get(key) or ""
    note = []
    if line.startswith("HP"):
        line, _, block = line.partition(" (")  # "HP 4 (Commoner)" -> "HP 4" and "(Commoner)"
        items = ([line] if hp else []) + list(stats)
        note = ["(" + block] if block and items else []
    else:  # "Folklore", "Player character"
        items = list(stats)
        note = [line] if line else []
    out = []
    for n in range(1, len(items) + 1):
        size = -(-len(items) // n)
        rows = ["  ".join(items[i:i + size]) for i in range(0, len(items), size)]
        if rows + note not in out:
            if note and note[0][0] == "(":
                out.append(rows[:-1] + [f"{rows[-1]} {note[0]}"])
            out.append(rows + note)
    if not items:
        out.append(note)
        if note and " " in note[0]:
            out.append(note[0].split(" ", 1))
    return out


def label_layout(key, name, diam, stats=(), hp=True):
    """(lines, text scale, stats left out) for the underside of a base.

    The name is always there. stats ("AC 13", "CR 1/4") are added in order of importance as long as the text
    stays at MIN_STAT_SCALE or larger; the last ones are left out first."""
    rmax = base_dims(diam)[0] - 1.1
    em = _em(diam)
    words = name.split()
    for n_stats in range(len(stats), -1, -1):
        best = None
        for n in range(1, min(4, len(words)) + 1):
            for tail in _tails(key, stats[:n_stats], hp):
                lines = _wrap(words, n) + tail
                k = _scale(lines, em, rmax)
                if k is not None and (best is None or k > best[1]):
                    best = (lines, k)
        if best and (n_stats == 0 or best[1] >= MIN_STAT_SCALE):
            return best[0], best[1], list(stats[n_stats:])
    raise ValueError(f"engraving for {key!r} does not fit a {diam} mm base")


def _em(diam):
    return 2.6 if diam <= 30 else 4.4


def engraving_section(key, name, diam, stats=(), hp=True):
    """2-D engraving outline in base coordinates, mirrored to read from below."""
    lines, k, left_out = label_layout(key, name, diam, stats, hp)
    if left_out:
        print(f"{key}: no room under the base for {', '.join(left_out)}", flush=True)
    cs = _layout(lines, _em(diam) * k)
    grow = 0.15 if config.FDM else 0.08  # widen strokes toward the minimum feature size
    cs = cs.offset(grow, JoinType.Round).simplify(0.005)
    # Viewed from below (looking up +Z with +Y up), the viewer's right is -X: mirror X.
    return cs.mirror((1.0, 0.0))


def engrave(m, key, name, diam, stats=(), hp=True):
    """Cut the identification text DEPTH mm into the base bottom (z = 0)."""
    cs = engraving_section(key, name, diam, stats, hp)
    cutter = Manifold.extrude(cs, DEPTH + 0.1).translate((0.0, 0.0, -0.1))
    return m - cutter


def add_arguments(ap):
    """Command-line options of the build programs for the text under the base."""
    ap.add_argument("--no-hp", action="store_true", help="leave the hit points out of the text under the base")
    ap.add_argument("--stat", action="append", default=[], metavar="TEXT",
                    help='one more stat under the base if there is room, such as "AC 13"; repeatable, for a single figure')
