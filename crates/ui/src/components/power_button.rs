use gpui_kit::{self, div, Styled, InteractiveElement, rgb, px, svg, ParentElement};

pub fn power_button(is_connected: bool) -> gpui_kit::Stateful<gpui_kit::Div> {
    div()
        .id("power-button")
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .rounded(px(1000.0))
        .border_color(if is_connected { rgb(0x8ad60f) } else { rgb(0xF4ACAC) })
        .w(px(160.0))
        .h(px(160.0))
        .child(
            div()
                .id("power-button")
                .flex()
                .items_center()
                .justify_center()
                .w(px(130.0))
                .h(px(130.0))
                .bg(if is_connected { rgb(0x8ad60f) } else { rgb(0xF4ACAC) })
                .rounded(px(1000.0))
                .child(
                    svg()
                        .path("src/assets/on.svg")
                        .size(px(60.0))
                        .text_color(rgb(0xf7fced))
                )
        )
}