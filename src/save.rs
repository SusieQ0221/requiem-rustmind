use crate::inventory::Inventory;
use crate::player::Player;
use crate::quest::{Quest, QuestState};
use crate::world::{Location, World};
use std::fs;
use std::path::Path;

const SAVE_VERSION: u32 = 1;

pub fn save_game(path: &Path, player: &Player, quest: &Quest, world: &World) -> Result<(), String> {
    let json = to_json(player, quest, world);
    fs::write(path, json).map_err(|err| format!("写入存档失败：{err}"))
}

pub fn load_game(path: &Path) -> Result<(Player, Quest, World), String> {
    let json = fs::read_to_string(path).map_err(|err| format!("读取存档失败：{err}"))?;
    from_json(&json)
}

pub fn to_json(player: &Player, quest: &Quest, world: &World) -> String {
    let items_json = player
        .inventory
        .items
        .iter()
        .map(|item| {
            format!(
                "{{\"name\":\"{}\",\"description\":\"{}\"}}",
                escape_json(&item.name),
                escape_json(&item.description)
            )
        })
        .collect::<Vec<_>>()
        .join(",");

    format!(
        concat!(
            "{{\n",
            "  \"version\": {version},\n",
            "  \"player\": {{\n",
            "    \"name\": \"{name}\",\n",
            "    \"health\": {health},\n",
            "    \"intelligence\": {intelligence},\n",
            "    \"strength\": {strength},\n",
            "    \"experience\": {experience},\n",
            "    \"location\": \"{location}\",\n",
            "    \"inventory\": [{items}]\n",
            "  }},\n",
            "  \"quest\": {{\n",
            "    \"name\": \"{quest_name}\",\n",
            "    \"state\": \"{quest_state}\",\n",
            "    \"forest_clue_found\": {quest_clue},\n",
            "    \"crystal_found\": {crystal_found}\n",
            "  }},\n",
            "  \"world\": {{\n",
            "    \"forest_clue_found\": {world_clue},\n",
            "    \"ruins_opened\": {ruins_opened}\n",
            "  }}\n",
            "}}\n"
        ),
        version = SAVE_VERSION,
        name = escape_json(&player.name),
        health = player.health,
        intelligence = player.intelligence,
        strength = player.strength,
        experience = player.experience,
        location = player.location.as_str(),
        items = items_json,
        quest_name = escape_json(&quest.name),
        quest_state = quest.state.as_str(),
        quest_clue = quest.forest_clue_found,
        crystal_found = quest.crystal_found,
        world_clue = world.forest_clue_found,
        ruins_opened = world.ruins_opened,
    )
}

pub fn from_json(json: &str) -> Result<(Player, Quest, World), String> {
    let name = extract_string(json, "\"name\"").unwrap_or_else(|| "冒险者".to_string());
    let mut player = Player::new(name);
    player.health = extract_i32(json, "\"health\"").unwrap_or(100);
    player.intelligence = extract_i32(json, "\"intelligence\"").unwrap_or(10);
    player.strength = extract_i32(json, "\"strength\"").unwrap_or(10);
    player.experience = extract_u32(json, "\"experience\"").unwrap_or(0);
    player.location = extract_string(json, "\"location\"")
        .and_then(|value| Location::from_str(&value))
        .unwrap_or(Location::Village);
    player.inventory = extract_inventory(json);

    let mut quest = Quest::lost_crystal();
    quest.state = extract_string(json, "\"state\"")
        .map(|value| QuestState::from_str(&value))
        .unwrap_or(QuestState::NotStarted);
    quest.forest_clue_found = extract_bool(json, "\"forest_clue_found\"").unwrap_or(false);
    quest.crystal_found = extract_bool(json, "\"crystal_found\"").unwrap_or(false);

    let mut world = World::new();
    world.forest_clue_found = quest.forest_clue_found;
    world.ruins_opened = extract_bool(json, "\"ruins_opened\"").unwrap_or(false);

    Ok((player, quest, world))
}

