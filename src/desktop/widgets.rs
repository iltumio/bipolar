use super::*;

pub(super) fn draw_logo() -> Div {
    div()
        .w(px(32.0))
        .h(px(32.0))
        .rounded(px(8.0))
        .bg(rgb(0x202630))
        .border_1()
        .border_color(rgb(BORDER_SUBTLE))
        .flex_shrink_0()
        .child(
            canvas(
                move |_, _, _| {},
                move |bounds, _, window, _| {
                    let origin = bounds.origin;
                    let left_top = point(origin.x + px(10.0), origin.y + px(9.0));
                    let left_bottom = point(origin.x + px(10.0), origin.y + px(23.0));
                    let right_top = point(origin.x + px(22.0), origin.y + px(9.0));
                    let mid = point(origin.x + px(10.0), origin.y + px(17.0));

                    let mut lines = PathBuilder::stroke(px(2.2));
                    lines.move_to(left_top);
                    lines.line_to(left_bottom);
                    lines.move_to(right_top);
                    lines.line_to(mid);
                    if let Ok(path) = lines.build() {
                        window.paint_path(path, rgb(TEXT_PRIMARY));
                    }

                    let r = px(3.2);
                    for (center, color) in [
                        (left_top, ACCENT_TEAL),
                        (left_bottom, ACCENT_TEAL),
                        (right_top, ACCENT_PURPLE),
                    ] {
                        window.paint_quad(
                            fill(
                                Bounds::new(
                                    point(center.x - r, center.y - r),
                                    size(r * 2.0, r * 2.0),
                                ),
                                rgb(color),
                            )
                            .corner_radii(r),
                        );
                    }
                },
            )
            .size_full(),
        )
}

pub(super) fn badge(text: &str, fg: u32, bg_color: u32) -> Div {
    div()
        .px(px(8.0))
        .py(px(3.0))
        .rounded(px(6.0))
        .bg(rgb(bg_color))
        .border_1()
        .border_color(rgb(fg))
        .text_size(px(10.5))
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(fg))
        .flex_shrink_0()
        .child(text.to_owned())
}

pub(super) fn primary_button(id: impl Into<ElementId>, label: &str) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(12.0))
        .py(px(7.0))
        .rounded(px(8.0))
        .bg(rgb(ACCENT_TEAL))
        .border_1()
        .border_color(rgb(ACCENT_TEAL))
        .text_size(px(13.5))
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(0x0c1214))
        .cursor_pointer()
        .flex_shrink_0()
        .hover(|style| style.opacity(0.9))
        .active(|style| style.opacity(0.8))
        .child(label.to_owned())
}

pub(super) fn secondary_button(id: impl Into<ElementId>, label: &str) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(12.0))
        .py(px(7.0))
        .rounded(px(8.0))
        .bg(rgb(BG_CARD))
        .border_1()
        .border_color(rgb(BORDER_SUBTLE))
        .text_size(px(13.5))
        .text_color(rgb(TEXT_PRIMARY))
        .cursor_pointer()
        .flex_shrink_0()
        .hover(|style| style.bg(rgb(BG_CARD_HOVER)).border_color(rgb(ACCENT_TEAL)))
        .active(|style| style.opacity(0.85))
        .child(label.to_owned())
}

pub(super) fn danger_button(id: impl Into<ElementId>, label: &str) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(12.0))
        .py(px(7.0))
        .rounded(px(8.0))
        .bg(rgb(DANGER_BG))
        .border_1()
        .border_color(rgb(DANGER_RED))
        .text_size(px(13.5))
        .font_weight(FontWeight::BOLD)
        .text_color(rgb(DANGER_RED))
        .cursor_pointer()
        .flex_shrink_0()
        .hover(|style| style.bg(rgb(0x59222a)))
        .active(|style| style.opacity(0.85))
        .child(label.to_owned())
}

pub(super) fn signing_choice(
    id: impl Into<ElementId>,
    label: &'static str,
    active: bool,
) -> Stateful<Div> {
    div()
        .id(id)
        .px(px(10.0))
        .py(px(3.0))
        .rounded(px(6.0))
        .border_1()
        .border_color(rgb(if active { ACCENT_TEAL } else { BORDER_SUBTLE }))
        .bg(rgb(if active { ACCENT_TEAL_DARK } else { BG_INPUT }))
        .text_size(px(12.0))
        .font_weight(if active {
            FontWeight::BOLD
        } else {
            FontWeight::NORMAL
        })
        .text_color(rgb(if active { ACCENT_TEAL } else { TEXT_PRIMARY }))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(BG_CARD_HOVER)))
        .child(label)
}

