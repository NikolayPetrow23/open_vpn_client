use gpui_kit::{self, div, Styled, InteractiveElement, rgb, px, svg, ParentElement};


pub fn empty() -> gpui_kit::Stateful<gpui_kit::Div> {
    div()
        .id("empty")
}