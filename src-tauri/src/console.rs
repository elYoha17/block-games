use crate::game::{Difficulty, GameId};
use crate::input::Key;

mod dialog;
mod session;
mod state;

pub use dialog::{Choice, Dialog, DialogKind, ExitAction};
pub use session::{RecordStatus, Session};
pub use state::{ConsoleEffect, ConsoleState, WindowState};

const GAME_ORDER: [GameId; 3] = [GameId::Snake, GameId::Tank, GameId::Blockfall];
const INSTALLED_GAMES: &[GameId] = &[GameId::Snake];
const DIFFICULTIES: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catalog {
    games: Vec<GameId>,
}

impl Catalog {
    pub fn installed() -> Self {
        Self::from_available(INSTALLED_GAMES)
    }

    fn from_available(available: &[GameId]) -> Self {
        Self {
            games: GAME_ORDER
                .into_iter()
                .filter(|game| available.contains(game))
                .collect(),
        }
    }

    pub fn games(&self) -> &[GameId] {
        &self.games
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum NavigationView {
    #[default]
    Menu,
    Difficulty {
        selected: Difficulty,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavigationEffect {
    None,
    Start {
        game: GameId,
        difficulty: Difficulty,
    },
    RequestExit,
}

#[derive(Debug, Clone)]
pub struct Navigation {
    catalog: Catalog,
    selected_index: Option<usize>,
    view: NavigationView,
}

impl Default for Navigation {
    fn default() -> Self {
        Self::new(Catalog::installed())
    }
}

impl Navigation {
    fn new(catalog: Catalog) -> Self {
        let selected_index = (!catalog.games.is_empty()).then_some(0);
        Self {
            catalog,
            selected_index,
            view: NavigationView::Menu,
        }
    }

    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    pub fn selected_game(&self) -> Option<GameId> {
        self.selected_index
            .and_then(|index| self.catalog.games.get(index).copied())
    }

    pub fn view(&self) -> NavigationView {
        self.view
    }

    pub fn return_to_menu(&mut self) {
        self.view = NavigationView::Menu;
    }

    pub fn handle_key(&mut self, key: Key) -> NavigationEffect {
        match self.view {
            NavigationView::Menu => self.handle_menu_key(key),
            NavigationView::Difficulty { selected } => self.handle_difficulty_key(key, selected),
        }
    }

    fn handle_menu_key(&mut self, key: Key) -> NavigationEffect {
        match key {
            Key::Up => {
                if let Some(index) = &mut self.selected_index {
                    *index = index.saturating_sub(1);
                }
            }
            Key::Down => {
                if let Some(index) = &mut self.selected_index {
                    *index = (*index + 1).min(self.catalog.games.len() - 1);
                }
            }
            Key::Enter if self.selected_game().is_some() => {
                self.view = NavigationView::Difficulty {
                    selected: Difficulty::Normal,
                };
            }
            Key::Escape => return NavigationEffect::RequestExit,
            _ => {}
        }
        NavigationEffect::None
    }

    fn handle_difficulty_key(&mut self, key: Key, selected: Difficulty) -> NavigationEffect {
        let index: usize = match selected {
            Difficulty::Easy => 0,
            Difficulty::Normal => 1,
            Difficulty::Hard => 2,
        };
        match key {
            Key::Up | Key::Down => {
                let next = if key == Key::Up {
                    index.saturating_sub(1)
                } else {
                    (index + 1).min(DIFFICULTIES.len() - 1)
                };
                self.view = NavigationView::Difficulty {
                    selected: DIFFICULTIES[next],
                };
            }
            Key::Enter => {
                if let Some(game) = self.selected_game() {
                    return NavigationEffect::Start {
                        game,
                        difficulty: selected,
                    };
                }
            }
            Key::Escape => self.return_to_menu(),
            _ => {}
        }
        NavigationEffect::None
    }
}

#[cfg(test)]
mod tests {
    use super::{Catalog, Navigation, NavigationEffect, NavigationView};
    use crate::game::{Difficulty, GameId};
    use crate::input::Key;

    fn navigation(games: &[GameId]) -> Navigation {
        Navigation::new(Catalog::from_available(games))
    }

    #[test]
    fn empty_catalog_ignores_selection_and_keeps_exit_available() {
        let mut nav = navigation(&[]);
        assert!(nav.catalog().games().is_empty());
        for key in [Key::Up, Key::Down, Key::Enter, Key::Space] {
            assert_eq!(nav.handle_key(key), NavigationEffect::None);
            assert_eq!(nav.selected_game(), None);
            assert_eq!(nav.view(), NavigationView::Menu);
        }
        assert_eq!(nav.handle_key(Key::Escape), NavigationEffect::RequestExit);
    }

    #[test]
    fn single_game_selection_stays_in_bounds() {
        let mut nav = navigation(&[GameId::Tank]);
        for key in [Key::Up, Key::Down, Key::Down] {
            nav.handle_key(key);
            assert_eq!(nav.selected_game(), Some(GameId::Tank));
        }
        assert_eq!(nav.handle_key(Key::Enter), NavigationEffect::None);
        assert_eq!(
            nav.view(),
            NavigationView::Difficulty {
                selected: Difficulty::Normal
            }
        );
    }

    #[test]
    fn catalog_orders_and_deduplicates_games_without_wrapping() {
        let mut nav = navigation(&[
            GameId::Blockfall,
            GameId::Snake,
            GameId::Tank,
            GameId::Snake,
        ]);
        assert_eq!(
            nav.catalog().games(),
            &[GameId::Snake, GameId::Tank, GameId::Blockfall]
        );
        nav.handle_key(Key::Up);
        assert_eq!(nav.selected_game(), Some(GameId::Snake));
        nav.handle_key(Key::Down);
        assert_eq!(nav.selected_game(), Some(GameId::Tank));
        nav.handle_key(Key::Down);
        nav.handle_key(Key::Down);
        assert_eq!(nav.selected_game(), Some(GameId::Blockfall));
    }

    #[test]
    fn difficulty_opens_without_starting_and_resets_after_cancel() {
        let mut nav = navigation(&[GameId::Snake, GameId::Tank]);
        nav.handle_key(Key::Down);
        assert_eq!(nav.handle_key(Key::Enter), NavigationEffect::None);
        nav.handle_key(Key::Up);
        nav.handle_key(Key::Up);
        assert_eq!(
            nav.view(),
            NavigationView::Difficulty {
                selected: Difficulty::Easy
            }
        );
        nav.handle_key(Key::Escape);
        assert_eq!(nav.view(), NavigationView::Menu);
        assert_eq!(nav.selected_game(), Some(GameId::Tank));
        assert_eq!(nav.handle_key(Key::Enter), NavigationEffect::None);
        assert_eq!(
            nav.view(),
            NavigationView::Difficulty {
                selected: Difficulty::Normal
            }
        );
        nav.handle_key(Key::Down);
        nav.handle_key(Key::Down);
        assert_eq!(
            nav.view(),
            NavigationView::Difficulty {
                selected: Difficulty::Hard
            }
        );
        assert_eq!(
            nav.handle_key(Key::Enter),
            NavigationEffect::Start {
                game: GameId::Tank,
                difficulty: Difficulty::Hard
            }
        );
        nav.return_to_menu();
        assert_eq!(nav.selected_game(), Some(GameId::Tank));
    }
}
