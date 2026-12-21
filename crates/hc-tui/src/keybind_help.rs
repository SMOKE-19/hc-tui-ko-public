// Derived from herdr src/input/keybind_help.rs (Apache-2.0).
// Modified for hc-tui-ko: Korean client localization and language selection.
use crate::locale::text as t;
use std::borrow::Cow;

use crossterm::event::{KeyCode, KeyModifiers};

use crate::{
    app::input::TerminalKey,
    config::{ActionKeybinds, IndexedKeybind, Keybinds},
};

pub(crate) type KeybindHelpEntry = (String, Cow<'static, str>);
pub(crate) type KeybindHelpGroup = (&'static str, Vec<KeybindHelpEntry>);

/// The character a key types, for overlay shortcuts and text fields.
pub(crate) fn keybind_help_text_char(key: &TerminalKey) -> Option<char> {
    let combo = crate::input::terminal_key_of(key);
    if !combo.modifiers.difference(KeyModifiers::SHIFT).is_empty() {
        return None;
    }
    // Text the host says the key produced is authoritative: kitty hosts may
    // report Shift+/ as `/` with text `?` and no shifted alternate.
    if let Some(text) = key.text_commit.as_deref() {
        let mut chars = text.chars();
        if let (Some(character), None) = (chars.next(), chars.next())
            && !character.is_control()
        {
            return Some(character);
        }
    }
    if let Some(character) = key.shifted_codepoint {
        return Some(character);
    }
    let KeyCode::Char(character) = combo.code else {
        return None;
    };
    Some(character)
}

fn entry(key: impl Into<String>, label: &'static str) -> KeybindHelpEntry {
    (key.into(), Cow::Borrowed(label))
}

fn binding_label(bindings: &ActionKeybinds) -> String {
    bindings.label().unwrap_or_else(|| t("unset").to_owned())
}

fn indexed_label(bindings: &[IndexedKeybind]) -> String {
    if bindings.is_empty() {
        return t("unset").to_owned();
    }
    let mut parts = Vec::new();
    let mut index = 0;
    while index < bindings.len() {
        if let Some(prefix) = indexed_range_prefix(&bindings[index..]) {
            parts.push(format!("{prefix}1..9"));
            index += 9;
        } else {
            parts.push(bindings[index].label.clone());
            index += 1;
        }
    }
    parts.join(" / ")
}

fn indexed_range_prefix(bindings: &[IndexedKeybind]) -> Option<&str> {
    let run = bindings.get(..9)?;
    let prefix = run[0].label.strip_suffix('1')?;
    for (offset, binding) in run.iter().enumerate() {
        let digit = char::from(b'1' + offset as u8);
        if binding.label.strip_suffix(digit) != Some(prefix) {
            return None;
        }
    }
    Some(prefix)
}

pub(crate) fn keybind_help_groups(
    keybinds: &Keybinds,
    prefixes: &[crate::config::KeyCombo],
) -> Vec<KeybindHelpGroup> {
    let mut groups = vec![
        (
            t("global"),
            vec![
                entry(
                    crate::config::format_prefix_combos(prefixes),
                    t("prefix mode"),
                ),
                entry("ctrl+g", t("lock / unlock keyboard shortcuts")),
                entry(binding_label(&keybinds.help), t("keybinds")),
                entry(binding_label(&keybinds.settings), t("settings")),
                entry(binding_label(&keybinds.detach), t("detach")),
                entry(binding_label(&keybinds.reload_config), t("reload config")),
                entry(
                    binding_label(&keybinds.open_notification_target),
                    t("open notification target"),
                ),
            ],
        ),
        (
            t("navigation"),
            vec![
                entry("esc", t("back")),
                entry(
                    format!(
                        "{} / {}",
                        binding_label(&keybinds.navigate.workspace_up),
                        binding_label(&keybinds.navigate.workspace_down)
                    ),
                    t("workspace list"),
                ),
                entry(
                    format!(
                        "{} / {} / {} / {} / left / right",
                        binding_label(&keybinds.navigate.pane_left),
                        binding_label(&keybinds.navigate.pane_down),
                        binding_label(&keybinds.navigate.pane_up),
                        binding_label(&keybinds.navigate.pane_right)
                    ),
                    t("move focus"),
                ),
                entry("tab / shift+tab", t("cycle pane")),
                entry("enter", t("open workspace")),
                entry("1..9", t("switch workspace")),
            ],
        ),
        (
            t("workspaces / tabs"),
            vec![
                entry(
                    binding_label(&keybinds.workspace_picker),
                    t("workspace navigation"),
                ),
                entry(binding_label(&keybinds.goto), t("session navigator")),
                entry(binding_label(&keybinds.new_workspace), t("new workspace")),
                entry(binding_label(&keybinds.new_worktree), t("new worktree")),
                entry(binding_label(&keybinds.open_worktree), t("open worktree")),
                entry(
                    binding_label(&keybinds.remove_worktree),
                    t("delete worktree checkout"),
                ),
                entry(
                    binding_label(&keybinds.rename_workspace),
                    t("rename workspace"),
                ),
                entry(
                    binding_label(&keybinds.close_workspace),
                    t("close workspace"),
                ),
                entry(
                    binding_label(&keybinds.previous_workspace),
                    t("previous workspace"),
                ),
                entry(binding_label(&keybinds.next_workspace), t("next workspace")),
                entry(
                    indexed_label(&keybinds.switch_workspace),
                    t("switch workspace 1-9"),
                ),
                entry(binding_label(&keybinds.previous_agent), t("previous agent")),
                entry(binding_label(&keybinds.next_agent), t("next agent")),
                entry(indexed_label(&keybinds.focus_agent), t("focus agent 1-9")),
                entry(
                    binding_label(&keybinds.toggle_worker_helpers),
                    t("toggle worker helpers"),
                ),
                entry(
                    binding_label(&keybinds.toggle_idle_agents),
                    t("toggle idle agents"),
                ),
                entry(
                    binding_label(&keybinds.toggle_pin_agent),
                    t("toggle pin agent"),
                ),
                entry(
                    binding_label(&keybinds.toggle_pinned_agents),
                    t("toggle pinned agents"),
                ),
                entry(binding_label(&keybinds.new_tab), t("new tab")),
                entry(binding_label(&keybinds.rename_tab), t("rename tab")),
                entry(binding_label(&keybinds.previous_tab), t("previous tab")),
                entry(binding_label(&keybinds.next_tab), t("next tab")),
                entry(
                    binding_label(&keybinds.move_tab_previous),
                    t("move tab left"),
                ),
                entry(binding_label(&keybinds.move_tab_next), t("move tab right")),
                entry(indexed_label(&keybinds.switch_tab), t("switch tab 1-9")),
                entry(binding_label(&keybinds.close_tab), t("close tab")),
            ],
        ),
        (
            t("panes"),
            vec![
                entry(binding_label(&keybinds.split_vertical), t("split vertical")),
                entry(
                    binding_label(&keybinds.split_horizontal),
                    t("split horizontal"),
                ),
                entry(binding_label(&keybinds.close_pane), t("close pane")),
                entry(binding_label(&keybinds.rename_pane), t("rename pane")),
                entry(
                    binding_label(&keybinds.edit_scrollback),
                    t("edit scrollback"),
                ),
                entry(binding_label(&keybinds.clear_pane), t("clear pane")),
                entry(binding_label(&keybinds.copy_mode), t("copy mode")),
                entry(binding_label(&keybinds.zoom), t("zoom pane")),
                entry(binding_label(&keybinds.resize_mode), t("resize mode")),
                entry(
                    binding_label(&keybinds.resize_pane_left),
                    t("resize pane left"),
                ),
                entry(
                    binding_label(&keybinds.resize_pane_down),
                    t("resize pane down"),
                ),
                entry(binding_label(&keybinds.resize_pane_up), t("resize pane up")),
                entry(
                    binding_label(&keybinds.resize_pane_right),
                    t("resize pane right"),
                ),
                entry(binding_label(&keybinds.toggle_sidebar), t("toggle sidebar")),
                entry(
                    binding_label(&keybinds.focus_pane_left),
                    t("focus pane left"),
                ),
                entry(
                    binding_label(&keybinds.focus_pane_down),
                    t("focus pane down"),
                ),
                entry(binding_label(&keybinds.focus_pane_up), t("focus pane up")),
                entry(
                    binding_label(&keybinds.focus_pane_right),
                    t("focus pane right"),
                ),
                entry(
                    binding_label(&keybinds.cycle_pane_next),
                    t("cycle pane next"),
                ),
                entry(
                    binding_label(&keybinds.cycle_pane_previous),
                    t("cycle pane previous"),
                ),
                entry(binding_label(&keybinds.last_pane), t("last pane")),
            ],
        ),
    ];

    if !keybinds.custom_commands.is_empty() {
        groups.push((
            t("custom"),
            keybinds
                .custom_commands
                .iter()
                .map(|binding| {
                    (
                        binding.label.clone(),
                        binding
                            .description
                            .clone()
                            .map(Cow::Owned)
                            .unwrap_or(Cow::Borrowed(t("custom command"))),
                    )
                })
                .collect(),
        ));
    }
    groups.push((
        "hc-tui",
        vec![
            entry(binding_label(&keybinds.update), t("update")),
            entry(binding_label(&keybinds.machines), t("machines")),
        ],
    ));
    groups
}

pub(crate) fn filter_keybind_help_groups(
    groups: Vec<KeybindHelpGroup>,
    query: &str,
) -> Vec<KeybindHelpGroup> {
    if query.is_empty() {
        return groups;
    }
    let query = query.to_lowercase();
    groups
        .into_iter()
        .filter_map(|(group, entries)| {
            let entries = entries
                .into_iter()
                .filter(|(key, label)| {
                    key.to_lowercase().contains(&query) || label.to_lowercase().contains(&query)
                })
                .collect::<Vec<_>>();
            (!entries.is_empty()).then_some((group, entries))
        })
        .collect()
}
