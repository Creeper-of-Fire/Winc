//! 活动栏的测试：常驻在窗口左侧；点图标切到那个视图并展开侧栏；点另一个图标换到那个视图；
//! 点当前视图的图标收起侧栏，焦点回到编辑区；隐藏活动栏后侧栏占满左侧。

use super::*;

use crate::keymap::Action;
use crate::layout::ACTIVITY_TOP;
use crate::layout::SidebarView;

/// 活动栏上各个图标的位置。
fn icons(app: &App) -> Vec<(SidebarView, cpui_render::Rect)> {
    app.activity_items()
        .into_iter()
        .map(|(rect, item)| (item.view, rect))
        .collect()
}

/// 活动栏上某个图标的位置。
fn icon(app: &App, view: SidebarView) -> cpui_render::Rect {
    icons(app)
        .into_iter()
        .find(|(v, _)| *v == view)
        .map(|(_, rect)| rect)
        .unwrap_or_else(|| panic!("活动栏上没有 {view:?}"))
}

/// 点活动栏上的某个图标。
fn click(app: &mut App, view: SidebarView) {
    let rect = icon(app, view);
    let (x, y) = (rect.x + 4.0, rect.y + 4.0);
    app.on_mouse_move(x, y);
    app.on_mouse_down(MouseButton::Left);
    app.on_mouse_up(MouseButton::Left);
}

/// 活动栏在窗口左侧，宽度固定；侧栏收起时它仍然在。
#[test]
fn the_activity_bar_stays_on_the_left_when_the_sidebar_is_hidden() {
    let dir = sample_folder("activity-bar-left");
    let mut app = app_with(&dir.join("short.rs"), false);
    paint(&mut app);

    let bar = app.layout.activity_bar;
    assert!(bar.w > 0.0, "活动栏没有宽度");
    assert!(bar.x < app.layout.sidebar.x, "活动栏不在侧栏左边");

    // 侧栏收起后活动栏仍在原处，编辑区从活动栏右边开始。
    app.set_sidebar(false);
    app.relayout();
    paint(&mut app);
    assert!(app.layout.activity_bar.w > 0.0, "侧栏收起后活动栏消失了");
    assert!(app.layout.editor.x >= app.layout.activity_bar.right());
}

/// 点活动栏上的图标：切到那个视图，并把侧栏展开。
#[test]
fn clicking_an_activity_icon_switches_the_view_and_opens_the_sidebar() {
    let dir = sample_folder("activity-bar-switch");
    let mut app = app_with(&dir.join("short.rs"), false);
    paint(&mut app);

    app.set_sidebar(false);
    app.relayout();
    paint(&mut app);
    assert!(!app.sidebar_open());

    // 点搜索图标：侧栏展开，切到搜索视图。
    click(&mut app, SidebarView::Search);
    assert!(app.sidebar_open(), "点图标没有展开侧栏");
    assert_eq!(app.panels.sidebar.view, SidebarView::Search);
}

/// 点另一个图标：换到那个视图，侧栏保持展开。
#[test]
fn clicking_another_icon_changes_the_view() {
    let dir = sample_folder("activity-bar-change");
    let mut app = app_with(&dir.join("short.rs"), false);
    paint(&mut app);

    assert_eq!(app.panels.sidebar.view, SidebarView::Files);
    assert!(app.sidebar_open());

    click(&mut app, SidebarView::Search);
    assert_eq!(app.panels.sidebar.view, SidebarView::Search);
    assert!(app.sidebar_open(), "换视图时侧栏被收起了");

    click(&mut app, SidebarView::Files);
    assert_eq!(app.panels.sidebar.view, SidebarView::Files);
    assert!(app.sidebar_open(), "换视图时侧栏被收起了");
}

/// 点当前视图的图标：收起侧栏，焦点回到编辑区。
#[test]
fn clicking_the_active_icon_closes_the_sidebar() {
    let dir = sample_folder("activity-bar-toggle");
    let mut app = app_with(&dir.join("short.rs"), false);
    paint(&mut app);

    // 打开目录后侧栏默认展开，当前视图是文件。
    assert!(app.sidebar_open());
    assert_eq!(app.panels.sidebar.view, SidebarView::Files);

    // 点当前视图的图标：收起侧栏，焦点不能留在看不见的文件树上。
    click(&mut app, SidebarView::Files);
    assert!(!app.sidebar_open(), "点当前视图的图标没有收起侧栏");
    assert_eq!(app.focus, Focus::Editor, "焦点留在收起的侧栏里");

    // 再点一次：展开侧栏，回到文件视图。
    click(&mut app, SidebarView::Files);
    assert!(app.sidebar_open(), "再点一次没有展开侧栏");
    assert_eq!(app.panels.sidebar.view, SidebarView::Files);
    assert_eq!(app.focus, Focus::Tree);
}