pub(super) fn checkbox_row(id: impl Into<ElementId>, checked: bool, label: &str) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .cursor_pointer()
        .child(
            div()
                .w(px(16.0))
                .h(px(16.0))
                .rounded(px(4.0))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .bg(rgb(if checked { ACCENT_TEAL_DARK } else { BG_INPUT }))
                .border_1()
                .border_color(rgb(if checked { ACCENT_TEAL } else { BORDER_SUBTLE }))
                .text_size(px(11.0))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(ACCENT_TEAL))
                .child(if checked { "✓" } else { "" }),
        )
        .child(
            div()
                .text_size(px(13.0))
                .text_color(rgb(TEXT_PRIMARY))
                .child(label.to_owned()),
        )
}

pub(super) fn profile_card(ix: usize, scope: &Scope, selected: bool) -> Stateful<Div> {
    let title = scope
        .folder
        .file_name()
        .unwrap_or_default()
        .to_string_lossy();
    let folder_str = scope.folder.display().to_string();
    let display_title = if title.is_empty() {
        folder_str.clone()
    } else {
        title.into_owned()
    };

    let (label, fg, bg) = match scope.auth.as_str() {
        "personal" => ("GH USER", ACCENT_TEAL, ACCENT_TEAL_DARK),
        "app" => ("GH APP", ACCENT_PURPLE, ACCENT_PURPLE_DARK),
        _ => ("GIT ONLY", TEXT_MUTED, BG_INPUT),
    };

    let identity = match (scope.name.is_empty(), scope.email.is_empty()) {
        (false, false) => format!("{} <{}>", scope.name, scope.email),
        (false, true) => scope.name.clone(),
        (true, false) => scope.email.clone(),
        (true, true) => "No commit author configured".into(),
    };

    div()
        .id(("profile-card", ix))
        .w_full()
        .px(px(12.0))
        .py(px(10.0))
        .rounded(px(10.0))
        .bg(rgb(if selected { BG_CARD_ACTIVE } else { BG_CARD }))
        .border_1()
        .border_color(rgb(if selected {
            BORDER_ACTIVE
        } else {
            BORDER_SUBTLE
        }))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(BG_CARD_HOVER)).border_color(rgb(ACCENT_TEAL)))
        .flex()
        .flex_col()
        .gap(px(3.0))
        .overflow_hidden()
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(if selected { ACCENT_TEAL } else { TEXT_PRIMARY }))
                        .overflow_hidden()
                        .child(display_title),
                )
                .child(badge(label, fg, bg)),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(rgb(TEXT_MUTED))
                .overflow_hidden()
                .child(folder_str),
        )
        .child(
            div()
                .text_size(px(11.5))
                .text_color(rgb(TEXT_PRIMARY))
                .overflow_hidden()
                .child(identity),
        )
}

pub(super) fn section_card(title: &str, subtitle: &str) -> Div {
    div()
        .w_full()
        .p(px(16.0))
        .rounded(px(12.0))
        .bg(rgb(BG_CARD))
        .border_1()
        .border_color(rgb(BORDER_SUBTLE))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_size(px(15.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(TEXT_PRIMARY))
                        .child(title.to_owned()),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .text_color(rgb(TEXT_MUTED))
                        .child(subtitle.to_owned()),
                ),
        )
}

pub(super) fn responsive_two_columns(
    two_col: bool,
    left: impl IntoElement,
    right: impl IntoElement,
) -> Div {
    if two_col {
        div()
            .w_full()
            .flex()
            .flex_row()
            .items_start()
            .gap(px(12.0))
            .child(div().flex_1().min_w_0().child(left))
            .child(div().flex_1().min_w_0().child(right))
    } else {
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(left)
            .child(right)
    }
}

pub(super) fn field_with_hint(label: &str, input: Entity<TextInput>) -> Div {
    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .text_size(px(12.5))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(TEXT_PRIMARY))
                .child(label.to_owned()),
        )
        .child(input)
}

pub(super) fn mode_tile(ix: usize, title: &str, subtitle: &str, active: bool) -> Stateful<Div> {
    div()
        .id(("auth-mode-tile", ix))
        .flex_1()
        .min_w_0()
        .px(px(12.0))
        .py(px(9.0))
        .rounded(px(9.0))
        .bg(rgb(if active { BG_CARD_ACTIVE } else { BG_INPUT }))
        .border_1()
        .border_color(rgb(if active { ACCENT_TEAL } else { BORDER_SUBTLE }))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(BG_CARD_HOVER)).border_color(rgb(ACCENT_TEAL)))
        .flex()
        .flex_col()
        .gap(px(3.0))
        .child(
            div()
                .text_size(px(13.5))
                .font_weight(FontWeight::BOLD)
                .text_color(rgb(if active { ACCENT_TEAL } else { TEXT_PRIMARY }))
                .child(title.to_owned()),
        )
        .child(
            div()
                .text_size(px(11.5))
                .text_color(rgb(TEXT_MUTED))
                .child(subtitle.to_owned()),
        )
}
