use rand::{RngExt, rngs::ThreadRng};

#[derive(Debug)]
struct MonsterStat{
    life: u16,
    attack_min: u16,
    attack_max: u16,
    defense: u16
}
impl MonsterStat {
    fn generate_stat(rng: &mut ThreadRng) -> Self {
        MonsterStat {
            life: rng.random_range(10..30),
            attack_min: rng.random_range(1..5),
            attack_max: rng.random_range(5..10),
            defense: rng.random_range(1..10)
        }     
    }
}

#[derive(Debug)]
struct Monster {
    // monster_type: String, // TODO: peu être utile 
    stat: MonsterStat
}

impl Monster {
    fn new(rng: &mut ThreadRng) -> Self{
        Monster {stat: MonsterStat::generate_stat(rng)}
    }
}


fn main() {
    const MAX_MONSTERS: u16 = 5;
    let mut rng    = rand::rng();    

    // Générate random monster
    let mut monsters: Vec<Monster> = Vec::new();
    let total_to_generate: u16 = rng.random_range(1..=MAX_MONSTERS);
    for _i in 1..=total_to_generate {
        monsters.push(Monster::new(&mut rng));
    }
    
    // show monster with his stats 
    println!("{:#?}", monsters)

}