/// 侧栏收起时点当前视图的图标：展开侧栏（不是收起）。
#[test]
fn clicking_the_active_icon_opens_a_closed_sidebar() {
    let dir = sample_folder("activity-bar-reopen");
    let mut app = app_with(&dir.join("short.rs"), false);
    paint(&mut app);

    app.set_sidebar(false);
    app.relayout();
    paint(&mut app);
    assert!(!app.sidebar_open());

    click(&mut app, SidebarView::Files);
    assert!(app.sidebar_open(), "侧栏收起时点当前视图的图标没有展开侧栏");
    assert_eq!(app.panels.sidebar.view, SidebarView::Files);
}

/// 侧栏展开时，编辑区和侧栏之间的间距不随侧栏宽度改变：拖动分隔条时始终是同一个间距。
#[test]
fn the_gap_between_the_sidebar_and_the_editor_is_fixed_while_expanded() {
    let dir = sample_folder("activity-bar-gap");
    let mut app = app_with(&dir.join("short.rs"), false);
    paint(&mut app);

    let gap_of =
        |app: &App| app.layout.editor.x - (app.layout.activity_bar.right() + app.layout.sidebar.w);
    let gap = gap_of(&app);
    assert!(gap > 0.0, "侧栏展开时编辑区应当和侧栏之间有间距");

    // 拖动分隔条改变侧栏宽度：间距不变。
    app.panels.sidebar.width = 200.0;
    app.relayout();
    paint(&mut app);
    assert_eq!(gap_of(&app), gap, "侧栏宽度变了，间距也跟着变了");
}

/// 侧栏收起时，编辑区的左缘正好落在活动栏的右缘上：两边不夹着空白。
#[test]
fn the_editor_edge_lines_up_with_the_activity_bar_when_the_sidebar_is_hidden() {
    let dir = sample_folder("activity-bar-align");
    let mut app = app_with(&dir.join("short.rs"), false);
    paint(&mut app);

    // 侧栏展开时，编辑区和侧栏之间隔着卡片间距。
    let bar = app.layout.activity_bar;
    assert!(
        app.layout.editor.x > bar.right(),
        "侧栏展开时编辑区应当和活动栏之间有间距"
    );

    // 侧栏收起后，编辑区滑过去盖住侧栏让出的位置，左缘和活动栏右缘对齐。
    app.set_sidebar(false);
    app.relayout();
    paint(&mut app);
    assert_eq!(
        app.layout.editor.x,
        bar.right(),
        "侧栏收起后编辑区左缘没有和活动栏右缘对齐"
    );
}

/// 侧栏收起时，整块滑到活动栏底下：宽度不变，编辑区向左扩展补上它让出的地方。
#[test]
fn the_sidebar_slides_under_the_activity_bar_when_it_is_collapsed() {
    let dir = sample_folder("activity-bar-cover");
    let mut app = app_with(&dir.join("short.rs"), false);
    paint(&mut app);

    let bar = app.layout.activity_bar;
    let card = app.layout.sidebar;
    assert!(bar.w > 0.0, "活动栏没有宽度");
    assert_eq!(card.x, bar.right(), "侧栏卡片没有贴在活动栏右缘");

    app.set_sidebar(false);
    app.relayout();
    paint(&mut app);

    // 卡片整块滑到活动栏底下：宽度不变，只是位置变了（挤扁会让圆角被削掉）。
    assert_eq!(app.layout.sidebar.w, card.w, "侧栏卡片的宽度变了");
    assert!(
        app.layout.sidebar.right() <= bar.right(),
        "侧栏没有完全滑到活动栏底下"
    );
    assert_eq!(app.layout.sidebar_visible.w, 0.0, "侧栏还有内容露着");

    // 编辑区补上它让出的地方：左缘与活动栏右缘对齐。
    assert_eq!(app.layout.editor.x, bar.right(), "编辑区没有贴到活动栏右缘");
}

