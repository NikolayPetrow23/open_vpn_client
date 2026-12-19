use gpui_kit::{self, div, Styled, InteractiveElement, rgb, px, svg, ParentElement};


pub fn stat_traffic() -> gpui_kit::Stateful<gpui_kit::Div> {
    div()
        .id("server_card")
        .flex()
        .w(px(320.0))
        .bg(rgb(0xf7fced))
        .h_10()
        .rounded(px(12.0))
}