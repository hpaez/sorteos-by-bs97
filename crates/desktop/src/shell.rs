//! The frame around the pages: menu on the left, page title and content, status bar below.

use std::sync::Arc;

use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{ActiveTheme, Selectable, Sizable, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::*;
use sorteo_i18n::Arg;
use sorteo_session::state::AppState;
use sorteo_storage::JsonStore;

use crate::page::Page;
use crate::theme;

/// Narrower windows show the menu as icons only, like the Tauri window.
const NARROW: Pixels = px(900.);

pub struct Shell {
    state: Arc<AppState<JsonStore>>,
    page: Page,
    /// The problem in the status bar was dismissed: hidden until a newer one.
    dismissed: usize,
    _appearance: Subscription,
}

impl Shell {
    pub fn new(
        state: Arc<AppState<JsonStore>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        theme::apply(state.theme(), window, cx);
        let appearance = cx.observe_window_appearance(window, |this, window, cx| {
            theme::apply(this.state.theme(), window, cx);
        });
        // Problems reported by background tasks redraw the status bar.
        let (news, mut heard) = tokio::sync::mpsc::unbounded_channel();
        state.problems().on_problem(move |_| {
            // Only fails once the window is gone.
            let _ = news.send(());
        });
        cx.spawn(async move |this, cx| {
            while heard.recv().await.is_some() {
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        })
        .detach();
        Self {
            state,
            page: Page::default(),
            dismissed: 0,
            _appearance: appearance,
        }
    }

    fn menu(&self, narrow: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let text = self.state.translator();
        let channel = self.state.channel();
        let items = Page::ALL.map(|page| {
            let label = text.label(page.label_id());
            Button::new(page.label_id())
                .ghost()
                .w_full()
                .selected(page == self.page)
                .accessibility_label(label.clone())
                .when(!narrow, |b| {
                    b.child(
                        h_flex()
                            .w_full()
                            .gap_3()
                            .child(page.icon())
                            .child(label.clone()),
                    )
                })
                .when(narrow, |b| b.icon(page.icon()).tooltip(label))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.page = page;
                    cx.notify();
                }))
        });
        v_flex()
            .flex_shrink_0()
            .w(if narrow { px(64.) } else { px(224.) })
            .h_full()
            .gap_1()
            .p_3()
            .bg(cx.theme().sidebar)
            .border_r_1()
            .border_color(cx.theme().border)
            .when(!narrow, |menu| {
                menu.child(
                    div()
                        .px_2()
                        .pb_3()
                        .text_xl()
                        .font_weight(FontWeight::BOLD)
                        .text_color(cx.theme().link)
                        .child(text.label("ui-title")),
                )
            })
            .children(items)
            .when(!narrow && !channel.is_empty(), |menu| {
                menu.child(
                    div()
                        .mt_auto()
                        .px_2()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!("#{channel}")),
                )
            })
    }

    fn status_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let text = self.state.translator();
        let recent = self.state.problems().recent();
        let seen = recent.len();
        // The log keeps a session's latest problems, newest first.
        let latest = recent.into_iter().next().filter(|_| seen > self.dismissed);
        let log = self.state.problems().log_path();
        let left = h_flex().gap_2().overflow_hidden().map(|row| match latest {
            Some(problem) => row
                .child(div().text_color(cx.theme().danger).child("●"))
                .child(div().truncate().child(problem.message))
                .child(
                    Button::new("dismiss")
                        .ghost()
                        .xsmall()
                        .label("✕")
                        .tooltip(text.label("status-dismiss"))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.dismissed = seen;
                            cx.notify();
                        })),
                ),
            None => row
                .child(div().text_color(cx.theme().success).child("●"))
                .child(text.label("status-ok")),
        });
        h_flex()
            .justify_between()
            .gap_4()
            .px_5()
            .py_2()
            .text_xs()
            .text_color(cx.theme().muted_foreground)
            .bg(cx.theme().sidebar)
            .border_t_1()
            .border_color(cx.theme().border)
            .child(left)
            .child(
                h_flex()
                    .flex_shrink_0()
                    .gap_4()
                    .when_some(log.filter(|p| p.exists()), |row, path| {
                        row.child(
                            Button::new("open-log")
                                .link()
                                .xsmall()
                                .label(text.label("status-open-log"))
                                .on_click(move |_, _, cx| cx.reveal_path(&path)),
                        )
                    })
                    .child(text.label_with(
                        "ui-version",
                        &[("version", Arg::Text(sorteo_core::VERSION))],
                    )),
            )
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let narrow = window.viewport_size().width < NARROW;
        let title = self.state.translator().label(self.page.label_id());
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_start()
                    .child(self.menu(narrow, cx))
                    .child(
                        v_flex()
                            .id("page")
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .overflow_y_scroll()
                            .px_6()
                            .py_5()
                            .gap_4()
                            .child(div().text_xl().font_weight(FontWeight::BOLD).child(title)),
                    ),
            )
            .child(self.status_bar(cx))
    }
}

#[cfg(test)]
#[path = "shell_tests.rs"]
mod tests;