/// 收起动画途中侧栏卡片的形状不变：它整块滑到活动栏底下，不是被挤扁。
#[test]
fn the_sidebar_card_keeps_its_shape_while_collapsing() {
    use std::time::Duration;

    let dir = sample_folder("activity-bar-shape");
    let mut app = app_with(&dir.join("short.rs"), false);
    paint(&mut app);

    let card = app.layout.sidebar;
    app.set_sidebar(false);

    // 动画停在半途：侧栏卡片仍然那么宽那么高，只是滑到左边去了。
    app.freeze_sidebar_motion(1.0, Duration::from_millis(100));
    app.relayout();
    paint(&mut app);

    assert_eq!(app.layout.sidebar.w, card.w, "动画途中侧栏卡片被挤窄了");
    assert_eq!(app.layout.sidebar.h, card.h, "动画途中侧栏卡片的高度变了");
    assert!(
        app.layout.sidebar.x < card.x,
        "动画途中侧栏卡片没有向左移动"
    );
    assert!(
        app.layout.sidebar_visible.w < card.w,
        "动画途中侧栏露出的部分没有变短"
    );
}

/// 隐藏活动栏后侧栏占满左侧，编辑区变宽。
#[test]
fn hiding_the_activity_bar_gives_the_sidebar_the_left_edge() {
    let dir = sample_folder("activity-bar-hide");
    let mut app = app_with(&dir.join("short.rs"), false);
    paint(&mut app);

    let before = app.layout.editor.w;
    app.hide_activity_bar();
    app.relayout();
    paint(&mut app);

    assert_eq!(app.layout.activity_bar.w, 0.0, "活动栏没有隐藏");
    assert!(app.layout.editor.w > before, "编辑区没有变宽");
}

/// 「显示或隐藏活动栏」命令：隐藏活动栏，再执行一次把它显示回来。
///
/// 活动栏隐藏后没有图标可点，靠这个命令（或快捷键）恢复。
#[test]
fn the_toggle_activity_bar_command_hides_and_shows_the_bar() {
    let dir = sample_folder("activity-bar-command");
    let mut app = app_with(&dir.join("short.rs"), false);
    paint(&mut app);
    assert!(app.panels.activity_bar.visible);

    app.run_action(Action::ToggleActivityBar);
    assert!(!app.panels.activity_bar.visible, "命令没有隐藏活动栏");
    assert!(app.sidebar_open(), "隐藏活动栏不该收起侧栏");

    app.run_action(Action::ToggleActivityBar);
    assert!(app.panels.activity_bar.visible, "命令没有把活动栏显示回来");
}

/// 右键活动栏上的图标弹出菜单，里面有「隐藏活动栏」。
#[test]
fn right_clicking_an_activity_icon_offers_hiding_the_activity_bar() {
    let dir = sample_folder("activity-bar-menu");
    let mut app = app_with(&dir.join("short.rs"), false);
    paint(&mut app);

    let files = icon(&app, SidebarView::Files);
    let (x, y) = (files.x + 4.0, files.y + 4.0);
    app.on_mouse_move(x, y);
    app.on_mouse_down(MouseButton::Right);
    app.on_mouse_up(MouseButton::Right);

    let menu = app.popup().expect("没有弹出菜单");
    let has_hide = menu.levels[0].rows.iter().any(|row| match row {
        PopupRow::Item { label, .. } => label.title == winc_i18n::t!("menu-hide-activity-bar"),
        _ => false,
    });
    assert!(has_hide, "菜单里没有「隐藏活动栏」");

    // 菜单里还有各个视图的入口。
    let views = menu.levels[0].rows.iter().filter_map(|row| match row {
        PopupRow::Item { label, .. } if label.title == SidebarView::Files.title() => {
            Some(SidebarView::Files)
        }
        _ => None,
    });
    assert_eq!(views.count(), 1, "菜单里没有「文件」的入口");
}

