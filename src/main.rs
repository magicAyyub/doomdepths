use rand::{RngExt, rngs::ThreadRng};

#[derive(Debug)]
struct MonsterStat{
    max_health: u16,
    health: u16,
    attack_min: u16,
    attack_max: u16,
    defense: u16
}
impl MonsterStat {
    fn generate_stat(rng: &mut ThreadRng) -> Self {
        let generated_life: u16 = rng.random_range(10..30);
        MonsterStat {
            max_health: generated_life,
            health: generated_life,
            attack_min: rng.random_range(1..5),
            attack_max: rng.random_range(5..10),
            defense: rng.random_range(1..4)
        }     
    }
}

#[derive(Debug)]
struct Monster {
    // monster_type: Enum, // TODO: peu être utile 
    stat: MonsterStat
}

impl Monster {
    fn new(rng: &mut ThreadRng) -> Self{
        Monster {stat: MonsterStat::generate_stat(rng)}
    }

    fn hurt(&mut self, attack_power: u16) {
        let damage = attack_power.saturating_sub(self.stat.defense).max(1);
        self.stat.health = self.stat.health.saturating_sub(damage)
    }

    fn is_dead(&self) -> bool {
        self.stat.health == 0
    }
}

struct Player {
    max_health : u16,
    health: u16,
    attack_per_turn: u16,
}

impl Player {
    fn new() -> Self {
        Player { 
            max_health: 100, 
            health: 100, 
            attack_per_turn: 3 
        }
    }

    fn attack(&self, monster: &mut Monster, power: u16) {
        for _ in 0..self.attack_per_turn{
            if monster.is_dead() { break;}
            monster.hurt(power);
        }
    }
}


fn main() {
    const MAX_MONSTERS: u16 = 5;
    const PLAYER_ATTACK_POWER: u16 = 10;   

    // Générate random monster
    let mut monsters: Vec<Monster> = Vec::new();
    let mut rng    = rand::rng(); 
    let total_to_generate: u16 = rng.random_range(1..=MAX_MONSTERS);
    for _i in 1..=total_to_generate {
        monsters.push(Monster::new(&mut rng));
    }

    // Générate the player
    let player: Player = Player::new();
    println!("{} / {}", player.health, player.max_health);
 
    // attack the first monster
    player.attack(&mut monsters[0], PLAYER_ATTACK_POWER);
    println!("{} / {}", monsters[0].stat.health, monsters[0].stat.max_health);

}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_monster() -> Monster {
        Monster {
            stat: MonsterStat { 
                max_health: 20, 
                health: 20, 
                attack_min: 2, 
                attack_max: 8, 
                defense: 3 
            }
        }
    }

    #[test]
    fn une_attaque_faible_inflige_au_moins_un_degat() {
        let mut monster = create_monster();
        // hurt the monster
        monster.hurt(2);
        assert_eq!(monster.stat.health, 19)
    }

    #[test]
    fn une_defense_reduit_le_degat_inflige() {
        let mut monster = create_monster();
        // hurt the monster
        monster.hurt(10);
        assert_eq!(monster.stat.health, 13)
    }

    #[test]
    fn une_attaque_extreme_laisse_0_pv() {
        let mut monster = create_monster();
        // hurt the monster
        monster.hurt(50);
        assert_eq!(monster.stat.health, 0)
    }

    #[test]
    fn le_monstre_est_mort() {
        let mut monster = create_monster();
        // hurt the monster
        monster.hurt(50);
        assert!(monster.is_dead())
    }

    #[test]
    fn le_monstre_est_vivant() {
        let mut monster = create_monster();
        // hurt the monster
        monster.hurt(10);
        assert!(!monster.is_dead())
    }

    #[test]
    fn le_joueur_frappe_autant_de_fois_que_ses_attaques_par_tour() {
        let player: Player = Player::new();
        let mut monster = create_monster();
        // attack
       player.attack(&mut monster, 5);
       assert_eq!(monster.stat.health, 14)
    }
}