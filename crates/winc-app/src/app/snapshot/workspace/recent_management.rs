//! 最近列表的清空和移除。

use super::*;
use crate::app::StartAction;
use crate::app::input::context_menu::{MenuCommand, MenuEntry, MenuTarget};
use crate::keymap::Action;
use crate::winc::Winc;

/// 查找绘制出的开始页点击区域。
fn start_rect(app: &App, action: StartAction) -> Rect {
    app.hits
        .start
        .iter()
        .find(|(_, hit)| *hit == action)
        .unwrap()
        .0
}

/// 在矩形中心按下并松开鼠标键。
fn click(app: &mut App, rect: Rect, button: MouseButton) {
    app.on_mouse_move(rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
    app.on_mouse_down(button);
    app.on_mouse_up(button);
}

/// 开始页上的两个入口各自有独立的点击区域：行尾的 ✕ 只从最近列表移除，左侧的垃圾桶连同现场
/// 一起丢弃。
#[test]
fn forgetting_a_project_on_the_start_page_drops_its_session() {
    let dir = tempfile::tempdir().unwrap();
    let folder = winc_config::files::canonicalize(dir.path()).unwrap();

    let mut winc = Winc::new(None, None);
    let start = winc.add_detached(blank_app(false));
    let app = winc.app(start);
    app.state.remember(&folder);
    app.state.set_session(winc_config::Session {
        folder: folder.clone(),
        ..winc_config::Session::default()
    });
    app.state.last = Some(folder.clone());
    paint(app);

    let remove = start_rect(app, StartAction::Forget(0));
    let forget = start_rect(app, StartAction::ForgetProject(0));
    assert!(forget.right() <= remove.x, "两个入口的点击区域不重叠");

    click(app, forget, MouseButton::Left);
    assert!(app.state.recent.is_empty());
    assert!(app.state.session_for(&folder).is_none());
    assert_eq!(app.state.last, None);
}

#[test]
fn clear_and_delayed_menu_removal_preserve_open_sessions() {
    let a = tempfile::tempdir().unwrap();
    let b = tempfile::tempdir().unwrap();
    let folder = winc_config::files::canonicalize(a.path()).unwrap();
    let other = winc_config::files::canonicalize(b.path()).unwrap();
    let file = folder.join("a.txt");
    winc_backend::fs::write(&file, b"open").unwrap();

    let mut winc = Winc::new(None, None);
    let opened = winc.add_detached(app_with(&file, false));
    let start = winc.add_detached(blank_app(false));
    let (session, badge) = {
        let app = winc.app(opened);
        app.state.remember(&other);
        app.remember_session();
        (
            app.state.session_for(&folder).unwrap().clone(),
            app.state.badge_color(&folder),
        )
    };
    let mut state = winc.app(opened).state.clone();
    state.remember_file(&file, 1);
    winc.app(start).state = state;
    winc.settle_for_test();

    let app = winc.app(start);
    app.open_context_menu(MenuTarget::Project, (20.0, 20.0));
    let menu = app.overlays.context_menu.as_ref().unwrap();
    let command = (1..)
        .map_while(|tag| MenuEntry::command_at(&menu.entries, tag))
        .find(|command| *command == MenuCommand::RemoveRecentFolder(1))
        .unwrap();
    app.state.recent.swap(0, 1);
    app.run_menu_command(command);
    assert_eq!(app.state.recent, std::slice::from_ref(&other));
    assert_eq!(app.state.session_for(&folder), Some(&session));
    assert_eq!(app.state.last.as_deref(), Some(folder.as_path()));
    assert_eq!(app.state.badge_color(&folder), badge);
    winc.settle_for_test();
    let app = winc.app(opened);
    assert_eq!(app.state.recent, std::slice::from_ref(&other));
    assert_eq!(app.state.badge_color(&folder), badge);
    // 窗口内打开的文件先记在内存中，随现场写入。
    app.open_path(&file);
    app.run_action(Action::OpenRecent);

    let app = winc.app(start);
    paint(app);
    let clear = start_rect(app, StartAction::ClearRecent);
    click(app, clear, MouseButton::Left);
    assert_eq!(app.state.recent, [other]);
    paint(app);
    let cancel = app.overlays.alert.as_ref().unwrap().parts.buttons[1];
    click(app, cancel, MouseButton::Left);
    assert_eq!(app.state.recent.len(), 1);

    app.run_action(Action::ClearRecent);
    paint(app);
    let confirm = app.overlays.alert.as_ref().unwrap().parts.buttons[0];
    click(app, confirm, MouseButton::Left);
    assert!(app.state.recent.is_empty() && app.state.recent_files.is_empty());
    assert!(winc_backend::fs::is_file(&file));
    winc.settle_for_test();
    let app = winc.app(opened);
    assert!(app.overlays.picker.hits.is_empty());
    assert_eq!(app.state.session_for(&folder), Some(&session));
    assert_eq!(app.state.last.as_deref(), Some(folder.as_path()));
    assert_eq!(app.state.badge_color(&folder), badge);
    // 清空前打开、还没写入的文件随之丢弃，不会随之后记录的现场回到列表中。
    assert!(app.history.pending_recent.is_empty());
}