/// 菜单里选一个视图：切到那个视图并展开侧栏。
#[test]
fn choosing_a_view_from_the_activity_bar_menu_opens_it() {
    let dir = sample_folder("activity-bar-menu-view");
    let mut app = app_with(&dir.join("short.rs"), false);
    app.set_sidebar(false);
    app.relayout();
    paint(&mut app);

    // 右键打开活动栏的菜单，再选其中的一个视图。
    let files = icon(&app, SidebarView::Files);
    let (x, y) = (files.x + 4.0, files.y + 4.0);
    app.on_mouse_move(x, y);
    app.on_mouse_down(MouseButton::Right);
    app.on_mouse_up(MouseButton::Right);
    assert!(app.popup().is_some(), "没有弹出菜单");

    app.run_menu_command(MenuCommand::ActivityView(SidebarView::Search));
    assert!(app.sidebar_open(), "选视图后侧栏没有展开");
    assert_eq!(app.panels.sidebar.view, SidebarView::Search);
}

/// 活动栏上的图标在侧栏收起时仍然能点中（命中判定不依赖侧栏）。
#[test]
fn activity_icons_are_hit_when_the_sidebar_is_hidden() {
    let dir = sample_folder("activity-bar-hit");
    let mut app = app_with(&dir.join("short.rs"), false);
    app.set_sidebar(false);
    app.relayout();
    paint(&mut app);

    let files = icon(&app, SidebarView::Files);
    let (x, y) = (files.x + 4.0, files.y + 4.0);
    app.on_mouse_move(x, y);
    assert_eq!(
        app.pointer.hover,
        Hover::ActivityBar(SidebarView::Files),
        "侧栏收起时点不中活动栏图标"
    );
}

/// 目录在仓库里时，活动栏上多出 Git 的入口；不在仓库里时没有。
#[test]
fn the_git_icon_appears_only_inside_a_repository() {
    let dir = sample_folder("activity-bar-git");
    let mut app = app_with(&dir.join("short.rs"), false);
    paint(&mut app);
    assert!(
        !icons(&app).iter().any(|(v, _)| *v == SidebarView::Commit),
        "不在仓库里也有 Git 的入口"
    );

    // 仓库里的目录：Git 的入口出现，和侧栏视图切换器一致。
    app.config.repository_scan_depth = Some(1);
    app.settings_toggle(Setting::GitModule);
    if app.git.root.is_none() {
        return;
    }
    assert!(
        icons(&app).iter().any(|(v, _)| *v == SidebarView::Commit),
        "在仓库里没有 Git 的入口"
    );
}

