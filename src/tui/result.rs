use crate::calculator::{Inputs, rate_and_change};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::Line,
    widgets::Paragraph,
};

pub(super) fn draw_result(frame: &mut Frame, area: Rect, inputs: Inputs) {
    let Some((rate, change)) = rate_and_change(inputs, inputs.years) else {
        frame.render_widget(
            Paragraph::new(" 结果超出计算范围，请检查输入").yellow(),
            area,
        );
        return;
    };
    let movement = if change < 0.0 {
        "汇率可下跌"
    } else if change > 0.0 {
        "汇率需上涨"
    } else {
        "汇率无需变动"
    };
    let [left, right] = Layout::horizontal([Constraint::Fill(1); 2]).areas(area);
    let percent = format_percent(change.abs());
    for (column, title, value, legend) in [
        (
            left,
            "盈亏平衡汇率",
            format_rate(rate),
            "━ 外币收益高".light_blue(),
        ),
        (
            right,
            movement,
            percent.trim_start_matches('+').to_owned(),
            "━ 人民币收益高".light_red(),
        ),
    ] {
        let lines = vec![
            Line::from(title),
            Line::from(value.cyan().bold()),
            Line::default(),
            Line::from(legend),
        ];
        frame.render_widget(Paragraph::new(lines).centered(), column);
    }
}

pub(super) fn format_rate(rate: f64) -> String {
    if (0.0001..1_000_000.0).contains(&rate) {
        format!("{rate:.4}")
    } else {
        format!("{rate:.4e}")
    }
}

pub(super) fn format_percent(change: f64) -> String {
    if change.abs() < 100_000.0 {
        format!("{change:+.2}%")
    } else {
        format!("{change:+.2e}%")
    }
}
