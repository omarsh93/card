mod config;
mod game;
mod i18n;
mod ui;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::ExecutableCommand;
use game::{ActionStatus, Game, PlayerType};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io::stdout;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cfg = config::Config::load();
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(stdout());
    let mut terminal = Terminal::new(backend)?;

    let mut game = Game::new(cfg.language);
    game.start_turn();

    loop {
        terminal.draw(|frame| {
            ui::render_game(frame, &game);
        })?;

        if game.players[game.current_player].player_type == PlayerType::Computer
            && !game.phase.is_game_over()
        {
            game.do_computer_turn();
            continue;
        }

        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => break,
                KeyCode::Char('r') if game.phase.is_game_over() => {
                    game = Game::new(game.language);
                    game.start_turn();
                }
                KeyCode::Tab => {
                    game.end_turn();
                }
                _ => handle_keypress(&mut game, key.code),
            }
        }
    }

    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;
    Ok(())
}

fn handle_keypress(game: &mut Game, code: KeyCode) {
    if game.phase.is_game_over() {
        return;
    }

    let l = game.l();

    match code {
        KeyCode::Char(c) if c.is_ascii_digit() => {
            let n = c.to_digit(10).unwrap() as usize;
            let hand_len = game.players[game.current_player].hand.len();
            if n >= 1 && n <= hand_len {
                let result = game.play_card(n - 1);
                match result {
                    ActionStatus::Success(msg) => {
                        game.log.push(msg);
                    }
                    ActionStatus::Failure(msg) => {
                        game.log.push(format!("{}{}", l.cant_play_prefix(), msg));
                    }
                }
            }
        }
        KeyCode::Char('a')
        | KeyCode::Char('s')
        | KeyCode::Char('d')
        | KeyCode::Char('f')
        | KeyCode::Char('g')
        | KeyCode::Char('h')
        | KeyCode::Char('j')
        | KeyCode::Char('k') => {
            let board_idx = match code {
                KeyCode::Char('a') => 0,
                KeyCode::Char('s') => 1,
                KeyCode::Char('d') => 2,
                KeyCode::Char('f') => 3,
                KeyCode::Char('g') => 4,
                KeyCode::Char('h') => 5,
                KeyCode::Char('j') => 6,
                KeyCode::Char('k') => 7,
                _ => unreachable!(),
            };

            let p = &game.players[game.current_player];
            if board_idx < p.board.len() {
                let result = game.attack_with_minion(board_idx);
                match result {
                    ActionStatus::Success(msg) => {
                        game.log.push(msg);
                    }
                    ActionStatus::Failure(msg) => {
                        game.log.push(format!("{}{}", l.cant_attack_prefix(), msg));
                    }
                }
            }
        }
        _ => {}
    }
}
