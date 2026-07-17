use crate::inventory::Inventory;
use crate::world::Location;

#[derive(Debug, Clone)]
pub struct Player {
    pub name: String,
    pub health: i32,
    pub intelligence: i32,
    pub strength: i32,
    pub experience: u32,
    pub location: Location,
    pub inventory: Inventory,
}

impl Player {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            health: 100,
            intelligence: 10,
            strength: 10,
            experience: 0,
            location: Location::Village,
            inventory: Inventory::with_starter_items(),
        }
    }

    pub fn status(&self) -> String {
        format!(
            "角色：{}\n生命值：{}\n智力：{}\n力量：{}\n经验值：{}\n当前位置：{}",
            self.name,
            self.health,
            self.intelligence,
            self.strength,
            self.experience,
            self.location.display_name()
        )
    }

    pub fn gain_exp(&mut self, amount: u32) {
        self.experience += amount;
        if self.experience >= 30 {
            self.experience -= 30;
            self.strength += 1;
            self.intelligence += 1;
            self.health = (self.health + 10).min(120);
            println!("你积累经验并成长了：力量 +1，智力 +1，生命恢复 10。");
        }
    }

    pub fn heal(&mut self, amount: i32) {
        self.health = (self.health + amount).min(120);
    }

    pub fn damage(&mut self, amount: i32) {
        self.health = (self.health - amount).max(0);
    }

    pub fn is_alive(&self) -> bool {
        self.health > 0
    }
}