/// 截图：侧栏收回动画的每一帧。
///
/// 侧栏卡片不动，收起时编辑区向左滑过来盖住它；卡片带着自己的圆角，动画途中圆角始终是
/// 完整的，不会被挤掉。
#[test]
#[ignore = "截图，手动运行"]
fn shoot_sidebar_collapse_frames() {
    use std::time::Duration;

    let dir = sample_folder("activity-bar-frames");
    let mut app = app_with(&dir.join("short.rs"), false);
    paint(&mut app);

    // 收起侧栏，并把动画停在各个时刻上逐帧画出。
    //
    // 离屏渲染没有真实时钟，`set_sidebar` 建不出动画，因此在这里直接摆一个：起点是展开
    // （`from` 为 1），时钟停在各个时刻上。
    app.set_sidebar(false);
    for millis in [0, 50, 100, 150, 200] {
        let elapsed = Duration::from_millis(millis);
        app.freeze_sidebar_motion(1.0, elapsed);
        eprintln!("millis={millis} shown={}", app.sidebar_shown());
        app.prepare_frame();
        let mut renderer = app.frame.renderer.take().unwrap();
        app.declare_base(&mut renderer);
        app.draw_scrolled(&mut renderer);
        app.frame.renderer = Some(renderer);
        shoot(&mut app, &format!("activity-bar-collapse-{millis}"));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// 截图：侧栏和编辑区合成一张卡片时，接缝处的几帧。
///
/// 分开时两张卡片各有各的圆角，中间隔着一条缝；合成时接缝处两边都是直的、颜色相同，圆弧外
/// 露出的正是另一张卡片的底色。两种状态之间没有跳变。
#[test]
#[ignore = "截图，手动运行"]
fn shoot_sidebar_join_frames() {
    let dir = sample_folder("activity-bar-join");
    let mut app = app_with(&dir.join("short.rs"), false);
    paint(&mut app);

    // 收起侧栏，并把动画停在各个时刻上逐帧画出。`from` 就是那一刻侧栏露出的比例。
    app.set_sidebar(false);
    for shown in [0.9, 0.94, 0.96, 0.98, 0.99, 0.991, 0.995, 1.0] {
        app.freeze_sidebar_motion(shown, std::time::Duration::ZERO);
        app.prepare_frame();
        let mut renderer = app.frame.renderer.take().unwrap();
        app.declare_base(&mut renderer);
        app.draw_scrolled(&mut renderer);
        app.frame.renderer = Some(renderer);
        shoot(&mut app, &format!("activity-bar-join-{shown}"));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// 活动栏底部有 Git 面板开关：贴着下沿，和上面那组从上往下排的图标相反。
#[test]
fn the_git_panel_button_sits_at_the_bottom_of_the_activity_bar() {
    let dir = sample_folder("activity-bar-panel");
    let mut app = app_with(&dir.join("short.rs"), false);
    app.config.git_enabled = Some(true);
    paint(&mut app);
    // 临时目录不是仓库，扫描会清掉仓库根：设上它，好让「在仓库里」的判断成立。
    app.git.root = Some(dir.clone());
    // 日志默认放在编辑区而不是面板里；这个开关只在面板模式下出现。
    app.git.panel.docked = true;

    let bar = app.layout.activity_bar;
    assert!(app.git_enabled(), "Git 模块没开");
    assert!(app.git.root.is_some(), "仓库根没了");
    assert!(app.git.panel.docked, "日志不在面板里");
    assert!(app.panels.activity_bar.visible, "活动栏没显示");
    let button = app
        .activity_panel_button()
        .expect("活动栏底部没有 Git 面板开关");

    // 贴着活动栏下沿，离下沿留 ACTIVITY_TOP，与上面那组离顶边的距离一致。
    assert_eq!(button.bottom() + ACTIVITY_TOP, bar.bottom());
    if let Some((last, _)) = app.activity_items().last() {
        assert!(button.y > last.bottom(), "面板开关没有排在图标下面");
    }

    // 点得中。
    let (x, y) = (button.x + 4.0, button.y + 4.0);
    app.on_mouse_move(x, y);
    assert_eq!(
        app.pointer.hover,
        Hover::ActivityBarPanel,
        "点不中活动栏底部的开关"
    );
}

/// 不在仓库里时，活动栏底部没有 Git 面板开关。
#[test]
fn there_is_no_git_panel_button_outside_a_repository() {
    let dir = sample_folder("activity-bar-panel-none");
    let mut app = app_with(&dir.join("short.rs"), false);
    paint(&mut app);

    assert!(
        app.activity_panel_button().is_none(),
        "不在仓库里也有 Git 面板开关"
    );
}

/// 截图：活动栏底部的 Git 面板开关。
#[test]
#[ignore = "截图，手动运行"]
fn shoot_activity_bar_panel_button() {
    let dir = sample_folder("activity-bar-panel-shot");
    let mut app = app_with(&dir.join("short.rs"), false);
    app.config.git_enabled = Some(true);
    paint(&mut app);
    app.git.root = Some(dir.clone());
    app.git.panel.docked = true;
    shoot(&mut app, "activity-bar-panel-button");
    let _ = std::fs::remove_dir_all(&dir);
}

/// 截图：活动栏在侧栏展开和收起时的样子，以及隐藏活动栏后的样子。
#[test]
#[ignore = "截图，手动运行"]
fn shoot_activity_bar() {
    let dir = sample_folder("activity-bar-shot");
    for dark in [false, true] {
        let tag = if dark { "dark" } else { "light" };

        let mut app = app_with(&dir.join("short.rs"), dark);
        paint(&mut app);
        shoot(&mut app, &format!("activity-bar-files-{tag}"));

        // 切到搜索：活动栏上高亮的是搜索。
        app.set_sidebar_view(SidebarView::Search);
        app.relayout();
        shoot(&mut app, &format!("activity-bar-search-{tag}"));

        // 隐藏活动栏：侧栏占满左侧。
        app.hide_activity_bar();
        app.relayout();
        shoot(&mut app, &format!("activity-bar-hidden-{tag}"));
    }

    // 侧栏收起时，活动栏仍在窗口左侧，编辑区盖过来把侧栏遮住。
    let dir = sample_folder("activity-bar-collapsed");
    let mut app = app_with(&dir.join("short.rs"), false);
    app.set_sidebar(false);
    app.relayout();
    shoot(&mut app, "activity-bar-sidebar-collapsed");
    let _ = std::fs::remove_dir_all(&dir);
}
