"""Tags for items that dnd-minis/src/environments.py does not cover yet. Used by build_index.py.

An entry in dnd-minis/src/environments.py always wins over one here, so an entry becomes unused once that file
has its own. The vocabulary and the merging rules (tundra -> arctic, hill -> hills, ...) are those of that file.

SRD    environment lists of the same creature in github.com/open5e/open5e-api (data/v1/wotc-srd/Monster.json and
       data/v2/wizards-of-the-coast/srd-2014/Creature.json), merged as in environments.py. Also merged here:
       caverns -> caves, underworld -> underdark, ice -> arctic, hell -> nine-hells. "volcano" (brass dragon) has no
       counterpart in the vocabulary and is dropped. Where v2 lists nearly everything, v1 is used.
REPO   read from the figure's own description (the docstring of its module: base scene and habitat). No outside source.
       Streets, houses and yards are "urban"; farm fields "grassland"; graveyards "tomb"; rivers and ponds "water".
VARIANT copied from a related creature that has a list.
"""

SRD = {
    "swarm_of_bats": "caves forest hills jungle mountain shadowfell tomb underdark urban",
    "steam_mephit": "caves forest jungle plane-of-fire plane-of-water urban water",
    "dust_mephit": "desert mountain plane-of-air plane-of-earth",
    "gynosphinx": "desert ruins",
    "nightmare": "abyss nine-hells shadowfell",
    "centaur": "feywild forest grassland",
    "unicorn": "feywild forest jungle",
    "pegasus": "astral-plane feywild forest grassland hills mountain",
    "hippogriff": "forest grassland hills mountain plane-of-air",
    "young_red_dragon": "hills mountain",
    "adult_red_dragon": "hills mountain",
    "ancient_red_dragon": "hills mountain",
    "young_blue_dragon": "coast desert",
    "adult_blue_dragon": "coast desert",
    "ancient_blue_dragon": "coast desert",
    "young_black_dragon": "swamp",
    "adult_black_dragon": "swamp",
    "ancient_black_dragon": "swamp",
    "young_white_dragon": "arctic",
    "adult_white_dragon": "arctic",
    "ancient_white_dragon": "arctic",
    "young_brass_dragon": "any desert",
    "adult_brass_dragon": "any desert",
    "ancient_brass_dragon": "any desert",
    "young_bronze_dragon": "coast desert",
    "adult_bronze_dragon": "coast desert",
    "ancient_bronze_dragon": "coast desert",
    "young_copper_dragon": "hills",
    "adult_copper_dragon": "hills",
    "ancient_copper_dragon": "hills",
    "young_gold_dragon": "forest grassland",
    "adult_gold_dragon": "forest grassland",
    "ancient_gold_dragon": "forest grassland",
    "young_silver_dragon": "mountain urban",
    "adult_silver_dragon": "mountain urban",
    "ancient_silver_dragon": "mountain urban",
    "warhorse_skeleton": "any ruins",
    "azer": "caves plane-of-fire",
    "solar": "astral-plane temple",
    "black_pudding": "caves ruins sewer underdark water",
    "duergar": "underdark",
    "invisible_stalker": "grassland laboratory plane-of-air swamp temple urban",
    "drow": "underdark",
    "red_dragon_wyrmling": "mountain",
    "green_dragon_wyrmling": "forest jungle",
    "adult_green_dragon": "forest",
    "ancient_green_dragon": "forest",
    "blue_dragon_wyrmling": "desert",
    "black_dragon_wyrmling": "swamp",
    "white_dragon_wyrmling": "arctic mountain",
    "brass_dragon_wyrmling": "desert",
    "bronze_dragon_wyrmling": "water",
    "copper_dragon_wyrmling": "hills mountain",
    "gold_dragon_wyrmling": "astral-plane grassland ruins water",
    "silver_dragon_wyrmling": "feywild mountain",
    "merfolk": "coast desert water",
    "shrieker": "caves forest swamp underdark",
    "ochre_jelly": "caves ruins sewer underdark water",
    "grimlock": "caves plane-of-earth ruins sewer shadowfell tomb underdark",
    "homunculus": "laboratory",
    "awakened_shrub": "forest jungle laboratory swamp",
    "gray_ooze": "caves mountain plane-of-earth ruins sewer underdark water",
    "axe_beak": "forest grassland hills jungle swamp",
    "deep_gnome": "caves underdark",
    "half_red_dragon_veteran": "desert hills mountain plane-of-fire ruins urban",
}

