use gpui_kit::{self, div, Styled, InteractiveElement, rgb, px, ParentElement, StatefulInteractiveElement, Context, IntoElement, svg};
use crate::app::{ActivePage, VpnApp};
use crate::components::{power_button, server_card, stat_traffic, empty};

impl VpnApp {
    pub fn render_home(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("home-page")
            .flex()
            .flex_col()
            .items_center()
            .pt(px(60.0))
            .h_full()
            .w_full()
            .gap_4()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .w(px(300.0))
                    .h(px(20.0))
                    .child(
                        div()
                            .id("home-settings")
                            .on_click(cx.listener(|this, _event, _window, cx| {
                                this.active_page = ActivePage::Settings;
                                cx.notify();
                            }))
                            .child(
                                svg()
                                       .path("src/assets/gear.svg")
                                       .size(px(20.0))
                                       .text_color(rgb(0xf7fced))
                            )
                    )
                    .child(
                        svg()
                            .path("src/assets/plus.svg")
                            .size(px(20.0))
                            .text_color(rgb(0xf7fced)),
                    )
            )
            .child(
                div()
                    .child(
                        power_button::power_button(self.is_connected)
                            .on_click(cx.listener(|this, _event, _window, cx| {
                                this.is_connected = !this.is_connected;
                                cx.notify();
                            }))
                    )
            )
            .child(
                div()
                    .child(
                        if self.is_connected { stat_traffic::stat_traffic() } else { empty::empty() }
                    )
            )
            .child(
                div()
                    .flex()
                    .w_full()
                    .justify_center()
                    .items_center()
                    .child(
                        server_card::server_card()
                    )
            )
    }
}