use rand::{RngExt, rngs::ThreadRng};

#[derive(Debug)]
struct MonsterStat{
    level: u16,
    max_health: u16,
    health: u16,
    attack_min: u16,
    attack_max: u16,
    defense: u16
}
impl MonsterStat {
    fn generate_stat(rng: &mut ThreadRng, level: u16) -> Self {
        let bonus_base: u16 = level - 1;
        // +5 points de vie à chaque manche (nouvelle génération de monstre)
        let generated_life: u16 = rng.random_range(10..30) + (bonus_base * 5);
        MonsterStat {
            level: level,
            max_health: generated_life,
            health: generated_life,
            // +1 sur l'attaque min et max du monstre à chaque manches
            attack_min: rng.random_range(1..5) + bonus_base,
            attack_max: rng.random_range(5..10) + bonus_base,
            // +1 défense toutes les 3 manches
            defense: rng.random_range(1..4) + (bonus_base / 3) 
        }     
    }
}

#[derive(Debug)]
struct Monster {
    // monster_type: Enum, // TODO: peu être utile 
    stat: MonsterStat
}

impl Monster {
    fn new(rng: &mut ThreadRng, level: u16) -> Self{
        Monster {stat: MonsterStat::generate_stat(rng, level)}
    }

    fn hurt(&mut self, attack_power: u16) {
        let damage = attack_power.saturating_sub(self.stat.defense).max(1);
        self.stat.health = self.stat.health.saturating_sub(damage)
    }

    fn is_dead(&self) -> bool {
        self.stat.health == 0
    }

    fn generate_damage(&self, rng: &mut ThreadRng) -> u16 {
        rng.random_range(self.stat.attack_min..=self.stat.attack_max)
    }
}

fn generate_monsters(rng:&mut ThreadRng, max: u16, level: u16) -> Vec<Monster> {
    let mut monsters: Vec<Monster> = Vec::new();
    for _i in 1..=rng.random_range(1..=max) {
        monsters.push(Monster::new(rng, level));
    }
    monsters
}

struct Player {
    max_health : u16,
    health: u16,
    attack_per_turn: u16,
    remaining_attack: u16
}

impl Player {
    fn new() -> Self {
        Player { 
            max_health: 100, 
            health: 100, 
            attack_per_turn: 3,
            remaining_attack: 3 
        }
    }

    fn attack(&mut self, monster: &mut Monster, power: u16) -> bool {
        if self.remaining_attack == 0 {return false; }
        if monster.is_dead() { return false; }

        // hurt the monster 
        monster.hurt(power);
        self.remaining_attack -= 1;
        return true     
    }

    fn restart_remaining_attack(&mut self) {
        self.remaining_attack = self.attack_per_turn
    }

    fn is_dead(&self) -> bool {
        self.health == 0
    }

    fn hurt(&mut self, attack_power: u16) {
        self.health = self.health.saturating_sub(attack_power)
    }
}


fn main() {
    const MAX_MONSTERS: u16 = 5;
    const PLAYER_ATTACK_POWER: u16 = 10;   

    // Générate the player
    let mut rng    = rand::rng(); 
    let mut player: Player = Player::new();
    let mut game_level: u16 = 1;
 
    // Game loop
    while !player.is_dead() {
        // Générate random monster
        let mut monsters = generate_monsters(&mut rng, MAX_MONSTERS, game_level);

        // level game loop 
        while !player.is_dead() && !monsters.iter().all(|monster| monster.is_dead()) {
            
            // attack the monsters
            for (i, monster) in monsters.iter_mut().enumerate() {
                // attack the monster n time by turn
                while player.remaining_attack > 0  && !monster.is_dead() {
                    println!("player hit monster #{}", i+1);
                    player.attack(monster, PLAYER_ATTACK_POWER);
                }
                println!("Monster #{} (Level. {}) stat : {}/{}", i+1, monster.stat.level, monster.stat.health, monster.stat.max_health);
            }
            
            // monsters riposte
            for (i, monster) in monsters.iter().enumerate() {
                if !monster.is_dead() {
                    println!("> The monster {} riposte", i+1);
                    player.hurt(monster.generate_damage(&mut rng));
                } 
            }

            // restart after one turn
            println!("Player stat : {}/{}", player.health, player.max_health); 
            player.restart_remaining_attack();
        
        }

        // Announce player current level
        if !player.is_dead() {
            game_level += 1;
            println!("+ Level {} Unlocked!", game_level)
        }

    }
    println!("Game over ! You have reached level {}", game_level)
}


#[cfg(test)]
mod tests {
    use super::*;

    fn create_monster() -> Monster {
        Monster {
            stat: MonsterStat { 
                level: 1,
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
    fn une_attaque_blesse_et_consomme_une_attaque() {
        let mut player: Player = Player::new();
        let mut monster = create_monster();
        // attack
       player.attack(&mut monster, 5);
       assert_eq!(monster.stat.health, 18);
       assert_eq!(player.remaining_attack, 2)
    }

    #[test]
    fn sans_attaque_restante_le_monstre_ne_perd_rien() {
        let mut player: Player = Player::new();
        let mut monster = create_monster();

        player.attack(&mut monster, 5);
        player.attack(&mut monster, 5);
        player.attack(&mut monster, 5);

        // plus d'attaque disponible pour la 4ème attaque
        assert!(!player.attack(&mut monster, 5));        
        // la vie du montre reste inchangé
        assert!(monster.stat.health == 14)
    }

    #[test]
    fn remise_a_zero_du_tour_redemarre_attaque_restante() {
        let mut player: Player = Player::new();
        let mut monster = create_monster();

        player.attack(&mut monster, 5);
        player.attack(&mut monster, 5);
        player.attack(&mut monster, 5);
        // attaque restant à 0 après les 3 attaques
        assert_eq!(player.remaining_attack, 0);
        // réinitialisation
        player.restart_remaining_attack();
        // on retrouve 3 attaques 
        assert_eq!(player.remaining_attack, 3);
    }

    #[test]
    fn attaque_sur_un_montre_mort() {
        let mut player: Player = Player::new();
        let mut monster = create_monster();
        // tuer le monstre
        monster.hurt(50);    
        // Ne peux plus l'attaquer donc false
        assert!(!player.attack(&mut monster, 5));   
        // il reste toujours 3 attaque
        assert!(player.remaining_attack == 3 )
    }

    #[test]
    fn riposte_du_monstre_en_vie() {
        let mut player: Player = Player::new();
        let mut monster = create_monster();
        let mut rng    = rand::rng();
        
        // 1 tour 
        player.attack(&mut monster, 5);
        player.attack(&mut monster, 5);
        player.attack(&mut monster, 5);

        player.hurt(monster.generate_damage(&mut rng));
        // minimum 2 dégat, donc doit avoir au moins 98/100
        assert!(player.health <= 98);   
        // maximum 8 dégat, donc le pire surtout pour un seul tour c'est 92
        assert!(player.health >= 92) 
    }

    #[test]
    fn riposte_du_monstre_qui_acheve_le_joueur() {
        let mut player: Player = Player::new();
        player.hurt(150);
        assert!(player.health == 0 )
    }

    #[test]
    fn les_stats_de_monstres_de_niveau_4_respecte_nos_regles() {
        let mut rng    = rand::rng();
        for _ in 1..1000 {
            // Générer un monstre de niveau 4
            let stat = MonsterStat::generate_stat(&mut rng, 4);
            assert!((25..=44).contains(&stat.health));
            assert!((4..=7).contains(&stat.attack_min));
            assert!((8..=12).contains(&stat.attack_max));
            assert!((2..=4).contains(&stat.defense));
        }
    }
}