VARIANT = {
    "goblin_shaman": "goblin_scimitar",
    "orc_shaman": "orc_warrior",
    "kobold_sorcerer": "kobold_spear",
    "skeleton_mage": "skeleton_warrior",
}

REPO = {
    "jackalwere": "desert ruins", "faerie_dragon": "forest feywild", "wendigo": "arctic forest",
    "death_knight": "tomb ruins", "headless_horseman": "tomb", "krampus": "arctic mountain urban",
    "bone_golem": "tomb", "kappa": "water", "draugr": "tomb arctic", "tengu": "mountain", "tofu_kozo": "urban",
    "nuckelavee": "coast water", "redcap": "ruins", "konaki_jiji": "mountain", "leshy": "forest",
    "kasa_obake": "temple", "clockwork_soldier": "laboratory", "plague_zombie": "urban", "kitsune": "temple grassland",
    "tatzelwurm": "mountain", "wolpertinger": "forest", "rusalka": "forest water", "amphisbaena": "desert ruins",
    "lamassu": "urban temple", "cerberus": "nine-hells tomb", "kelpie": "water", "siren": "coast water",
    "vodyanoy": "water swamp", "bog_mummy": "swamp", "nue": "mountain", "jiangshi": "tomb",
    "hippocampus": "water", "qilin": "grassland", "girtablilu": "desert mountain", "baku": "urban",
    "yuki_onna": "arctic", "topiary_lion": "urban", "jersey_devil": "forest", "chupacabra": "grassland",
    "mothman": "urban", "bean_nighe": "water", "black_shuck": "tomb", "domovoi": "urban", "peryton": "mountain",
    "gremlin": "laboratory", "kamikiri": "urban", "ammit": "temple tomb", "tikbalang": "forest jungle",
    "gashadokuro": "tomb grassland", "rokurokubi": "urban", "mikoshi_nyudo": "urban", "tsuchigumo": "caves mountain",
    "nekomata": "mountain", "nopperabo": "urban", "umibozu": "water", "mapinguari": "jungle", "nemean_lion": "caves",
    "kamaitachi": "grassland", "akaname": "urban", "bake_kujira": "coast water", "wulver": "coast water",
    "ahool": "jungle", "selkie": "coast water", "puca": "hills grassland", "firebird": "forest grassland",
    "thunderbird": "mountain", "bunyip": "swamp water", "ahuizotl": "water", "manananggal": "grassland",
    "bakunawa": "water", "grootslang": "caves desert", "kurobozu": "urban", "bake_danuki": "urban",
    "kasha": "urban tomb", "dorotabo": "grassland water", "hyakume": "temple", "onyudo": "mountain",
    "amanojaku": "temple", "shuten_doji": "mountain", "yamata_no_orochi": "hills", "fujin": "mountain plane-of-air",
    "satori": "mountain forest", "raijin": "mountain plane-of-air", "uwan": "temple urban", "keukegen": "urban",
    "yamajijii": "mountain forest arctic", "bakeneko": "urban", "bake_kani": "ruins temple mountain",
    "nuribotoke": "urban", "akashita": "grassland water", "shojo": "coast water", "nure_onna": "coast water",
    "kubikajiri": "tomb", "ippon_datara": "mountain arctic", "mujina": "urban", "jinmenju": "mountain",
    "ubagabi": "temple", "hihi": "mountain temple", "okiku": "urban", "yanari": "urban", "hone_onna": "tomb",
    "sunakake_baba": "temple forest", "shiro_uneri": "urban", "tsuchinoko": "mountain grassland",
    "hyosube": "grassland water", "tenjoname": "urban", "katawaguruma": "urban", "onamazu": "caves water",
    "jorogumo": "water caves", "kiyohime": "temple", "yamabiko": "mountain", "gaki": "tomb",
    "smoke_mephit": "plane-of-fire", "mud_mephit": "swamp", "vine_blight": "ruins forest", "needle_blight": "forest",
    "ningyo": "coast water", "kyokotsu": "urban ruins", "kosode_no_te": "urban", "biwa_bokuboku": "temple",
    "omukade": "mountain", "sagari": "grassland", "kudan": "grassland urban", "hitotsume_kozo": "temple",
    "tenome": "grassland", "ittan_momen": "grassland", "kuchisake_onna": "urban", "abura_sumashi": "mountain",
    "kodama": "forest", "chochin_obake": "urban", "namahage": "arctic urban", "nurikabe": "grassland",
    "shisa": "urban coast", "inugami": "temple", "sazae_oni": "coast water", "amabie": "coast water",
    "bakezori": "urban", "azukiarai": "water", "okubi": "temple", "ubume": "water", "ao_andon": "urban",
    "nurarihyon": "urban", "zashiki_warashi": "urban", "enenra": "forest", "shokera": "urban", "oboroguruma": "urban",
    "tsurube_otoshi": "forest", "ushi_oni": "coast water", "mokumokuren": "ruins urban",
    "nuppeppo": "temple tomb urban", "wanyudo": "grassland", "yamauba": "mountain", "tesso": "temple",
    "yatagarasu": "mountain", "raiju": "forest", "basan": "forest", "kijimuna": "coast forest", "hoko": "forest",
    "futakuchi_onna": "urban",
}

