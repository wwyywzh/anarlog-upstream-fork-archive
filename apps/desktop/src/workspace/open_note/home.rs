use gpui::{AnyElement, Context, Window};

use super::{MenuItem, NoteView, Theme};

pub(super) const HOME_SQL: &str = "'' AS home";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Home {
    #[default]
    Other,
}

impl Home {
    pub(super) fn parse(_value: Option<&str>) -> Self {
        Self::Other
    }
}

#[derive(Default)]
pub(super) struct HomeState;

impl NoteView {
    pub(super) fn home_menu_item(&self, _cx: &gpui::App) -> Option<MenuItem> {
        None
    }

    pub(super) fn choose_home(&mut self, _cx: &mut Context<Self>) {}

    pub(super) fn home_chip(&self, _colors: Theme, _cx: &mut Context<Self>) -> Option<AnyElement> {
        None
    }

    pub(super) fn home_dialog(
        &self,
        _colors: Theme,
        _window: &Window,
        _cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        None
    }
}
