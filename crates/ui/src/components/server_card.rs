use gpui_kit::{self, div, Styled, InteractiveElement, rgb, px, svg, ParentElement};


pub fn server_card() -> gpui_kit::Stateful<gpui_kit::Div> {
    div()
        .id("server_card")
        .flex()
        .w(px(320.0))
        .bg(rgb(0xf7fced))
        .h_64()
        .rounded_2xl()
}