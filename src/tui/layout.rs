use super::{
    app::App,
    chart::draw_curve,
    comparison::{comparison_terms, draw_comparison},
    input::{LABELS, draw_form},
    result::draw_result,
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::Stylize,
    widgets::{Block, Paragraph},
};

pub(super) fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    if area.width < 44 || area.height < 16 {
        frame.render_widget(Paragraph::new("请将窗口放大至 44 × 16\nEsc / Q 退出"), area);
        return;
    }

    let wide = area.width >= 76;
    let show_comparison = area.height >= 23;
    let [header, top, comparison, footer, _] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Length(12),
        Constraint::Length(if show_comparison { 7 } else { 0 }),
        Constraint::Length(2),
        Constraint::Min(0),
    ])
    .areas(area);
    frame.render_widget(
        Paragraph::new(" 外币存款 · 汇率平衡计算器".bold().cyan()),
        header,
    );

    let inputs = app.inputs();
    let terms = comparison_terms(inputs.map_or(1.0, |value| value.years));
    let left = if wide {
        let [left, right] = Layout::horizontal([
            Constraint::Length((area.width / 2).clamp(40, 50)),
            Constraint::Min(0),
        ])
        .spacing(1)
        .areas(top);
        draw_curve(frame, right, inputs, terms);
        left
    } else {
        top
    };
    let [form, result] = Layout::vertical([Constraint::Length(6); 2]).areas(left);
    draw_form(frame, form, app);

    let block = Block::bordered().title(" 到期结果 ");
    let inner = block.inner(result);
    frame.render_widget(block, result);
    match inputs {
        Some(inputs) => draw_result(frame, inner, inputs),
        None => {
            let index = (0..app.fields.len())
                .find(|&index| app.value(index).is_none())
                .unwrap();
            let requirement = if matches!(index, 0 | 3) {
                "须大于 0"
            } else {
                "须为非负数"
            };
            frame.render_widget(
                Paragraph::new(format!(" {}{requirement}", LABELS[index])).yellow(),
                inner,
            );
        }
    }

    if show_comparison {
        draw_comparison(frame, comparison, inputs, terms);
    }

    let shortcuts = if wide {
        " Tab / Shift+Tab 切换   ↑↓ 微调   ←→ 移动光标   R 重置   Esc / Q 退出"
    } else {
        " Tab / Shift+Tab 切换   ↑↓ 微调\n R 重置   Esc / Q 退出"
    };
    frame.render_widget(Paragraph::new(shortcuts).dim(), footer);
}