fn extract_inventory(json: &str) -> Inventory {
    let mut inventory = Inventory::new();
    let Some(start_key) = json.find("\"inventory\"") else {
        return inventory;
    };
    let after_key = &json[start_key..];
    let Some(array_start) = after_key.find('[') else {
        return inventory;
    };
    let array = &after_key[array_start + 1..];
    let Some(array_end) = array.find(']') else {
        return inventory;
    };
    let array = &array[..array_end];

    for raw_item in array.split("},{") {
        let item = raw_item
            .trim()
            .trim_start_matches('{')
            .trim_end_matches('}');
        if item.is_empty() {
            continue;
        }
        let name = extract_string(item, "\"name\"").unwrap_or_default();
        let description = extract_string(item, "\"description\"").unwrap_or_default();
        if !name.is_empty() {
            inventory.add(name, description);
        }
    }
    inventory
}

fn extract_string(json: &str, key: &str) -> Option<String> {
    let start = json.find(key)?;
    let after_key = &json[start + key.len()..];
    let colon = after_key.find(':')?;
    let after_colon = after_key[colon + 1..].trim_start();
    let value_start = after_colon.find('"')?;
    let chars = after_colon[value_start + 1..].chars();
    let mut result = String::new();
    let mut escaping = false;
    for ch in chars {
        if escaping {
            match ch {
                '"' => result.push('"'),
                '\\' => result.push('\\'),
                'n' => result.push('\n'),
                'r' => result.push('\r'),
                't' => result.push('\t'),
                other => result.push(other),
            }
            escaping = false;
        } else if ch == '\\' {
            escaping = true;
        } else if ch == '"' {
            return Some(result);
        } else {
            result.push(ch);
        }
    }
    None
}

fn extract_i32(json: &str, key: &str) -> Option<i32> {
    extract_number(json, key)?.parse().ok()
}

fn extract_u32(json: &str, key: &str) -> Option<u32> {
    extract_number(json, key)?.parse().ok()
}

fn extract_number(json: &str, key: &str) -> Option<String> {
    let start = json.find(key)?;
    let after_key = &json[start + key.len()..];
    let colon = after_key.find(':')?;
    let after_colon = after_key[colon + 1..].trim_start();
    let mut value = String::new();
    for ch in after_colon.chars() {
        if ch.is_ascii_digit() || ch == '-' {
            value.push(ch);
        } else if !value.is_empty() {
            break;
        }
    }
    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

fn extract_bool(json: &str, key: &str) -> Option<bool> {
    let start = json.find(key)?;
    let after_key = &json[start + key.len()..];
    let colon = after_key.find(':')?;
    let value = after_key[colon + 1..].trim_start();
    if value.starts_with("true") {
        Some(true)
    } else if value.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

fn escape_json(value: &str) -> String {
    value
        .chars()
        .flat_map(|ch| match ch {
            '"' => "\\\"".chars().collect::<Vec<_>>(),
            '\\' => "\\\\".chars().collect::<Vec<_>>(),
            '\n' => "\\n".chars().collect::<Vec<_>>(),
            '\r' => "\\r".chars().collect::<Vec<_>>(),
            '\t' => "\\t".chars().collect::<Vec<_>>(),
            other => vec![other],
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_round_trip_keeps_core_state() {
        let mut player = Player::new("测试者");
        player.health = 88;
        player.intelligence = 13;
        player.strength = 15;
        player.experience = 7;
        player.location = Location::Forest;
        player.inventory.add("失落水晶", "蓝色光辉");

        let mut quest = Quest::lost_crystal();
        quest.state = QuestState::InProgress;
        quest.forest_clue_found = true;
        quest.crystal_found = true;

        let mut world = World::new();
        world.forest_clue_found = true;
        world.ruins_opened = true;

        let json = to_json(&player, &quest, &world);
        let (loaded_player, loaded_quest, loaded_world) = from_json(&json).unwrap();

        assert_eq!(loaded_player.name, "测试者");
        assert_eq!(loaded_player.health, 88);
        assert_eq!(loaded_player.location, Location::Forest);
        assert!(loaded_player.inventory.has("失落水晶"));
        assert_eq!(loaded_quest.state, QuestState::InProgress);
        assert!(loaded_quest.forest_clue_found);
        assert!(loaded_quest.crystal_found);
        assert!(loaded_world.ruins_opened);
    }
}
