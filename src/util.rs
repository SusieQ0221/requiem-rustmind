use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn prompt(message: &str) -> String {
    print!("{}", message);
    if let Err(err) = io::stdout().flush() {
        eprintln!("输出刷新失败：{err}");
    }

    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(_) => input.trim().to_string(),
        Err(err) => {
            eprintln!("读取输入失败：{err}");
            String::new()
        }
    }
}

pub fn normalize_command(input: &str) -> String {
    input.trim().to_lowercase()
}

#[derive(Debug, Clone)]
pub struct SimpleRng {
    state: u64,
}

impl SimpleRng {
    pub fn seeded() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos() as u64)
            .unwrap_or(0x2026_0717);
        Self {
            state: seed ^ 0x9E37_79B9_7F4A_7C15,
        }
    }

    pub fn next_u32(&mut self) -> u32 {
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.state >> 32) as u32
    }

    pub fn range(&mut self, upper: u32) -> u32 {
        if upper == 0 {
            0
        } else {
            self.next_u32() % upper
        }
    }
}
