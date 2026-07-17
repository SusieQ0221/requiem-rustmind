use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub name: String,
    pub description: String,
}

impl Item {
    pub fn new(name: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
        }
    }
}

impl fmt::Display for Item {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} - {}", self.name, self.description)
    }
}

#[derive(Debug, Clone)]
pub struct Inventory {
    pub items: Vec<Item>,
}

impl Inventory {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn with_starter_items() -> Self {
        let mut inventory = Self::new();
        inventory.add("小型治疗药水", "恢复 25 点生命值");
        inventory
    }

    pub fn add(&mut self, name: impl Into<String>, description: impl Into<String>) {
        self.items.push(Item::new(name, description));
    }

    pub fn remove(&mut self, name: &str) -> Option<Item> {
        let lower = name.trim().to_lowercase();
        let index = self.items.iter().position(|item| {
            item.name.to_lowercase() == lower || item.name.contains(name.trim())
        })?;
        Some(self.items.remove(index))
    }

    pub fn has(&self, name: &str) -> bool {
        let lower = name.trim().to_lowercase();
        self.items
            .iter()
            .any(|item| item.name.to_lowercase() == lower || item.name.contains(name.trim()))
    }

    pub fn describe(&self) -> String {
        if self.items.is_empty() {
            return "背包为空。".to_string();
        }

        let mut output = String::from("背包物品：\n");
        for (index, item) in self.items.iter().enumerate() {
            output.push_str(&format!("  {}. {}\n", index + 1, item));
        }
        output
    }
}
