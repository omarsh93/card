use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq)]
pub enum Language {
    English,
    Japanese,
}

pub struct Config {
    pub language: Language,
}

impl Config {
    fn config_path() -> PathBuf {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        let mut p = PathBuf::from(home);
        p.push(".config");
        p.push("card");
        p.push("config.txt");
        p
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        let mut language = Language::English;

        if let Ok(content) = fs::read_to_string(&path) {
            for line in content.lines() {
                let line = line.trim();
                if let Some(value) = line.strip_prefix("language=") {
                    language = match value.trim() {
                        "ja" => Language::Japanese,
                        _ => Language::English,
                    };
                }
            }
        }

        Config { language }
    }
}
