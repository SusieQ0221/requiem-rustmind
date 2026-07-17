use crate::ai::LocalAiClient;
use crate::npc::Npc;
use crate::player::Player;
use crate::quest::{Quest, QuestState};
use crate::save;
use crate::util::{normalize_command, prompt, SimpleRng};
use crate::world::{Location, World};
use std::path::PathBuf;

pub struct Game {
    pub player: Player,
    pub quest: Quest,
    pub world: World,
    pub elder: Npc,
    pub ai_client: LocalAiClient,
    pub rng: SimpleRng,
    pub running: bool,
    pub save_path: PathBuf,
}

impl Game {
    pub fn new() -> Self {
        Self {
            player: Player::new("冒险者"),
            quest: Quest::lost_crystal(),
            world: World::new(),
            elder: Npc::elder(),
            ai_client: LocalAiClient::new(),
            rng: SimpleRng::seeded(),
            running: true,
            save_path: PathBuf::from("savegame.json"),
        }
    }

    pub fn bootstrap(&mut self) {
        if self.save_path.exists() {
            let answer = prompt("检测到 savegame.json，是否读取存档？(y/n) > ");
            if matches!(answer.trim().to_lowercase().as_str(), "y" | "yes" | "是") {
                if let Err(err) = self.load() {
                    println!("{err}");
                }
                return;
            }
        }

        let name = prompt("请输入角色名（直接回车使用“冒险者”）> ");
        if !name.trim().is_empty() {
            self.player = Player::new(name.trim());
        }
        println!("角色创建完成。你醒来时，村庄井台旁的蓝色光芒已经熄灭。");
        self.look();
    }

    pub fn run(&mut self) {
        while self.running {
            if !self.player.is_alive() {
                println!("你的生命值归零。长者将你带回村庄休养，生命恢复到 60。");
                self.player.health = 60;
                self.player.location = Location::Village;
            }

            let input = prompt("\n> ");
            if input.trim().is_empty() {
                continue;
            }
            self.handle_command(&input);
        }
    }

    fn handle_command(&mut self, input: &str) {
        let command = normalize_command(input);
        let mut parts = command.split_whitespace();
        let head = parts.next().unwrap_or("");
        let rest = input
            .split_once(char::is_whitespace)
            .map(|(_, rest)| rest.trim())
            .unwrap_or("");

        match head {
            "help" | "帮助" => self.print_help(),
            "status" | "状态" => println!("{}", self.player.status()),
            "look" | "查看" | "观察" => self.look(),
            "map" | "地图" => {
                println!("{}", World::map_text());
                println!("{}", self.world.exits(self.player.location));
            }
            "go" | "move" | "前往" | "移动" => self.move_to(rest),
            "talk" | "对话" | "聊天" => self.talk(rest),
            "quest" | "任务" => println!("{}", self.quest.description()),
            "inventory" | "bag" | "背包" => print!("{}", self.player.inventory.describe()),
            "use" | "使用" => self.use_item(rest),
            "drop" | "丢弃" | "删除" => self.drop_item(rest),
            "additem" | "添加物品" => self.add_item(rest),
            "explore" | "探索" => self.explore(),
            "train" | "训练" => self.train(rest),
            "save" | "保存" => {
                if let Err(err) = self.save() {
                    println!("{err}");
                }
            }
            "load" | "读取" => {
                if let Err(err) = self.load() {
                    println!("{err}");
                }
            }
            "ai" | "问" => self.talk(rest),
            "npc" => println!("{}", self.elder.describe()),
            "quit" | "exit" | "退出" => {
                println!("感谢游玩 RustMind Adventure。");
                self.running = false;
            }
            _ => println!("未知命令：{input}。输入 help 查看命令。"),
        }
    }

