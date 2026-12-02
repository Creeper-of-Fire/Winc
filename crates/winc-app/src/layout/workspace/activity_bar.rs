//! 活动栏的几何：窗口最左侧一列竖排的图标按钮，以及每个按钮的位置。
//!
//! 活动栏常驻在窗口左侧，图标从上到下排列，每个图标对应一个侧栏视图。侧栏收起时活动栏仍然
//! 可见，因此每个视图都有一个不依赖侧栏展开的入口。

use super::*;
use crate::icons;
use crate::keymap::Action;

/// 活动栏的宽度（逻辑像素）：一列图标按钮加两侧留白。
pub const ACTIVITY_BAR_W: f32 = 48.0;
/// 活动栏里一个图标按钮的边长（逻辑像素）。
pub const ACTIVITY_ICON: f32 = 32.0;
/// 活动栏里图标按钮之间的间距（逻辑像素）。
pub const ACTIVITY_GAP: f32 = 4.0;
/// 活动栏里第一个图标距活动栏顶部的距离（逻辑像素）。
///
/// 活动栏贴窗口左边缘，从窗口顶部通到底；图标从顶部就往下排，不给顶栏留位置。
pub const ACTIVITY_TOP: f32 = 6.0;

/// 活动栏里第一个图标的位置：macOS 上红绿灯在窗口左上角，图标排在它们下面。
///
/// 非 macOS 没有红绿灯，图标从顶部就开始排。
pub fn activity_top() -> f32 {
    if cfg!(target_os = "macos") && super::traffic_lights_end() > 0.0 {
        TOP_BAR
    } else {
        ACTIVITY_TOP
    }
}

/// 活动栏上的一个入口：对应一个侧栏视图。
///
/// 图标和切换它的命令登记在这里；活动栏的绘制、命中、悬停提示和命令面板条目都从这张表来。
/// 视图打开后焦点落在哪里由那个视图自己决定，不在这里登记。
pub struct ActivityItem {
    /// 对应的侧栏视图。
    pub view: SidebarView,
    /// 切换它的命令：承担快捷键和悬停提示里的按键。
    pub action: Action,
    /// 图标；`scale` 为主轴尺寸，`clip` 是允许绘制的范围。
    pub icon: fn(&mut Frame<'_>, (f32, f32), f32, Color, Rect),
}

impl ActivityItem {
    /// 返回悬停提示文字（含快捷键）。
    pub fn label(&self) -> String {
        with_key(self.view.title(), Some(self.action))
    }
}

/// 活动栏上的入口，按从上到下的顺序排列。
///
/// 「文件」和「搜索」总是有；「提交」只在目录在仓库里时才有，由调用方按需追加。
pub const BASE_ITEMS: [&ActivityItem; 2] = [
    &ActivityItem {
        view: SidebarView::Files,
        action: Action::ShowFiles,
        icon: icons::files,
    },
    &ActivityItem {
        view: SidebarView::Search,
        action: Action::FindInFiles,
        icon: icons::search,
    },
];

/// 「提交」入口：只在 Git 模块开着、目录在仓库里时才有。
pub const COMMIT_ITEM: ActivityItem = ActivityItem {
    view: SidebarView::Commit,
    action: Action::ShowCommit,
    icon: icons::git,
};

/// 返回活动栏里每个入口的位置，顺序同 `items`。
///
/// 按钮从活动栏顶部往下排，每个按钮占 [`ACTIVITY_ICON`] 见方，上下相隔 [`ACTIVITY_GAP`]。
/// 活动栏装不下时后面的入口不再绘制，由调用方裁剪。
pub fn activity_items(
    bar: Rect,
    items: &[&'static ActivityItem],
) -> Vec<(Rect, &'static ActivityItem)> {
    let mut y = bar.y + activity_top();
    items
        .iter()
        .map(|item| {
            let rect = Rect::new(
                bar.x + (bar.w - ACTIVITY_ICON) / 2.0,
                y,
                ACTIVITY_ICON,
                ACTIVITY_ICON,
            );
            y += ACTIVITY_ICON + ACTIVITY_GAP;
            (rect, *item)
        })
        .collect()
}

/// 活动栏底部那个开关的位置：贴着活动栏的下沿，与上面那组从上往下排的图标相反。
///
/// 活动栏下沿就是状态栏的上沿。按钮离下沿留 [`ACTIVITY_TOP`]，与上面那组离顶边的距离一致。
pub fn activity_panel_button(bar: Rect) -> Rect {
    Rect::new(
        bar.x + (bar.w - ACTIVITY_ICON) / 2.0,
        bar.bottom() - ACTIVITY_TOP - ACTIVITY_ICON,
        ACTIVITY_ICON,
        ACTIVITY_ICON,
    )
}
