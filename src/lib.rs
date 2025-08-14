#![warn(clippy::all, rust_2018_idioms)]

mod app;
use std::{collections::HashMap, error::Error, fmt, fs::File, io::BufReader, sync::Mutex};

pub use app::App;
use peppi::{game::{immutable::Game, Player}, io::slippi::read};
use rayon::prelude::*;
use walkdir::WalkDir;

pub enum Sort {
    AlphabeticalAsc,
    AlphabeticalDesc,
    CountAsc,
    CountDesc,
}

pub enum Id {
    Code(String),
    Nickname(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Character {
    CaptainFalcon,
    DonkeyKong,
    Fox,
    MrGameAndWatch,
    Kirby,
    Bowser,
    Link,
    Luigi,
    Mario,
    Marth,
    Mewtwo,
    Ness,
    Peach,
    Pikachu,
    IceClimbers,
    Jigglypuff,
    Samus,
    Yoshi,
    Zelda,
    Sheik,
    Falco,
    YoungLink,
    DrMario,
    Roy,
    Pichu,
    Ganondorf,
    MasterHand,
    MaleWireframe,
    FemaleWireframe,
    GigaBowser,
    CrazyHand,
    Sandbag,
    Popo,
    Unknown,
}

impl Character {
    pub fn from_id(id: u8) -> Self {
        match id {
            0 => Self::CaptainFalcon,
            1 => Self::DonkeyKong,
            2 => Self::Fox,
            3 => Self::MrGameAndWatch,
            4 => Self::Kirby,
            5 => Self::Bowser,
            6 => Self::Link,
            7 => Self::Luigi,
            8 => Self::Mario,
            9 => Self::Marth,
            10 => Self::Mewtwo,
            11 => Self::Ness,
            12 => Self::Peach,
            13 => Self::Pikachu,
            14 => Self::IceClimbers,
            15 => Self::Jigglypuff,
            16 => Self::Samus,
            17 => Self::Yoshi,
            18 => Self::Zelda,
            19 => Self::Sheik,
            20 => Self::Falco,
            21 => Self::YoungLink,
            22 => Self::DrMario,
            23 => Self::Roy,
            24 => Self::Pichu,
            25 => Self::Ganondorf,
            26 => Self::MasterHand,
            27 => Self::MaleWireframe,
            28 => Self::FemaleWireframe,
            29 => Self::GigaBowser,
            30 => Self::CrazyHand,
            31 => Self::Sandbag,
            32 => Self::Popo,
            _ => Self::Unknown,
        }
    }
    pub fn get_melee_icon(character: Self) -> Option<String> {
        let icon = match character {
            Self::CaptainFalcon => Some("assets/character_icons/melee/captain_falcon_melee.png"),
            Self::DonkeyKong => Some("assets/character_icons/melee/donkey_kong_melee.png"),
            Self::Fox => Some("assets/character_icons/melee/fox_melee.png"),
            Self::MrGameAndWatch => Some("assets/character_icons/melee/mr_game_and_watch_melee.png"),
            Self::Kirby => Some("assets/character_icons/melee/kirby_melee.png"),
            Self::Bowser => Some("assets/character_icons/melee/bowser_melee.png"),
            Self::Link => Some("assets/character_icons/melee/link_melee.png"),
            Self::Luigi => Some("assets/character_icons/melee/luigi_melee.png"),
            Self::Mario => Some("assets/character_icons/melee/mario_melee.png"),
            Self::Marth => Some("assets/character_icons/melee/marth_melee.png"),
            Self::Mewtwo => Some("assets/character_icons/melee/mewtwo_melee.png"),
            Self::Ness => Some("assets/character_icons/melee/ness_melee.png"),
            Self::Peach => Some("assets/character_icons/melee/peach_melee.png"),
            Self::Pikachu => Some("assets/character_icons/melee/pikachu_melee.png"),
            Self::IceClimbers => Some("assets/character_icons/melee/ice_climbers_melee.png"),
            Self::Jigglypuff => Some("assets/character_icons/melee/jigglypuff_melee.png"),
            Self::Samus => Some("assets/character_icons/melee/samus_melee.png"),
            Self::Yoshi => Some("assets/character_icons/melee/yoshi_melee.png"),
            Self::Zelda => Some("assets/character_icons/melee/zelda_melee.png"),
            Self::Sheik => Some("assets/character_icons/melee/sheik_melee.png"),
            Self::Falco => Some("assets/character_icons/melee/falco_melee.png"),
            Self::YoungLink => Some("assets/character_icons/melee/young_link_melee.png"),
            Self::DrMario => Some("assets/character_icons/melee/dr_mario_melee.png"),
            Self::Roy => Some("assets/character_icons/melee/roy_melee.png"),
            Self::Pichu => Some("assets/character_icons/melee/pichu_melee.png"),
            Self::Ganondorf => Some("assets/character_icons/melee/ganon_melee.png"),
            Self::MasterHand => None,
            Self::MaleWireframe => None,
            Self::FemaleWireframe => None,
            Self::GigaBowser => None,
            Self::CrazyHand => None,
            Self::Sandbag => None,
            Self::Popo => None,
            Self::Unknown => None,
        };
        return icon.map(|s| s.to_string());
    }
}

impl fmt::Display for Character {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::CaptainFalcon => "Captain Falcon",
            Self::DonkeyKong => "Donkey Kong",
            Self::Fox => "Fox",
            Self::MrGameAndWatch => "Mr. Game and Watch",
            Self::Kirby => "Kirby",
            Self::Bowser => "Bowser",
            Self::Link => "Link",
            Self::Luigi => "Luigi",
            Self::Mario => "Mario",
            Self::Marth => "Marth",
            Self::Mewtwo => "Mewtwo",
            Self::Ness => "Ness",
            Self::Peach => "Peach",
            Self::Pikachu => "Pikachu",
            Self::IceClimbers => "Ice Climbers",
            Self::Jigglypuff => "Jigglypuff",
            Self::Samus => "Samus",
            Self::Yoshi => "Yoshi",
            Self::Zelda => "Zelda",
            Self::Sheik => "Sheik",
            Self::Falco => "Falco",
            Self::YoungLink => "Young Link",
            Self::DrMario => "Dr. Mario",
            Self::Roy => "Roy",
            Self::Pichu => "Pichu",
            Self::Ganondorf => "Ganondorf",
            Self::MasterHand => "Master Hand",
            Self::MaleWireframe => "Male Wireframe",
            Self::FemaleWireframe => "Female Wireframe",
            Self::GigaBowser => "Giga Bowser",
            Self::CrazyHand => "Crazy Hand",
            Self::Sandbag => "Sandbag",
            Self::Popo => "Popo",
            Self::Unknown => "UNKNOWN",
        };
        write!(f, "{}", name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stage {
    FountainOfDreams,
    PokemonStadium,
    PeachCastle,
    KongoJungle,
    Brinstar,
    Corneria,
    YoshisStory,
    Onett,
    MuteCity,
    RainbowCruise,
    JungleJapes,
    GreatBay,
    HyruleTemple,
    BrinstarDepths,
    YoshisIsland,
    GreenGreens,
    Fourside,
    MushroomKingdomI,
    MushroomKingdomII,
    Venom,
    PokeFloats,
    BigBlue,
    IcicleMountain,
    Icetop,
    FlatZone,
    DreamLandN64,
    YoshisIslandN64,
    KongoJungleN64,
    Battlefield,
    FinalDestination,
    Unknown,
}

impl Stage {
    pub fn from_id(id: u16) -> Self {
        match id {
            2 => Stage::FountainOfDreams,
            3 => Stage::PokemonStadium,
            4 => Stage::PeachCastle,
            5 => Stage::KongoJungle,
            6 => Stage::Brinstar,
            7 => Stage::Corneria,
            8 => Stage::YoshisStory,
            9 => Stage::Onett,
            10 => Stage::MuteCity,
            11 => Stage::RainbowCruise,
            12 => Stage::JungleJapes,
            13 => Stage::GreatBay,
            14 => Stage::HyruleTemple,
            15 => Stage::BrinstarDepths,
            16 => Stage::YoshisIsland,
            17 => Stage::GreenGreens,
            18 => Stage::Fourside,
            19 => Stage::MushroomKingdomI,
            20 => Stage::MushroomKingdomII,
            22 => Stage::Venom,
            23 => Stage::PokeFloats,
            24 => Stage::BigBlue,
            25 => Stage::IcicleMountain,
            26 => Stage::Icetop,
            27 => Stage::FlatZone,
            28 => Stage::DreamLandN64,
            29 => Stage::YoshisIslandN64,
            30 => Stage::KongoJungleN64,
            31 => Stage::Battlefield,
            32 => Stage::FinalDestination,
            _ => Stage::Unknown,
        }
    }

        pub fn get_stage_icon(stage: Self) -> Option<String> {
        let icon = match stage {
            Self::FountainOfDreams => Some("assets/stage_icons/fountain_of_dreams.png"),
            Self::PokemonStadium => Some("assets/stage_icons/pokemon_stadium.png"),
            Self::PeachCastle => Some("assets/stage_icons/princess_peachs_castle.png"),
            Self::KongoJungle => Some("assets/stage_icons/kongo_jungle.png"),
            Self::Brinstar => Some("assets/stage_icons/brinstar.png"),
            Self::Corneria => Some("assets/stage_icons/corneria.png"),
            Self::YoshisStory => Some("assets/stage_icons/yoshis_story.png"),
            Self::Onett => Some("assets/stage_icons/onett.png"),
            Self::MuteCity => Some("assets/stage_icons/mute_city.png"),
            Self::RainbowCruise => Some("assets/stage_icons/rainbow_cruise.png"),
            Self::JungleJapes => Some("assets/stage_icons/jungle_japes.png"),
            Self::GreatBay => Some("assets/stage_icons/great_bay.png"),
            Self::HyruleTemple => Some("assets/stage_icons/hyrule_temple.png"),
            Self::BrinstarDepths => Some("assets/stage_icons/brinstar_depths.png"),
            Self::YoshisIsland => Some("assets/stage_icons/yoshis_island.png"),
            Self::GreenGreens => Some("assets/stage_icons/green_greens.png"),
            Self::Fourside => Some("assets/stage_icons/fourside.png"),
            Self::MushroomKingdomI => Some("assets/stage_icons/mushroom_kingdom_1.png"),
            Self::MushroomKingdomII => Some("assets/stage_icons/mushroom_kingdom_2.png"),
            Self::Venom => Some("assets/stage_icons/venom.png"),
            Self::PokeFloats => Some("assets/stage_icons/poke_floats.png"),
            Self::BigBlue => Some("assets/stage_icons/big_blue.png"),
            Self::IcicleMountain => Some("assets/stage_icons/icicle_mountain.png"),
            Self::Icetop => None,
            Self::FlatZone => Some("assets/stage_icons/flat_zone.png"),
            Self::DreamLandN64 => Some("assets/stage_icons/dream_land_64.png"),
            Self::YoshisIslandN64 => Some("assets/stage_icons/yoshis_island_64.png"),
            Self::KongoJungleN64 => Some("assets/stage_icons/kongo_jungle_64.png"),
            Self::Battlefield => Some("assets/stage_icons/battlefield.png"),
            Self::FinalDestination => Some("assets/stage_icons/final_destination.png"),
            Self::Unknown => None,
        };
        return icon.map(|s| s.to_string());
    }
}

impl fmt::Display for Stage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::FountainOfDreams => "Fountain of Dreams",
            Self::PokemonStadium => "Pokemon Stadium",
            Self::PeachCastle => "Peach's Castle",
            Self::KongoJungle => "Kongo Jungle",
            Self::Brinstar => "Brinstar",
            Self::Corneria => "Corneria",
            Self::YoshisStory => "Yoshi's Story",
            Self::Onett => "Onett",
            Self::MuteCity => "Mute City",
            Self::RainbowCruise => "Rainbow Cruise",
            Self::JungleJapes => "Jungle Japes",
            Self::GreatBay => "Great Bay",
            Self::HyruleTemple => "Hyrule Temple",
            Self::BrinstarDepths => "Brinstar Depths",
            Self::YoshisIsland => "Yoshi's Island",
            Self::GreenGreens => "Green Greens",
            Self::Fourside => "Fourside",
            Self::MushroomKingdomI => "Mushroom Kingdom I",
            Self::MushroomKingdomII => "Mushroom Kingdom II",
            Self::Venom => "Venom",
            Self::PokeFloats => "Poke Floats",
            Self::BigBlue => "Big Blue",
            Self::IcicleMountain => "Icicle Mountain",
            Self::Icetop => "Icetop",
            Self::FlatZone => "Flat Zone",
            Self::DreamLandN64 => "Dream Land 64",
            Self::YoshisIslandN64 => "Yoshi's Island 64",
            Self::KongoJungleN64 => "Kongo Jungle 64",
            Self::Battlefield => "Battlefield",
            Self::FinalDestination => "Final Destination",
            Self::Unknown => "UNKNOWN",
        };
        write!(f, "{}", name)
    }
}

