use gpui_kit::{div, svg, Context, ParentElement, IntoElement, Render, Styled, Window, px, rgb, InteractiveElement};

pub enum ActivePage {
    Home,
    Settings,
}

pub struct VpnApp {
    pub active_page:  ActivePage,
    pub is_connected: bool,
    pub is_busy:      bool,
}

impl VpnApp {
    pub fn new() -> Self {
        Self {
            is_connected: false,
            is_busy:      false,
            active_page:  ActivePage::Home,
        }
    }
}

impl Render for VpnApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .size_full()
            .child(
                div()
                    .items_start()
                    .flex_1()
                    .child(
                        match self.active_page {
                            ActivePage::Home     => self.render_home(cx).into_any_element(),
                            ActivePage::Settings => self.render_settings(cx).into_any_element(),
                        }
                    )
            )
    }
}

// impl Render for VpnApp {
//     fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//         let (status_text, btn_text, btn_color) = if self.is_busy {
//             ("Переключение...", "Подождите", rgb(0x52525b))
//         } else if self.is_connected {
//             ("Защищено • VLESS Reality", "Отключить", rgb(0xdc2626))
//         } else {
//             ("Отключено", "Подключить", rgb(0x16a34a))
//         };
//
//         div()
//             .flex()
//             .flex_col()
//             .size_full()
//             .bg(rgb(0x121214))
//             .text_color(rgb(0xf4f4f5))
//             .child(
//                 div()
//                     .flex_1()
//                     .flex()
//                     .flex_col()
//                     .items_center()
//                     .justify_center()
//                     .gap_4()
//                     .child(div().text_lg().child(status_text))
//                     .child(
//                         div()
//                             .id("toggle-btn")
//                             .px_6()
//                             .py_3()
//                             .rounded_lg()
//                             .bg(btn_color)
//                             .cursor_pointer()
//                             .on_click(cx.listener(|this, _event, _window, cx| {
//                                 this.toggle_connection(cx);
//                             }))
//                             .child(btn_text),
//                     ),
//             )
//             .child(
//                 div()
//                     .flex()
//                     .flex_col()
//                     .justify_end()
//                     .items_center()
//                     .bg(rgb(0xF4ACAC))
//                     .p_5()
//                     .w_full()
//             )
//     }
// }