    fn print_help(&self) {
        println!(
            r#"可用命令：
  help / 帮助                 查看命令
  status / 状态               查看角色状态
  look / 查看                 查看当前位置
  map / 地图                  查看地图结构
  go forest / 前往 森林       移动到相邻地图
  talk 任务 / 对话 任务       与当前位置 NPC 对话
  quest / 任务                查看主线任务
  explore / 探索              探索当前地图，触发线索、宝箱或战斗
  inventory / 背包            查看背包
  use 小型治疗药水            使用物品
  drop 物品名                 删除背包物品
  additem 物品名              添加自定义物品
  train strength/int          训练力量或智力
  save / 保存                 保存到 savegame.json
  load / 读取                 读取 savegame.json
  quit / 退出                 退出游戏
"#
        );
    }

    fn look(&self) {
        println!("\n当前位置：{}", self.player.location.display_name());
        println!("{}", self.world.describe(self.player.location));
        println!("{}", self.world.exits(self.player.location));
        if self.elder.location == self.player.location {
            println!("这里的 NPC：{}", self.elder.name);
        }
    }

    fn move_to(&mut self, destination: &str) {
        let destination = destination.trim();
        if destination.is_empty() {
            println!("请指定目的地。例如：go forest 或 前往 森林");
            return;
        }

        let destination = match destination.to_lowercase().as_str() {
            "east" | "东" => match self.player.location {
                Location::Village => Some(Location::Forest),
                Location::Forest => Some(Location::Ruins),
                Location::Ruins => None,
            },
            "west" | "西" | "back" | "返回" => match self.player.location {
                Location::Village => None,
                Location::Forest => Some(Location::Village),
                Location::Ruins => Some(Location::Forest),
            },
            other => Location::from_str(other),
        };

        let Some(destination) = destination else {
            println!("未知目的地。{}", self.world.exits(self.player.location));
            return;
        };

        if World::can_move(self.player.location, destination) {
            self.player.location = destination;
            println!("你来到了{}。", destination.display_name());
            self.look();
        } else {
            println!(
                "无法从{}直接前往{}。{}",
                self.player.location.display_name(),
                destination.display_name(),
                self.world.exits(self.player.location)
            );
        }
    }

    fn talk(&mut self, text: &str) {
        let before = self.quest.state;
        let text = if text.trim().is_empty() {
            "你好"
        } else {
            text
        };
        let response = self
            .elder
            .respond(&self.player, &mut self.quest, text, &self.ai_client);
        println!("{response}");

        if before != QuestState::Completed && self.quest.state == QuestState::Completed {
            self.player.gain_exp(30);
            if self.player.inventory.has("失落水晶") {
                let _ = self.player.inventory.remove("失落水晶");
            }
        }
    }

    fn explore(&mut self) {
        match self.player.location {
            Location::Village => {
                println!("你在村庄打听消息。村民们说：长者知道失落水晶的来历。");
            }
            Location::Forest => self.explore_forest(),
            Location::Ruins => self.explore_ruins(),
        }
    }

    fn explore_forest(&mut self) {
        if self.quest.state == QuestState::InProgress && !self.quest.forest_clue_found {
            self.quest.forest_clue_found = true;
            self.world.forest_clue_found = true;
            self.world.ruins_opened = true;
            self.player.gain_exp(10);
            println!("你在树根旁发现一块蓝色石片，上面刻着通往遗迹的符号。");
            return;
        }

        match self.rng.range(4) {
            0 => {
                println!("你发现一株银叶草，制成了小型治疗药水。");
                self.player
                    .inventory
                    .add("小型治疗药水", "恢复 25 点生命值");
            }
            1 => {
                self.battle("森林狼", 22, 7);
            }
            2 => {
                println!("你找到一只旧木箱，里面有一枚古铜币。");
                self.player.inventory.add("古铜币", "带有遗迹纹路的旧钱币");
                self.player.gain_exp(5);
            }
            _ => println!("风吹过树林，没有特别的发现。"),
        }
    }