fn load_game(path: &str) -> Result<Game, Box<dyn Error>> {
    let file = File::open(&path)?;
    let mut reader = BufReader::new(file);

    let game =
        read(&mut reader, None).map_err(|_| format!("Failed to deserialize game from {}", path))?;

    return Ok(game);
}

pub fn scan_dir(path: &str) -> Vec<Game> {
    WalkDir::new(path)
        .into_iter()
        .par_bridge() 
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .path()
                .extension()
                .map_or(false, |ext| ext == "slp")
        })
        .filter_map(|entry| {
            let path_str = entry.path().to_str()?;
            match load_game(path_str) {
                Ok(game) => Some(game),
                Err(e) => {
                    eprintln!("Failed to load game from {:?}: {}", entry.path(), e);
                    None
                }
            }
        })
        .collect()
}

fn get_player_from_port<'a>(game: &'a Game, port: usize) -> Option<&'a Player> {
    let index = match port {
        0..=3 => port,
        _ => return None,
    };
    game.start.players.get(index)
}

fn get_winner(game: &Game) -> Option<&Player> {
    let winner_port = game
        .end
        .as_ref()
        .and_then(|end| {
            end.players
                .as_ref()
                .and_then(|players| players.iter().find(|player_end| player_end.placement == 0))
        })
        .map(|player_end| player_end.port);

    return winner_port.and_then(|port| get_player_from_port(game, port as usize));
}

