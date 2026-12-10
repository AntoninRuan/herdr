use super::*;
use crossterm::event::KeyEventKind;

fn pane(pane_id: &str, tab_id: &str) -> ClientShellPane {
    ClientShellPane {
        pane_id: pane_id.into(),
        workspace_id: "ws_1".into(),
        tab_id: tab_id.into(),
        label: None,
        cwd: Some("/repo".into()),
        foreground_cwd: Some("/repo".into()),
        focused: pane_id == "pane_1",
        right_click_passthrough: false,
    }
}

fn visible(pane_id: &str, x: u16) -> PaneSurfacePane {
    let mut pane = surface().panes.remove(0);
    pane.pane_id = pane_id.into();
    pane.rect.x = x;
    pane.inner_rect.x = x;
    pane.focused = pane_id == "pane_1";
    pane
}

fn two_tab_state() -> ClientShellState {
    let mut state = ClientShellState::new(ClientShellConfig::from_config(&Config::default()));
    let mut snapshot = snapshot();
    let mut second_tab = snapshot.tabs[0].clone();
    second_tab.tab_id = "tab_2".into();
    second_tab.number = 2;
    second_tab.label = "2".into();
    second_tab.focused = false;
    snapshot.tabs.push(second_tab);
    snapshot.panes = vec![
        pane("pane_1", "tab_1"),
        pane("pane_2", "tab_1"),
        pane("pane_3", "tab_2"),
    ];
    state.set_snapshot(Box::new(snapshot));
    let mut surface = surface();
    surface.panes = vec![visible("pane_1", 0), visible("pane_2", 2)];
    state.set_pane_surface(surface);
    state.compose(106, 20).expect("composed frame");
    state
}

fn toggle(state: &mut ClientShellState) {
    let mut outcome = ClientShellInput::default();
    state.record_binding(
        crate::input::KeybindMatch::Action(crate::input::KeybindAction::ToggleSyncPanes),
        &mut outcome,
    );
    assert!(outcome.repaint);
}

fn key(code: KeyCode, kind: KeyEventKind) -> RawInputEvent {
    RawInputEvent::Key(crate::input::TerminalKey::new(code, KeyModifiers::empty()).with_kind(kind))
}

fn input_panes(outcome: &ClientShellInput) -> Vec<String> {
    let mut panes = outcome
        .requests
        .iter()
        .filter_map(|request| match request {
            ClientMessage::ClientShellPaneInput { pane_id, .. } => Some(pane_id.clone()),
            _ => None,
        })
        .collect::<Vec<_>>();
    panes.sort();
    panes.dedup();
    panes
}

#[test]
fn synced_tab_sends_keys_text_and_paste_to_its_visible_panes() {
    let mut state = two_tab_state();
    let only_focused = vec!["pane_1".to_owned()];
    let both = vec!["pane_1".to_owned(), "pane_2".to_owned()];

    let outcome = state.handle_raw_events(vec![key(KeyCode::Char('a'), KeyEventKind::Press)]);
    assert_eq!(input_panes(&outcome), only_focused);

    toggle(&mut state);
    assert!(state.tab_is_synced("tab_1"));
    assert!(!state.tab_is_synced("tab_2"));
    let frame = state.compose(106, 20).expect("composed frame");
    let text = frame
        .cells
        .iter()
        .map(|cell| cell.symbol.as_str())
        .collect::<String>();
    assert!(text.contains("1 SYNC"), "{text}");

    let outcome = state.handle_raw_events(vec![key(KeyCode::Char('b'), KeyEventKind::Press)]);
    assert_eq!(input_panes(&outcome), both);
    let outcome = state.handle_raw_events(vec![key(KeyCode::Char('b'), KeyEventKind::Release)]);
    assert_eq!(input_panes(&outcome), both);
    let outcome = state.handle_raw_events(vec![RawInputEvent::Text(
        crate::input::TextCommit::new("é"),
    )]);
    assert_eq!(input_panes(&outcome), both);
    let outcome = state.handle_raw_events(vec![RawInputEvent::Paste("ls\n".into())]);
    assert_eq!(input_panes(&outcome), both);

    toggle(&mut state);
    assert!(!state.tab_is_synced("tab_1"));
    let outcome = state.handle_raw_events(vec![key(KeyCode::Char('c'), KeyEventKind::Press)]);
    assert_eq!(input_panes(&outcome), only_focused);
}

#[test]
fn sync_is_per_tab_and_only_reaches_the_focused_tab() {
    let mut state = two_tab_state();
    toggle(&mut state);

    let mut snapshot = state.snapshot.as_deref().cloned().expect("snapshot");
    snapshot.focused_tab_id = Some("tab_2".into());
    snapshot.focused_pane_id = Some("pane_3".into());
    state.set_snapshot(Box::new(snapshot));
    let mut surface = surface();
    surface.panes = vec![visible("pane_3", 0)];
    state.set_pane_surface(surface);
    state.compose(106, 20).expect("composed frame");

    let outcome = state.handle_raw_events(vec![key(KeyCode::Char('a'), KeyEventKind::Press)]);
    assert_eq!(input_panes(&outcome), vec!["pane_3".to_owned()]);
    assert!(state.tab_is_synced("tab_1"));
}

#[test]
fn synced_tab_paints_the_active_divider_in_the_sync_color() {
    let mut state = two_tab_state();
    let accent = state.config.palette.accent;
    let peach = state.config.palette.peach;
    let mut buffer = Buffer::empty(Rect::new(0, 0, 5, 2));
    for y in 0..2 {
        buffer[(0, y)].set_symbol("a").set_fg(accent);
        buffer[(2, y)].set_symbol("│").set_fg(accent);
        buffer[(4, y)].set_symbol("b");
    }
    let mut surface = surface();
    surface.frame = FrameData::from_ratatui_buffer_with_hyperlinks(&buffer, None, &[]);
    let mut left = visible("pane_1", 0);
    left.rect.width = 2;
    left.inner_rect.width = 2;
    let mut right = visible("pane_2", 3);
    right.rect.width = 2;
    right.inner_rect.width = 2;
    surface.panes = vec![left, right];
    surface.splits = vec![PaneSurfaceSplit {
        direction: PaneSurfaceSplitDirection::Horizontal,
        pos: 2,
        area: SurfaceRect {
            x: 0,
            y: 0,
            width: 5,
            height: 2,
        },
        hit_rect: SurfaceRect {
            x: 2,
            y: 0,
            width: 1,
            height: 2,
        },
        path: Vec::new(),
    }];
    state.set_pane_surface(surface);

    let fg_at = |state: &mut ClientShellState, dx: u16| {
        let frame = state.compose(106, 20).expect("composed frame");
        let origin = state.hits.panes.first().expect("pane hit").rect;
        let index = usize::from(origin.y) * usize::from(frame.width) + usize::from(origin.x + dx);
        frame.cells[index].fg
    };
    let accent = crate::protocol::color_to_u32(accent);
    let peach = crate::protocol::color_to_u32(peach);

    assert_eq!(fg_at(&mut state, 2), accent);
    toggle(&mut state);
    assert_eq!(fg_at(&mut state, 2), peach);
    assert_eq!(fg_at(&mut state, 0), accent);
    toggle(&mut state);
    assert_eq!(fg_at(&mut state, 2), accent);
}
