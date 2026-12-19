use gpui_kit::{self, div, Styled, InteractiveElement, rgb, px, ParentElement, StatefulInteractiveElement, Context, IntoElement};
use crate::app::VpnApp;
use crate::components::power_button::power_button;

impl VpnApp {
    pub fn render_settings(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("settings-page")
    }
}