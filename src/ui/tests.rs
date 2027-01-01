use crate::ui::add_config::{AddConfigState, ProtocolType};
use crate::ui::layout::format_speed;

#[test]
fn test_format_speed() {
    assert_eq!(format_speed(500.0), "500.0 B/s");
    assert_eq!(format_speed(1024.0), "1.0 KB/s");
    assert_eq!(format_speed(1536.0), "1.5 KB/s");
    assert_eq!(format_speed(1048576.0), "1.0 MB/s"); // 1024 * 1024
    assert_eq!(format_speed(2621440.0), "2.5 MB/s"); // 2.5 * 1024 * 1024
}

// `add_config.rs` testing logic
#[test]
fn test_add_config_state_name_limit_wireguard() {
    let mut state = AddConfigState::new();
    state.protocol = ProtocolType::WireGuard;
    state.focused_field = 0; // Name field
    
    // Try inserting 20 characters
    for i in 0..20 {
        state.insert_char(std::char::from_digit(i % 10, 10).unwrap());
    }
    
    // WireGuard limit is 15
    assert_eq!(state.name.len(), 15);
    assert_eq!(state.name, "012345678901234");
}

#[test]
fn test_add_config_state_name_limit_openvpn() {
    let mut state = AddConfigState::new();
    state.protocol = ProtocolType::OpenVpn;
    state.focused_field = 0; // Name field
    
    // Try inserting 60 characters
    for _ in 0..60 {
        state.insert_char('A');
    }
    
    // OpenVPN limit is 50
    assert_eq!(state.name.len(), 50);
    assert_eq!(state.name, "A".repeat(50));
}

#[test]
fn test_add_config_state_protocol_toggle_truncation() {
    let mut state = AddConfigState::new();
    state.protocol = ProtocolType::OpenVpn;
    state.focused_field = 0;
    
    // Insert 30 characters (valid for OpenVPN)
    for _ in 0..30 {
        state.insert_char('B');
    }
    assert_eq!(state.name.len(), 30);
    
    // Toggle to WireGuard, should truncate to 15
    state.toggle_protocol();
    assert_eq!(state.protocol, ProtocolType::WireGuard);
    assert_eq!(state.name.len(), 15);
    assert_eq!(state.name, "B".repeat(15));
}

#[test]
fn test_add_config_state_multiline_editing() {
    let mut state = AddConfigState::new();
    state.focused_field = 2; // Content field
    
    // Paste multiple lines
    state.paste("line 1\nline 2");
    
    assert_eq!(state.content.len(), 2);
    assert_eq!(state.content[0], "line 1");
    assert_eq!(state.content[1], "line 2");
    
    // Test get_content_string
    assert_eq!(state.get_content_string(), "line 1\nline 2");
    
    // Test backspace deleting a newline
    // Currently cursor is at end of line 2 (col 6, row 1)
    state.content_cursor = (0, 1); // Move to start of line 2
    state.delete_back(); // Should merge with line 1
    
    assert_eq!(state.content.len(), 1);
    assert_eq!(state.content[0], "line 1line 2");
}

#[test]
fn test_add_config_cursor_movement() {
    let mut state = AddConfigState::new();
    state.focused_field = 2; // Content field
    state.paste("hello\nworld");
    
    // Cursor is at end of "world" (col 5, row 1)
    assert_eq!(state.content_cursor, (5, 1));
    
    // Move up
    state.move_cursor(0, -1);
    assert_eq!(state.content_cursor, (5, 0)); // End of "hello"
    
    // Move right (should wrap or stay)
    state.move_cursor(1, 0);
    assert_eq!(state.content_cursor, (0, 1)); // Wrapped to next line start
    
    // Move left
    state.move_cursor(-1, 0);
    assert_eq!(state.content_cursor, (5, 0)); // Wrapped back to previous line end
}

use crate::ui::sudo_prompt::SudoPrompt;

#[test]
fn test_sudo_prompt_initialization() {
    let prompt = SudoPrompt::new();
    assert_eq!(prompt.is_active, false);
    assert_eq!(prompt.input, "");
    assert_eq!(prompt.error_msg, None);
    assert_eq!(prompt.is_verifying, false);
}

