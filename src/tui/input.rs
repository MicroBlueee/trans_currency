use super::app::App;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Stylize},
    text::Span,
    widgets::{Block, Paragraph},
};

pub(super) const LABELS: [&str; 4] = ["当前汇率", "外币年利率", "人民币年利率", "存款年限"];
const UNITS: [&str; 4] = ["元 / 外币", "%", "%", "年"];

pub(super) fn draw_form(frame: &mut Frame, form: Rect, app: &App) {
    let block = Block::bordered().title(" 手动输入 ");
    let inner = block.inner(form);
    frame.render_widget(block, form);
    let [labels, values, units] = Layout::horizontal([
        Constraint::Length(15),
        Constraint::Length(13),
        Constraint::Min(0),
    ])
    .areas(inner);

    for index in 0..app.fields.len() {
        let focused = app.focus == index;
        let value = &app.fields[index];
        let cursor = if focused { app.cursor } else { 0 };
        let start = cursor.saturating_sub(10);
        let end = (start + 11).min(value.len());
        let label = if focused {
            format!("› {}", LABELS[index]).cyan().bold()
        } else {
            format!("  {}", LABELS[index]).into()
        };
        let content = if value.is_empty() && !focused {
            Span::raw("请输入").dim()
        } else if !value.is_empty() && app.value(index).is_none() {
            Span::raw(&value[start..end]).light_red()
        } else if focused && app.replace {
            Span::raw(&value[start..end])
                .fg(Color::Black)
                .bg(Color::Cyan)
        } else {
            Span::raw(&value[start..end])
        };
        let y = inner.y + index as u16;
        // 数字和单位之间留两格，第一格可显示末尾的编辑光标。
        let value_x = values.right() - 2 - content.width() as u16;
        let value_area = Rect::new(value_x, y, content.width() as u16, 1);
        for (mut column, text) in [
            (labels, label),
            (value_area, content),
            (units, UNITS[index].dim()),
        ] {
            column.y = y;
            column.height = 1;
            frame.render_widget(Paragraph::new(text), column);
        }
        if focused && (!app.replace || value.is_empty()) {
            frame.set_cursor_position((value_x + (cursor - start) as u16, y));
        }
    }
}
