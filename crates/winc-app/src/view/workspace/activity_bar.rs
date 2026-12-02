//! 活动栏的绘制：窗口最左侧一列竖排的图标按钮。
//!
//! 活动栏常驻，每个图标对应一个侧栏视图。侧栏收起时活动栏仍然可见，因此每个视图都有一个不
//! 依赖侧栏展开的入口：点图标就切换到那个视图并展开侧栏。

use super::*;
use crate::app::Hover;
use crate::icons;
use crate::layout::SidebarView;
use crate::theme::RADIUS_SELECTION;

/// 绘制活动栏：一列图标按钮，当前视图的那一个高亮。
///
/// 活动栏是窗口最左侧的一条实心列，底色是窗口底色（和卡片不同），紧贴侧栏卡片的左缘。侧栏收起
/// 时它仍在，编辑区直接贴到它的右缘。图标按钮是一块圆角底色，选中的那个用强调色的左边条标出，
/// 其余的只有图标。Git 视图有未提交的改动时，右上角有一个强调色的小圆点。
pub(in crate::view) fn draw_activity_bar(app: &App, frame: &mut Frame<'_>) {
    let p = &*app.palette;
    let bar = app.layout.activity_bar;
    if bar.w <= 0.0 {
        return;
    }

    // 底色：窗口底色，和侧栏、编辑区两张卡片区分开。
    frame.rect_clipped(bar, 0.0, p.frame_bg, bar);

    for (rect, item) in app.activity_items() {
        let active = app.panels.sidebar.view == item.view;
        let hovered = app.pointer.hover == Hover::ActivityBar(item.view);

        if active || hovered {
            let color = if active { p.accent } else { p.text_muted };
            frame.rect_clipped(rect, RADIUS_SELECTION, color.alpha(color.a * 0.12), bar);
        }
        if active {
            // 左边一条 2 像素的竖条，标出当前视图。
            frame.rect_clipped(
                Rect::new(rect.x - 4.0, rect.y + 4.0, 2.0, rect.h - 8.0),
                1.0,
                p.accent,
                bar,
            );
        }

        let color = if active { p.text } else { p.text_muted };
        (item.icon)(frame, center(rect), 1.0, color, bar);

        if item.view == SidebarView::Commit && app.commit_count_text().is_some() {
            draw_change_dot(frame, p, rect, bar);
        }
    }

    // 底部那个开关：显示或隐藏 Git 面板。它贴在活动栏下沿，与上面那组从上往下排的图标相反。
    if let Some(rect) = app.activity_panel_button() {
        let active = app.git_panel_shown();
        let hovered = app.pointer.hover == Hover::ActivityBarPanel;
        if active || hovered {
            let color = if active { p.accent } else { p.text_muted };
            frame.rect_clipped(rect, RADIUS_SELECTION, color.alpha(color.a * 0.12), bar);
        }
        let color = if active { p.text } else { p.text_muted };
        icons::history(frame, center(rect), color, bar);
    }
}

/// 在 Git 图标右上角绘制一个强调色的小圆点，表示有未提交的改动。
///
/// 圆点画在图标右上、按钮的右上角内侧，不超出按钮。
fn draw_change_dot(frame: &mut Frame<'_>, p: &crate::theme::Palette, rect: Rect, clip: Rect) {
    let dot = Rect::new(rect.right() - 9.0, rect.y + 3.0, 6.0, 6.0);
    frame.rect_clipped(dot, 3.0, p.accent, clip);
}
