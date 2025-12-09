// Imports module Rust Standard Library with format
use std::fmt;
// Imports module Rust Standard Library with input/output or read/write
use std::io;

#[derive(Debug, Clone)]
pub struct Player<T>{
    first_name: String,
    last_name: String,
    jersey: T,
}

#[derive(Debug)]
pub struct Team<Usize> {
    players: Vec<Player<Usize>>,
}

impl<Usize: std::cmp::PartialEq> Team<Usize> {
    fn get_player(&self, jersey: Usize) -> Option<&Player<Usize>> {
        self.players.iter().find(|&player| player.jersey == jersey)
    }
}

impl<T: std::fmt::Display> fmt::Display for Player<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> Result<(), std::fmt::Error> {
        write!(
            f,
            "First Name: {}\nLast Name: {}\nJersey: {}",
            self.first_name, self.last_name, self.jersey
        )
    }
}

impl<T> Player<T> {
    fn new(first_name: String, last_name: String, jersey: T) -> Player<T> {
        Self {first_name, last_name, jersey }
    }
}


// Create crate/lib?
fn get_players<T>() -> Team<usize> {
    let player_list = vec![
        Player::new("Alex".to_string(), "Norgeot".to_string(), 5 as usize),
        Player::new("Benji".to_string(), "Griffiths".to_string(), 6 as usize),
        Player::new("Will".to_string(), "Napierala".to_string(), 7 as usize),
        Player::new("Timmy".to_string(), "McQueeney".to_string(), 8 as usize),
        Player::new("Andres".to_string(), "Ordonez Acosta".to_string(), 10 as usize),
        Player::new("Kwame".to_string(), "Amissah-Arthur".to_string(), 11 as usize),
        Player::new("Mathieu".to_string(), "Six".to_string(), 12 as usize),
        Player::new("Nick".to_string(), "Nowak".to_string(), 13 as usize),
        Player::new("Agastya".to_string(), "Chaudhry".to_string(), 14 as usize),
        Player::new("Jon".to_string(), "Smith".to_string(), 15 as usize),
        Player::new("Mariano".to_string(), "Kool".to_string(), 17 as usize),
        Player::new("Hunter".to_string(), "Bulich".to_string(), 18 as usize),
        Player::new("Terriek".to_string(), "Brown".to_string(), 19 as usize),
        Player::new("Wilson".to_string(), "Mount".to_string(), 20 as usize),
        Player::new("Joseph".to_string(), "Allen".to_string(), 21 as usize),
        Player::new("Kayden".to_string(), "Zachgo".to_string(), 22 as usize),
        Player::new("Devin".to_string(), "Chandler".to_string(), 23 as usize),
        Player::new("Ollie".to_string(), "Lincoln".to_string(), 24 as usize),
        Player::new("Fischer".to_string(), "Brogan".to_string(), 26 as usize),
        Player::new("Kyle".to_string(), "Riegel".to_string(), 27 as usize),
        Player::new("Matthew".to_string(), "Morrison".to_string(), 28 as usize),
        Player::new("Drew".to_string(), "Cover".to_string(), 29 as usize),
        Player::new("Jelani".to_string(), "Usim".to_string(), 30 as usize),
        Player::new("Tanner".to_string(), "Cummings".to_string(), 31 as usize),
        Player::new("Lebohang".to_string(), "Mathikga".to_string(), 32 as usize),
    ];
 
    let mut team: Team<usize> = Team {
        players: player_list.clone(),
    };

    for Player{first_name, last_name, jersey } in player_list {
        let player = Player {
            first_name,
            last_name,
            jersey,
        };

        team.players.push(player);
    }

    team
}
fn main() {
    let list: Team<usize> = get_players::<usize>();

    let mut jersey_list: Vec<u8> = Vec::new();
    for player in &list.players {
        jersey_list.push(player.jersey.try_into().unwrap())
    }

    loop {

        println!("\nPlease enter a jersey number from the list below or type q to quit:\n{:?}\n", jersey_list);

        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        if input.trim() == "q" || input.trim() == "Q" {
            break;
        }
        
        match input.trim().parse::<u8>() {
            Ok(jersey) => {
                if let Some(player) = list.get_player(jersey.into()) {
                    println!("\n{}", player);
                } else {
                    continue;
                }
                /* match list.get_player(jersey) {
                    Some(player) => println!("{}"),
                    None => continue,
                }; */
            },
            Err(_) => {
                continue;
            }
        };
    }
}