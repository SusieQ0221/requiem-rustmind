use crate::ai::{build_prompt, AiClient};
use crate::player::Player;
use crate::quest::{Quest, QuestState};
use crate::world::Location;

#[derive(Debug, Clone)]
pub struct Npc {
    pub name: String,
    pub personality: String,
    pub location: Location,
    pub knowledge: String,
}

impl Npc {
    pub fn elder() -> Self {
        Self {
            name: "长者".to_string(),
            personality: "睿智、谨慎、关心村庄".to_string(),
            location: Location::Village,
            knowledge: "了解森林传说、失落水晶和古代遗迹".to_string(),
        }
    }

    pub fn describe(&self) -> String {
        format!(
            "{}：性格 {}。位置：{}。知识：{}。",
            self.name,
            self.personality,
            self.location.display_name(),
            self.knowledge
        )
    }

    pub fn respond(
        &self,
        player: &Player,
        quest: &mut Quest,
        user_input: &str,
        ai_client: &dyn AiClient,
    ) -> String {
        if player.location != self.location {
            return format!("{}不在这里。", self.name);
        }

        let lower = user_input.trim().to_lowercase();
        if lower.is_empty() || lower == "hello" || user_input.contains("你好") {
            return "长者：欢迎回来，年轻的冒险者。你可以问我森林、遗迹、水晶或任务。".to_string();
        }

        if user_input.contains("任务")
            || user_input.contains("帮助")
            || user_input.contains("水晶")
            || lower.contains("quest")
        {
            return match quest.state {
                QuestState::NotStarted => {
                    quest.start();
                    "长者：村庄守护水晶失落了。请穿过森林，在古代遗迹中找回它。我会等待你的消息。"
                        .to_string()
                }
                QuestState::InProgress if quest.crystal_found => {
                    if quest.complete() {
                        "长者：你带回了水晶！村庄会记住你的名字。任务完成，获得 30 点经验。"
                            .to_string()
                    } else {
                        "长者：水晶就在你手中，靠近井台，让它重新点亮村庄。".to_string()
                    }
                }
                QuestState::InProgress => {
                    "长者：沿着森林深处的蓝色石片前进，它会指向遗迹的入口。".to_string()
                }
                QuestState::Completed => {
                    "长者：水晶已经回到村庄。愿你的下一段旅程同样清醒而勇敢。".to_string()
                }
            };
        }

        if user_input.contains("森林") || lower.contains("forest") {
            return "长者：森林里有野兽，也有帮助你的草药。认真探索，你会找到通往遗迹的线索。"
                .to_string();
        }

        if user_input.contains("遗迹") || lower.contains("ruins") {
            return "长者：遗迹的石门由古代符号守护。没有线索的人很难找到真正的入口。".to_string();
        }

        let prompt = build_prompt(self, player, quest, user_input);
        ai_client.reply(&prompt)
    }
}
