use super::*;
use crate::tui::app::MAX_SUBMITTED_INPUT_CHARS;

#[test]
fn typed_slash_command_stays_editable_until_shortened_to_the_limit() {
    let tmp = TempDir::new().unwrap();
    let mut app = create_test_app();
    app.workspace = tmp.path().to_path_buf();
    app.max_input_history = 0;
    app.insert_char('/');
    app.insert_str("model ");
    let remaining = MAX_SUBMITTED_INPUT_CHARS + 1 - app.cursor_position;
    app.insert_str(&"é".repeat(remaining));
    let draft = app.input.clone();

    for _ in 0..2 {
        assert!(app.submit_input().is_none());
        assert!(
            app.input == draft,
            "the complete draft must remain editable"
        );
        assert_eq!(app.cursor_position, MAX_SUBMITTED_INPUT_CHARS + 1);
        assert!(app.command_line_claimed());
        assert_eq!(
            app.status_toasts.back().unwrap().fallback_texts,
            ["16001 > 16000"]
        );
        assert!(!tmp.path().join(".codewhale/pastes").exists());
    }
    app.delete_char();
    assert_eq!(app.submit_input().as_deref(), draft.strip_suffix('é'));
}

#[test]
fn pasted_slash_and_shell_commands_never_become_attachments() {
    for prefix in [" /MoDeL ", "/custom-skill ", "!echo ", "  ! echo "] {
        let tmp = TempDir::new().unwrap();
        let mut app = create_test_app();
        app.workspace = tmp.path().to_path_buf();
        app.set_sticky_status("Previous send failed", StatusToastLevel::Error, None);
        app.cached_skills
            .push(("custom-skill".into(), String::new()));
        let draft = format!("{prefix}{}", "x".repeat(MAX_SUBMITTED_INPUT_CHARS));
        app.insert_paste_text(&draft);

        assert!(app.submit_input().is_none(), "{prefix}");
        assert!(
            app.input == draft,
            "the complete draft must remain editable"
        );
        let warning = app.visible_notice_text().expect("command length warning");
        assert!(warning.contains(&MAX_SUBMITTED_INPUT_CHARS.to_string()));
        assert!(!tmp.path().join(".codewhale/pastes").exists());
    }
}

#[test]
fn launch_holds_an_oversized_command_before_creating_a_session() {
    let tmp = TempDir::new().unwrap();
    let mut app = create_test_app();
    app.workspace = tmp.path().to_path_buf();
    let draft = format!("/pet {}", "x".repeat(MAX_SUBMITTED_INPUT_CHARS));
    app.insert_paste_text(&draft);

    assert!(super::super::event_loop::launch_submit_held(
        &mut app,
        false,
        Instant::now()
    ));
    assert!(
        app.input == draft,
        "the complete draft must remain editable"
    );
    assert!(!tmp.path().join(".codewhale/pastes").exists());
}

#[test]
fn a_pasted_log_starting_with_a_path_still_attaches_in_full() {
    for path in ["/var/log/app.log", "/tmp"] {
        let tmp = TempDir::new().unwrap();
        let mut app = create_test_app();
        app.workspace = tmp.path().to_path_buf();
        app.max_input_history = 0;
        let log = format!("{path} failed\n{}", "x".repeat(MAX_SUBMITTED_INPUT_CHARS));
        app.insert_paste_text(&log);

        let submitted = app.submit_input().expect("attached log");
        let reference = submitted
            .lines()
            .find_map(|line| line.strip_prefix('@'))
            .unwrap();
        assert_eq!(
            std::fs::read_to_string(tmp.path().join(reference)).unwrap(),
            log
        );
    }
}
