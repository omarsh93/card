use crate::config::Language;

pub struct L {
    pub lang: Language,
}

impl L {
    pub fn new(lang: Language) -> Self {
        L { lang }
    }

    pub fn game_started(&self) -> &str {
        match self.lang {
            Language::English => "Game started!",
            Language::Japanese => "ゲーム開始！",
        }
    }

    pub fn turn_drew(&self, turn: u16, card: &str) -> String {
        match self.lang {
            Language::English => format!("Turn {}: Drew {}", turn, card),
            Language::Japanese => format!("ターン{}: {}を引いた", turn, card),
        }
    }

    pub fn player_turn(&self, player: usize, mana: u8, max_mana: u8) -> String {
        match self.lang {
            Language::English => {
                format!("Player {}'s turn (Mana: {}/{})", player, mana, max_mana)
            }
            Language::Japanese => {
                format!("プレイヤー{}のターン (マナ: {}/{})", player, mana, max_mana)
            }
        }
    }

    pub fn played_minion(&self, name: &str, attack: u8, health: u8) -> String {
        match self.lang {
            Language::English => format!("Played {} ({}/{})", name, attack, health),
            Language::Japanese => format!("{}をプレイ ({}/{})", name, attack, health),
        }
    }

    pub fn cast_spell(&self, name: &str, damage: u8) -> String {
        match self.lang {
            Language::English => format!("Cast {} for {} damage!", name, damage),
            Language::Japanese => format!("{}を唱えた！ {}ダメージ！", name, damage),
        }
    }

    pub fn attacked(&self, name: &str, damage: u8) -> String {
        match self.lang {
            Language::English => format!("{} attacks for {} damage!", name, damage),
            Language::Japanese => format!("{}が攻撃！ {}ダメージ！", name, damage),
        }
    }

    pub fn deals_damage(&self, name: &str, damage: u8) -> String {
        match self.lang {
            Language::English => format!("{} deals {} damage!", name, damage),
            Language::Japanese => format!("{}が{}ダメージ！", name, damage),
        }
    }

    pub fn player_wins(&self, player: usize) -> String {
        match self.lang {
            Language::English => format!("Player {} wins!", player),
            Language::Japanese => format!("プレイヤー{}の勝利！", player),
        }
    }

    pub fn err_not_enough_mana(&self) -> &str {
        match self.lang {
            Language::English => "Not enough mana",
            Language::Japanese => "マナ不足",
        }
    }

    pub fn err_game_over(&self) -> &str {
        match self.lang {
            Language::English => "Game is over",
            Language::Japanese => "ゲーム終了",
        }
    }

    pub fn err_invalid_hand(&self) -> &str {
        match self.lang {
            Language::English => "Invalid hand index",
            Language::Japanese => "無効な手札",
        }
    }

    pub fn err_invalid_board(&self) -> &str {
        match self.lang {
            Language::English => "Invalid board index",
            Language::Japanese => "無効な配置",
        }
    }

    pub fn err_cannot_attack(&self) -> &str {
        match self.lang {
            Language::English => "Minion cannot attack yet",
            Language::Japanese => "ミニオンはまだ攻撃できない",
        }
    }

    pub fn cant_play_prefix(&self) -> &str {
        match self.lang {
            Language::English => "Can't play: ",
            Language::Japanese => "プレイ不可: ",
        }
    }

    pub fn cant_attack_prefix(&self) -> &str {
        match self.lang {
            Language::English => "Can't attack: ",
            Language::Japanese => "攻撃不可: ",
        }
    }

    pub fn hp(&self) -> &str {
        match self.lang {
            Language::English => "HP:",
            Language::Japanese => "HP:",
        }
    }

    pub fn mana(&self) -> &str {
        match self.lang {
            Language::English => "Mana:",
            Language::Japanese => "マナ:",
        }
    }

    pub fn hand(&self) -> &str {
        match self.lang {
            Language::English => "Hand:",
            Language::Japanese => "手札:",
        }
    }

    pub fn board(&self) -> &str {
        match self.lang {
            Language::English => "Board:",
            Language::Japanese => "盤面:",
        }
    }

    pub fn cards(&self) -> &str {
        match self.lang {
            Language::English => "cards",
            Language::Japanese => "枚",
        }
    }

    pub fn minions(&self) -> &str {
        match self.lang {
            Language::English => "minions",
            Language::Japanese => "体",
        }
    }

    pub fn battlefield(&self) -> &str {
        match self.lang {
            Language::English => " BATTLEFIELD ",
            Language::Japanese => " 戦場 ",
        }
    }

    pub fn log_label(&self) -> &str {
        match self.lang {
            Language::English => " Log ",
            Language::Japanese => " ログ ",
        }
    }

    pub fn player_label(&self, idx: usize) -> String {
        match self.lang {
            Language::English => format!("Player {}", idx),
            Language::Japanese => format!("プレイヤー{}", idx),
        }
    }

    pub fn quit_restart(&self) -> &str {
        match self.lang {
            Language::English => "Press 'q' to quit, 'r' to restart",
            Language::Japanese => "終了は 'q'、再開は 'r'",
        }
    }

    pub fn player_wins_title(&self, player: usize) -> String {
        match self.lang {
            Language::English => format!("  PLAYER {} WINS!", player),
            Language::Japanese => format!("  プレイヤー{}の勝利！", player),
        }
    }

    pub fn controls_line1(&self) -> &str {
        match self.lang {
            Language::English => "[1-9] Play hand card  [a,b,c..] Attack  [Tab] End turn  [q] Quit",
            Language::Japanese => "[1-9] カードをプレイ  [a,b,c..] 攻撃  [Tab] ターン終了  [q] 終了",
        }
    }

    pub fn controls_line2(&self) -> &str {
        match self.lang {
            Language::English => " Green border = can attack/afford",
            Language::Japanese => " 緑枠 = 攻撃可能/プレイ可能",
        }
    }

    pub fn empty_board(&self) -> &str {
        match self.lang {
            Language::English => "(empty)",
            Language::Japanese => "(なし)",
        }
    }

    pub fn empty_board_you(&self) -> &str {
        match self.lang {
            Language::English => "(empty - play minions with number keys)",
            Language::Japanese => "(なし - 数字キーでミニオンをプレイ)",
        }
    }

    pub fn no_cards(&self) -> &str {
        match self.lang {
            Language::English => "(no cards in hand)",
            Language::Japanese => "(手札なし)",
        }
    }

    pub fn mana_suffix(&self) -> &str {
        match self.lang {
            Language::English => " mana",
            Language::Japanese => " マナ",
        }
    }

    pub fn dmg_suffix(&self) -> &str {
        match self.lang {
            Language::English => "dmg",
            Language::Japanese => "ダメ",
        }
    }

    pub fn turn_header(&self, turn: u16, player: usize) -> String {
        match self.lang {
            Language::English => format!("Turn {} - Player {}'s turn", turn, player),
            Language::Japanese => format!("ターン{} - プレイヤー{}のターン", turn, player),
        }
    }
}
