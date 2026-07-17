use crate::npc::Npc;
use crate::player::Player;
use crate::quest::Quest;

#[derive(Debug, Clone)]
pub struct AiPrompt {
    pub npc_name: String,
    pub prompt: String,
}

pub trait AiClient {
    fn reply(&self, prompt: &AiPrompt) -> String;
}

#[derive(Debug, Clone)]
pub struct LocalAiClient;

impl LocalAiClient {
    pub fn new() -> Self {
        Self
    }
}

impl AiClient for LocalAiClient {
    fn reply(&self, prompt: &AiPrompt) -> String {
        let lower = prompt.prompt.to_lowercase();
        if lower.contains("crystal") || prompt.prompt.contains("水晶") {
            "我能感到水晶仍在遗迹深处发光。先去森林寻找刻有蓝色纹路的石片吧。".to_string()
        } else if lower.contains("forest") || prompt.prompt.contains("森林") {
            "森林会考验你的判断。记住，听见风声突然停下时，不要急着拔剑，先观察地面。".to_string()
        } else if lower.contains("ruins") || prompt.prompt.contains("遗迹") {
            "遗迹的门只回应带着线索的人。没有森林的石片，你只会在碎墙间迷路。".to_string()
        } else {
            format!(
                "{}沉思片刻后说：真正的冒险不是挥剑，而是在未知面前仍能保持清醒。",
                prompt.npc_name
            )
        }
    }
}

pub fn build_prompt(npc: &Npc, player: &Player, quest: &Quest, user_input: &str) -> AiPrompt {
    let prompt = format!(
        "You are {npc_name}, personality: {personality}. \
         Player: {player_name}, location: {location}, quest: {quest_name}/{quest_state}. \
         Player says: {user_input}. Reply in Chinese as an RPG NPC.",
        npc_name = npc.name,
        personality = npc.personality,
        player_name = player.name,
        location = player.location.display_name(),
        quest_name = quest.name,
        quest_state = quest.state.display_name(),
    );
    AiPrompt {
        npc_name: npc.name.clone(),
        prompt,
    }
}