    fn explore_ruins(&mut self) {
        if self.quest.state != QuestState::InProgress {
            println!("你还不知道遗迹中要寻找什么。也许应该先回村庄问问长者。");
            return;
        }

        if !self.quest.forest_clue_found {
            println!("遗迹的入口像迷宫一样变化。你需要先在森林中找到线索。");
            return;
        }

        if !self.quest.crystal_found {
            println!("蓝色石片照亮石门，你进入遗迹核心。守护者从阴影中醒来。");
            if self.battle("遗迹守护者", 35, 12) {
                self.quest.crystal_found = true;
                self.player
                    .inventory
                    .add("失落水晶", "村庄守护水晶，散发蓝色光辉");
                self.player.gain_exp(20);
                println!("守护者退下，你找到了失落水晶。回村庄向长者复命吧。");
            } else {
                println!("你被迫撤出遗迹。恢复后可以再次挑战。");
            }
            return;
        }

        match self.rng.range(3) {
            0 => println!("你研究遗迹壁画，智力 +1。"),
            1 => {
                self.battle("石像碎片", 20, 6);
            }
            _ => println!("遗迹里只剩回声。水晶已经在你的背包中。"),
        }

        if self.rng.range(3) == 0 {
            self.player.intelligence += 1;
        }
    }

    fn battle(&mut self, enemy: &str, enemy_health: i32, enemy_attack: i32) -> bool {
        println!("战斗开始：{enemy} 出现了！");
        let mut enemy_hp = enemy_health;
        while enemy_hp > 0 && self.player.is_alive() {
            let player_hit = self.player.strength + 5 + self.rng.range(8) as i32;
            enemy_hp -= player_hit;
            println!(
                "你造成 {player_hit} 点伤害。{enemy} 剩余生命：{}",
                enemy_hp.max(0)
            );
            if enemy_hp <= 0 {
                break;
            }

            let enemy_hit = enemy_attack + self.rng.range(5) as i32;
            self.player.damage(enemy_hit);
            println!(
                "{enemy} 造成 {enemy_hit} 点伤害。你的生命：{}",
                self.player.health
            );
        }

        if self.player.is_alive() {
            println!("你战胜了 {enemy}。");
            self.player.gain_exp(8);
            true
        } else {
            println!("你被 {enemy} 击倒了。");
            false
        }
    }

    fn use_item(&mut self, item_name: &str) {
        if item_name.trim().is_empty() {
            println!("请指定物品名。例如：use 小型治疗药水");
            return;
        }

        if item_name.contains("治疗") || item_name.to_lowercase().contains("potion") {
            if self.player.inventory.remove(item_name).is_some()
                || self.player.inventory.remove("小型治疗药水").is_some()
            {
                self.player.heal(25);
                println!("你使用了治疗药水，生命恢复到 {}。", self.player.health);
            } else {
                println!("背包中没有这个治疗物品。");
            }
        } else {
            println!("这个物品暂时不能使用。");
        }
    }

    fn drop_item(&mut self, item_name: &str) {
        if item_name.trim().is_empty() {
            println!("请指定要删除的物品名。");
            return;
        }
        match self.player.inventory.remove(item_name) {
            Some(item) => println!("已删除物品：{}", item.name),
            None => println!("背包中没有找到该物品。"),
        }
    }

    fn add_item(&mut self, item_name: &str) {
        let name = item_name.trim();
        if name.is_empty() {
            println!("请指定要添加的物品名。");
            return;
        }
        self.player.inventory.add(name, "玩家自定义添加的物品");
        println!("已添加物品：{name}");
    }

    fn train(&mut self, target: &str) {
        let target = target.trim().to_lowercase();
        if target.contains("strength") || target.contains("力量") || target == "str" {
            self.player.strength += 1;
            println!("训练完成：力量 +1。");
        } else if target.contains("int") || target.contains("智力") {
            self.player.intelligence += 1;
            println!("训练完成：智力 +1。");
        } else {
            println!("请指定训练方向：train strength 或 train int。");
        }
    }

    fn save(&self) -> Result<(), String> {
        save::save_game(&self.save_path, &self.player, &self.quest, &self.world)?;
        println!("游戏已保存到 {}。", self.save_path.display());
        Ok(())
    }

    fn load(&mut self) -> Result<(), String> {
        let (player, quest, world) = save::load_game(&self.save_path)?;
        self.player = player;
        self.quest = quest;
        self.world = world;
        println!("游戏已读取。");
        self.look();
        Ok(())
    }
}
