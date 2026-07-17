mod ai;
mod game;
mod inventory;
mod npc;
mod player;
mod quest;
mod save;
mod util;
mod world;

use crate::game::Game;

fn main() {
    println!("==============================================");
    println!("        RustMind Adventure - 智能 NPC 冒险");
    println!("==============================================");
    println!("输入 help 查看命令。");

    let mut game = Game::new();
    game.bootstrap();
    game.run();
}
