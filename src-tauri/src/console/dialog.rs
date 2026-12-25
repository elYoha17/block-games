use crate::input::Key;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitAction {
    Menu,
    Replay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogKind {
    ExitApplication,
    Abandon,
    DiscardUnsaved(ExitAction),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    No,
    Yes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dialog {
    pub kind: DialogKind,
    pub choice: Choice,
    pub(super) resume_on_cancel: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DialogAction {
    None,
    Cancel,
    Confirm,
}

impl Dialog {
    pub(super) fn new(kind: DialogKind, resume_on_cancel: bool) -> Self {
        Self {
            kind,
            choice: Choice::No,
            resume_on_cancel,
        }
    }

    pub(super) fn handle_key(&mut self, key: Key) -> DialogAction {
        match key {
            Key::Up | Key::Left => self.choice = Choice::No,
            Key::Down | Key::Right => self.choice = Choice::Yes,
            Key::Escape => return DialogAction::Cancel,
            Key::Enter => {
                return match self.choice {
                    Choice::No => DialogAction::Cancel,
                    Choice::Yes => DialogAction::Confirm,
                };
            }
            _ => {}
        }
        DialogAction::None
    }
}