fn get_total_wins(games: &Vec<Game>, id: &Id) -> i32 {
    return games
        .par_iter()
        .filter_map(|game| {
            let winner = get_winner(game)?;
            let netplay = winner.netplay.as_ref()?;

            match &id {
                Id::Code(code) if &netplay.code.to_normalized() == code => Some(1),
                Id::Nickname(name) if &netplay.name.to_normalized() == name => Some(1),
                _ => None,
            }
        })
        .sum();
}

pub fn get_total_wins_per_character(games: &Vec<Game>, id: &Id, sort: Sort) -> Vec<(Character, usize)> {
    let wins_by_character = Mutex::new(HashMap::new());

    games.par_iter().for_each(|game| {
        if let Some(winner) = get_winner(game) {
            if let Some(netplay) = &winner.netplay {
                let matched = match id {
                    Id::Code(code) => &netplay.code.to_normalized() == code,
                    Id::Nickname(name) => &netplay.name.to_normalized() == name,
                };

                if matched {
                    let character = Character::from_id(winner.character);
                    let mut map = wins_by_character.lock().unwrap();
                    *map.entry(character).or_insert(0) += 1;
                }
            }
        }
    });

    let mut sorted: Vec<_> = wins_by_character
        .into_inner()
        .unwrap()
        .into_iter()
        .collect();

    match sort {
        Sort::AlphabeticalAsc => sorted.sort_by_key(|(c, _)| c.to_string()),
        Sort::AlphabeticalDesc => sorted.sort_by_key(|(c, _)| std::cmp::Reverse(c.to_string())),
        Sort::CountAsc => sorted.sort_by_key(|(_, count)| *count),
        Sort::CountDesc => sorted.sort_by_key(|(_, count)| std::cmp::Reverse(*count)),
    }

    sorted
}

