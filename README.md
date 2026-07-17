# RustMind Adventure

RustMind Adventure 是一个基于 Rust 2021 Edition 的 AI NPC 文本冒险游戏课程作业。项目按需求规格说明书实现了玩家角色、地图探索、NPC 对话、任务、背包、随机事件、JSON 存档和 AI NPC 接口预留。

## 运行方式

进入项目目录后运行：

```powershell
cargo run
```

如果当前终端还没有刷新 Rust PATH，可以用完整路径：

```powershell
C:\Users\Administrator\.cargo\bin\cargo.exe run
```

也可以双击：

```text
运行游戏.bat
```

脚本会优先使用已安装的 LLVM-MinGW + `x86_64-pc-windows-gnullvm` 目标运行；如果没有检测到 LLVM-MinGW，才会尝试加载 Visual Studio C++ Build Tools。

## 游戏命令

- `help` / `帮助`：查看命令
- `status` / `状态`：查看角色状态
- `look` / `查看`：查看当前位置
- `map` / `地图`：查看地图结构
- `go forest` / `前往 森林`：移动到相邻地图
- `talk 任务` / `对话 任务`：与 NPC 对话并接受/推进任务
- `quest` / `任务`：查看主线任务
- `explore` / `探索`：探索当前位置，触发线索、宝箱或战斗
- `inventory` / `背包`：查看背包
- `use 小型治疗药水`：使用治疗物品
- `drop 物品名`：删除背包物品
- `additem 物品名`：添加自定义物品
- `train strength` / `train int`：训练力量或智力
- `save` / `保存`：保存到 `savegame.json`
- `load` / `读取`：读取 `savegame.json`
- `quit` / `退出`：退出游戏

## 主线流程

1. 在村庄与长者对话，接受“寻找失落的水晶”任务。
2. 前往森林并探索，找到蓝色石片线索。
3. 前往遗迹并探索，击败遗迹守护者，获得失落水晶。
4. 回到村庄与长者对话，完成任务。

## 模块结构

```text
src/
  main.rs       程序入口
  game.rs       游戏主循环和命令分发
  player.rs     玩家角色系统
  npc.rs        NPC 对话系统
  ai.rs         AI NPC 接口和本地规则实现
  world.rs      地图和地点系统
  quest.rs      任务系统
  inventory.rs  背包系统
  save.rs       JSON 存档系统
  util.rs       输入和简单随机数工具
```

## 已实现需求对应

- 玩家角色：姓名、生命值、智力、力量、经验值、当前位置、背包
- 地图系统：村庄、森林、遗迹，结构为 `Village <-> Forest <-> Ruins`
- NPC 系统：村庄长者，支持关键词触发和本地 AI 风格回复
- AI 扩展：`AiClient` trait 和 `build_prompt`，可替换为外部 API 客户端
- 任务系统：寻找失落的水晶，含未接受、进行中、已完成状态
- 背包系统：添加、删除、查看、使用物品
- 随机事件：森林和遗迹探索时触发物品、线索、战斗等事件
- 存档系统：保存/读取 JSON 格式 `savegame.json`

## 编译和测试

```powershell
cargo fmt
cargo check
cargo test
```

Windows 下也可以双击：

```text
运行测试.bat
```

本项目不依赖第三方 crate，方便在课程机房或离线环境编译。

## Windows 链接器说明

如果直接执行 `cargo run` 或 `cargo test` 报 `link.exe` 相关错误，说明当前 PowerShell 使用的是默认 MSVC 目标，但没有加载 MSVC C++ 链接环境，或者 PATH 中的 Git/Hermes `link.exe` 抢在 Visual Studio linker 前面。

解决方式：

- 推荐：双击 `运行游戏.bat` / `运行测试.bat`。本机已安装 LLVM-MinGW，脚本会自动走可用的 `x86_64-pc-windows-gnullvm` 目标。
- 手动运行：先把 LLVM-MinGW 的 `bin` 加入 PATH，然后执行 `cargo run --target x86_64-pc-windows-gnullvm`。
- 安装 Visual Studio 2022 Build Tools，并勾选 C++ Build Tools。
- 使用“x64 Native Tools Command Prompt for VS 2022”进入项目目录运行 `cargo run`。