# Village sets: key prefix -> (set name, environments). build_index.py stops at a building with any other prefix.
BUILDING_SETS = {
    "arctic": ("arctic", "arctic"), "coast": ("coastal", "coast"), "desert": ("desert", "desert"),
    "forest": ("forest", "forest"), "mtn": ("mountain", "mountain"), "swamp": ("swamp", "swamp"),
    "capital": ("capital", "urban"), "jp": ("japanese", "urban"), "rustic": ("rustic", "urban"),
    "jungle": ("jungle", "jungle urban"), "ud": ("underdark", "underdark urban"),  # Jungle Temple City, Underdark Cavern City
    "hell": ("infernal", "nine-hells urban"),  # Infernal Citadel
    "ruin": ("ruins", "ruins sewer"),  # Fallen City and Sewers
    "steppe": ("steppe", "grassland"),  # Steppe Nomad Camp
    "eth": ("ethereal", "ethereal-plane astral-plane"),  # Ethereal Mist Village
    # planned sets, environments as in their tracking issues (#141, #189, #1518, #1540, #1561, #1582, #1603)
    "gothic": ("gothic", "shadowfell tomb"), "war": ("warcamp", "hills"),
    "river": ("river", "water grassland"),
    "isle": ("island", "coast water"), "reef": ("underwater", "water plane-of-water"), "fey": ("feywild", "feywild"),
    "cog": ("clockwork", "laboratory urban"),
}
# The first village set, whose keys have no prefix: tagged as "rustic".
FIRST_SET = {"cottage", "tavern", "general_store", "forge", "temple", "watchtower", "well", "market_stall"}
# Added when the word occurs in the display name of a building.
BUILDING_WORDS = {
    "ruin": "ruins", "temple": "temple", "shrine": "temple", "cathedral": "temple", "chapel": "temple",
    "pagoda": "temple", "tomb": "tomb", "cave": "caves", "mine": "caves", "mage tower": "laboratory",
    "sewer": "sewer",
}
PROPS = {"gravestones": "tomb", "tree": "forest"}  # every other prop: "any"

MAPS = {  # from the title, subtitle and terrain of dnd-maps/maps/<key>.yaml
    "camp_bandit": "forest", "canyon_desert": "desert ruins tomb", "cave_limestone": "caves water",
    "cave_sea": "coast caves water", "crypt_barrow": "grassland tomb",
    "village_capital": "urban", "village_japan": "grassland urban water", "village_jungle": "jungle ruins urban",
    "mine_abandoned": "caves mountain", "river_ford": "grassland forest water", "pass_mountain": "arctic mountain",
    "ruin_watchtower": "grassland hills ruins", "trail_forest_ambush": "forest",
    "underworld_chasm": "underdark caves water", "underworld_fungal": "underdark caves", "village_rustic": "urban",
    "village_infernal": "nine-hells urban",
    "lake_frozen": "arctic water", "pass_volcanic": "mountain", "sewer_city": "sewer urban water",
    "village_steppe": "grassland water urban",
    "village_arctic": "arctic coast urban", "village_coastal": "coast caves urban", "village_desert": "desert ruins urban",
    "village_forest": "forest ruins urban water", "village_mountain": "hills mountain urban", "village_swamp": "swamp urban water",
}

# key -> SRD stat block (name as in dnd/srd_monsters.json), where engrave.py's hit points come from a stat block
# that is neither the figure's name nor a stand-in named in parentheses. Picked by the hit points engraved.
STAT_BLOCKS = {
    "merfolk_wavebender_breaker": "Merfolk Wavebender",
    "merfolk_wavebender_crest": "Merfolk Wavebender",
}