#[test]
fn test_add_config_state_paste_crlf() {
    let mut state = AddConfigState::new();
    state.focused_field = 2;
    state.paste("line 1\r\nline 2\r\nline 3");
    
    assert_eq!(state.content.len(), 3);
    assert_eq!(state.content[0], "line 1");
    assert_eq!(state.content[1], "line 2");
    assert_eq!(state.content[2], "line 3");
}

#[test]
fn test_add_config_state_backspace_at_start() {
    let mut state = AddConfigState::new();
    state.focused_field = 2; // Content field
    state.paste("test");
    state.content_cursor = (0, 0); // Start of first line
    
    // Backspace at the very beginning should do nothing and not crash
    state.delete_back();
    assert_eq!(state.content.len(), 1);
    assert_eq!(state.content[0], "test");
    assert_eq!(state.content_cursor, (0, 0));
}

#[test]
fn test_add_config_state_insert_newline() {
    let mut state = AddConfigState::new();
    state.focused_field = 2;
    state.paste("hello");
    state.content_cursor = (2, 0); // between 'e' and 'l'
    
    state.insert_char('\n');
    assert_eq!(state.content.len(), 2);
    assert_eq!(state.content[0], "he");
    assert_eq!(state.content[1], "llo");
    assert_eq!(state.content_cursor, (0, 1));
}

#[test]
fn test_sudo_prompt_input_handling() {
    let mut prompt = SudoPrompt::new();
    prompt.is_active = true;
    prompt.input = "mypass".to_string();
    
    // Test that we can pop
    prompt.input.pop();
    assert_eq!(prompt.input, "mypas");
    
    // Test that popping empty string is safe
    prompt.input.clear();
    prompt.input.pop(); // shouldn't panic
    assert_eq!(prompt.input, "");
}

#[test]
fn test_format_speed_edge_cases() {
    assert_eq!(format_speed(0.0), "0.0 B/s");
    assert_eq!(format_speed(-100.0), "-100.0 B/s"); // Technically possible if diff is negative though it shouldn't be
    assert_eq!(format_speed(1073741824.0), "1024.0 MB/s"); // 1 GB/s is just represented as MB/s in our current logic
}

async fn draw_logs(count: usize, scroll_offset: u16) -> String {
    let mut app = crate::ui::app::App::new().await;
    app.log_lines = (0..count).map(|i| format!("[ping] line-{i}.")).collect();
    app.log_scroll_offset = scroll_offset;

    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 40)).unwrap();
    terminal.draw(|f| crate::ui::layout::draw(f, &mut app)).unwrap();
    terminal.backend().to_string()
}

#[tokio::test]
async fn test_logs_show_newest_lines_and_scroll_back() {
    let screen = draw_logs(200, 0).await;
    assert!(screen.contains("line-199."));
    assert!(!screen.contains("line-100."));

    let screen = draw_logs(200, 50).await;
    assert!(screen.contains("line-149."));
    assert!(!screen.contains("line-150."));

    // Scrolling past the beginning stops at the oldest line
    let screen = draw_logs(200, 199).await;
    assert!(screen.contains("line-0."));
}

#[tokio::test]
async fn test_trim_logs_keeps_newest_lines() {
    use crate::ui::app::{App, MAX_LOG_LINES};

    let mut app = App::new().await;
    app.log_lines = (0..MAX_LOG_LINES + 5).map(|i| i.to_string()).collect();
    app.trim_logs();
    assert_eq!(app.log_lines.len(), MAX_LOG_LINES);
    assert_eq!(app.log_lines[0], "5");

    app.trim_logs(); // No-op at the limit
    assert_eq!(app.log_lines.len(), MAX_LOG_LINES);
}

#[test]
fn test_write_private_file_is_owner_only() {
    use std::os::unix::fs::PermissionsExt;

    let dir = std::env::temp_dir().join(format!("tuneli-tui-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("wg0.conf");

    // Replacing an existing world-readable profile must tighten it too
    std::fs::write(&path, "old").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    crate::ui::app::write_private_file(&path, "new").unwrap();

    assert_eq!(std::fs::read_to_string(&path).unwrap(), "new");
    assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    std::fs::remove_dir_all(&dir).unwrap();
}
