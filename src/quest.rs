use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestState {
    NotStarted,
    InProgress,
    Completed,
}

impl QuestState {
    pub fn as_str(self) -> &'static str {
        match self {
            QuestState::NotStarted => "NotStarted",
            QuestState::InProgress => "InProgress",
            QuestState::Completed => "Completed",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            QuestState::NotStarted => "未接受",
            QuestState::InProgress => "进行中",
            QuestState::Completed => "已完成",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value {
            "InProgress" | "进行中" => QuestState::InProgress,
            "Completed" | "已完成" => QuestState::Completed,
            _ => QuestState::NotStarted,
        }
    }
}

impl fmt::Display for QuestState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

#[derive(Debug, Clone)]
pub struct Quest {
    pub name: String,
    pub state: QuestState,
    pub forest_clue_found: bool,
    pub crystal_found: bool,
}

impl Quest {
    pub fn lost_crystal() -> Self {
        Self {
            name: "寻找失落的水晶".to_string(),
            state: QuestState::NotStarted,
            forest_clue_found: false,
            crystal_found: false,
        }
    }

    pub fn start(&mut self) -> bool {
        if self.state == QuestState::NotStarted {
            self.state = QuestState::InProgress;
            true
        } else {
            false
        }
    }

    pub fn complete(&mut self) -> bool {
        if self.state == QuestState::InProgress && self.crystal_found {
            self.state = QuestState::Completed;
            true
        } else {
            false
        }
    }

    pub fn description(&self) -> String {
        match self.state {
            QuestState::NotStarted => {
                "主线任务：寻找失落的水晶。\n状态：未接受。提示：去村庄和长者交谈。".to_string()
            }
            QuestState::InProgress => {
                let mut text = String::from("主线任务：寻找失落的水晶。\n状态：进行中。\n");
                if !self.forest_clue_found {
                    text.push_str("下一步：前往森林探索线索。");
                } else if !self.crystal_found {
                    text.push_str("下一步：根据森林线索进入遗迹寻找水晶。");
                } else {
                    text.push_str("下一步：带着水晶回村庄向长者复命。");
                }
                text
            }
            QuestState::Completed => {
                "主线任务：寻找失落的水晶。\n状态：已完成。村庄重新获得了守护光辉。".to_string()
            }
        }
    }
}
