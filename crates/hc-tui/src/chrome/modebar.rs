// Derived from herdr src/client/shell/render.rs::render_mode_bar (Apache-2.0).
// Modified for hc-tui-ko: Korean client localization and language selection.

use crate::locale::text as t;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Modifier, Style},
};
use unicode_width::UnicodeWidthStr;

use super::palette::Palette;
use super::render::put_right_text;
use crate::app::copy_mode::CopyModeState;
use crate::config::LiveKeybindConfig;
use crate::copy_mode::CopySearchDirection;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ClientShellMode {
    Terminal,
    Prefix,
    Navigate,
    Copy,
    Resize,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_mode_bar(
    buffer: &mut Buffer,
    pane_area: Rect,
    mode: ClientShellMode,
    keyboard_locked: bool,
    copy_mode: Option<&CopyModeState>,
    endpoint_error: Option<&str>,
    update_available: bool,
    restart_ready: bool,
    keybinds: &LiveKeybindConfig,
    palette: &Palette,
) -> Option<Rect> {
    if (mode == ClientShellMode::Terminal && !keyboard_locked && endpoint_error.is_none())
        || pane_area.is_empty()
    {
        return None;
    }

    let bar = Rect::new(
        pane_area.x,
        pane_area.y + pane_area.height.saturating_sub(1),
        pane_area.width,
        1,
    );
    let base = Style::default().fg(palette.overlay0).bg(palette.panel_bg);
    for x in bar.x..bar.x + bar.width {
        buffer[(x, bar.y)].set_symbol(" ").set_style(base);
    }

    let key = Style::default()
        .fg(palette.accent)
        .bg(palette.panel_bg)
        .add_modifier(Modifier::BOLD);
    let mode_style = Style::default()
        .fg(match palette.panel_bg {
            ratatui::style::Color::Reset => palette.surface_dim,
            color => color,
        })
        .bg(if mode == ClientShellMode::Resize {
            palette.mauve
        } else {
            palette.accent
        })
        .add_modifier(Modifier::BOLD);
    let prefix = keybinds.primary_prefix_label();
    let prefix_rhs = |bindings: &crate::config::ActionKeybinds| {
        bindings
            .prefix_rhs_label()
            .unwrap_or_else(|| t("unset").to_owned())
    };

    let mut segments = Vec::<(String, Style)>::new();
    if keyboard_locked {
        segments.extend([
            (t(" LOCKED ").to_owned(), mode_style),
            (" ctrl+g".to_owned(), key),
            (t(" unlock").to_owned(), base),
        ]);
    } else if let Some(error) = endpoint_error {
        segments.extend([
            (t(" ERROR ").to_owned(), mode_style),
            (format!(" {error}"), base),
        ]);
    } else {
        match mode {
            ClientShellMode::Prefix => {
                segments.extend([
                    (t(" PREFIX ").to_owned(), mode_style),
                    (" ".to_owned(), base),
                    ("esc".to_owned(), key),
                    (t(" cancel  ").to_owned(), base),
                    (prefix, key),
                    (t(" send prefix  ").to_owned(), base),
                    (prefix_rhs(&keybinds.keybinds.workspace_picker), key),
                    (t(" workspace nav  ").to_owned(), base),
                    (prefix_rhs(&keybinds.keybinds.help), key),
                    (t(" keybinds").to_owned(), base),
                ]);
            }
            ClientShellMode::Navigate => {
                segments.extend([
                    (t(" NAVIGATE ").to_owned(), mode_style),
                    (t(" esc back  ").to_owned(), base),
                    ("↑/↓".to_owned(), key),
                    (t(" workspace  ").to_owned(), base),
                    ("tab".to_owned(), key),
                    (t(" pane  ").to_owned(), base),
                    (prefix_rhs(&keybinds.keybinds.help), key),
                    (t(" keybinds").to_owned(), base),
                ]);
            }
            ClientShellMode::Resize => {
                segments.extend([
                    (t(" RESIZE ").to_owned(), mode_style),
                    ("  ".to_owned(), base),
                    ("h/l".to_owned(), key),
                    (t(" width  ").to_owned(), base),
                    ("j/k".to_owned(), key),
                    (t(" height  ").to_owned(), base),
                    ("esc".to_owned(), key),
                    (t(" done").to_owned(), base),
                ]);
            }
            ClientShellMode::Copy => {
                let copy_mode = copy_mode?;
                if let Some(prompt) = copy_mode.search_prompt.as_ref() {
                    let marker = match prompt.direction {
                        CopySearchDirection::Forward => "/",
                        CopySearchDirection::Backward => "?",
                    };
                    buffer.set_stringn(
                        bar.x,
                        bar.y,
                        t(" COPY "),
                        usize::from(bar.width),
                        mode_style,
                    );
                    let prefix = 8.min(bar.width);
                    if bar.width >= 8 {
                        buffer.set_string(bar.x + 7, bar.y, marker, key);
                    }
                    let footer = t("  enter search  esc cancel");
                    let footer_width = if bar.width >= 50 {
                        footer.width() as u16
                    } else {
                        0
                    };
                    let field = Rect::new(
                        bar.x + prefix,
                        bar.y,
                        bar.width.saturating_sub(prefix + footer_width),
                        1,
                    );
                    if let Some(cursor) = super::text_editor::render(
                        buffer,
                        field,
                        &prompt.query,
                        Style::default().fg(palette.text).bg(palette.panel_bg),
                    ) {
                        buffer[(cursor.x, cursor.y)]
                            .set_style(Style::default().fg(palette.panel_bg).bg(palette.text));
                    }
                    if footer_width > 0 {
                        buffer.set_string(bar.right() - footer_width, bar.y, footer, base);
                    }
                    return Some(bar);
                } else {
                    let select = if copy_mode.selection.is_some() {
                        t("selecting")
                    } else {
                        t("select")
                    };
                    let match_status = copy_mode
                        .search_current_global
                        .map(|current| format!(" {}/{}", current + 1, copy_mode.search_total))
                        .or_else(|| (!copy_mode.search_query.is_empty()).then(|| " 0/0".to_owned()))
                        .unwrap_or_default();
                    let (exit_keys, exit_label) =
                        if copy_mode.search_query.is_empty() && copy_mode.selection.is_none() {
                            ("q/esc", t(" exit"))
                        } else {
                            ("esc", t(" clear  q exit"))
                        };
                    segments.extend([
                        (t(" COPY ").to_owned(), mode_style),
                        (" ".to_owned(), base),
                        ("h/j/k/l w/b/e { }".to_owned(), key),
                        (t(" move  ").to_owned(), base),
                        ("/ ?".to_owned(), key),
                        (t(" search  ").to_owned(), base),
                        ("n/N".to_owned(), key),
                        (format!(" {}{match_status}  ", t("repeat")), base),
                        ("v/space".to_owned(), key),
                        (format!(" {select}  "), base),
                        ("y/enter".to_owned(), key),
                        (t(" copy  ").to_owned(), base),
                        (exit_keys.to_owned(), key),
                        (exit_label.to_owned(), base),
                    ]);
                }
            }
            ClientShellMode::Terminal => unreachable!(),
        }
    }

    let mut x = bar.x;
    let end = bar.x + bar.width;
    for (text, style) in segments {
        if x >= end {
            break;
        }
        let remaining = end - x;
        buffer.set_stringn(x, bar.y, &text, usize::from(remaining), style);
        x = x.saturating_add(
            u16::try_from(UnicodeWidthStr::width(text.as_str()))
                .unwrap_or(u16::MAX)
                .min(remaining),
        );
    }
    let update_status = if restart_ready {
        Some((t(" restart ready"), palette.green))
    } else if update_available {
        Some((t(" update ready"), palette.accent))
    } else {
        None
    };
    if let Some((text, color)) = update_status.filter(|_| mode == ClientShellMode::Navigate) {
        let width = u16::try_from(UnicodeWidthStr::width(text))
            .unwrap_or(u16::MAX)
            .min(bar.width);
        let area = Rect::new(bar.right().saturating_sub(width), bar.y, width, 1);
        buffer.set_style(area, Style::default().bg(palette.panel_bg));
        put_right_text(
            buffer,
            area,
            area.y,
            text,
            Style::default()
                .fg(color)
                .bg(palette.panel_bg)
                .add_modifier(Modifier::BOLD),
        );
    }
    Some(bar)
}
