use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Location {
    Village,
    Forest,
    Ruins,
}

impl Location {
    pub fn as_str(self) -> &'static str {
        match self {
            Location::Village => "Village",
            Location::Forest => "Forest",
            Location::Ruins => "Ruins",
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Location::Village => "村庄",
            Location::Forest => "森林",
            Location::Ruins => "遗迹",
        }
    }

    pub fn from_str(value: &str) -> Option<Self> {
        match value.trim().to_lowercase().as_str() {
            "village" | "村庄" | "cun" | "home" => Some(Location::Village),
            "forest" | "森林" | "senlin" => Some(Location::Forest),
            "ruins" | "ruin" | "遗迹" | "yiji" => Some(Location::Ruins),
            _ => None,
        }
    }
}

impl fmt::Display for Location {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.display_name())
    }
}

#[derive(Debug, Clone)]
pub struct World {
    pub forest_clue_found: bool,
    pub ruins_opened: bool,
}

impl World {
    pub fn new() -> Self {
        Self {
            forest_clue_found: false,
            ruins_opened: false,
        }
    }

    pub fn describe(&self, location: Location) -> &'static str {
        match location {
            Location::Village => {
                "村庄是旅程的起点。石井旁站着年迈的长者，村民们低声谈论森林深处的异光。"
            }
            Location::Forest => {
                "森林潮湿而安静，树根像旧文字一样盘绕。这里可能遇到宝箱、草药，也可能遇到野兽。"
            }
            Location::Ruins => {
                "古老遗迹的石门半掩着，墙面刻着失落水晶的符号。空气里有轻微的蓝色微光。"
            }
        }
    }

    pub fn exits(&self, location: Location) -> &'static str {
        match location {
            Location::Village => "可前往：森林",
            Location::Forest => "可前往：村庄、遗迹",
            Location::Ruins => "可前往：森林",
        }
    }

    pub fn can_move(from: Location, to: Location) -> bool {
        matches!(
            (from, to),
            (Location::Village, Location::Forest)
                | (Location::Forest, Location::Village)
                | (Location::Forest, Location::Ruins)
                | (Location::Ruins, Location::Forest)
        )
    }

    pub fn map_text() -> &'static str {
        "地图结构：村庄 Village <-> 森林 Forest <-> 遗迹 Ruins"
    }
}