pub fn get_total_wins_per_stage(games: &Vec<Game>, id: &Id, sort: Sort) -> Vec<(Stage, u16)> {
    let wins_by_stage = Mutex::new(HashMap::new());

    games.par_iter().for_each(|game| {
        if let Some(winner) = get_winner(game) {
            if let Some(netplay) = &winner.netplay {
                let matched = match id {
                    Id::Code(code) => &netplay.code.to_normalized() == code,
                    Id::Nickname(name) => &netplay.name.to_normalized() == name,
                };

                if matched {
                    let stage = Stage::from_id(game.start.stage);
                    let mut map = wins_by_stage.lock().unwrap();
                    *map.entry(stage).or_insert(0) += 1;
                }
            }
        }
    });

    let mut sorted: Vec<_> = wins_by_stage
        .into_inner()
        .unwrap()
        .into_iter()
        .collect();

    match sort {
        Sort::AlphabeticalAsc => sorted.sort_by_key(|(c, _)| c.to_string()),
        Sort::AlphabeticalDesc => sorted.sort_by_key(|(c, _)| std::cmp::Reverse(c.to_string())),
        Sort::CountAsc => sorted.sort_by_key(|(_, count)| *count),
        Sort::CountDesc => sorted.sort_by_key(|(_, count)| std::cmp::Reverse(*count)),
    }

    return sorted;
}
