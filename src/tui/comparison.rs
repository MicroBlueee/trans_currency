use super::result::{format_percent, format_rate};
use crate::calculator::{Inputs, rate_and_change};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    text::Line,
    widgets::{Block, Paragraph},
};

pub(super) fn comparison_terms(years: f64) -> [f64; 4] {
    if years <= 2.0 {
        [0.5, 1.0, 2.0, 3.0]
    } else if years <= 3.0 {
        [1.0, 2.0, 3.0, 5.0]
    } else if years <= 5.0 {
        [2.0, 3.0, 5.0, 7.0]
    } else {
        // 长期保留约一半存期作为参照，另外三档围绕输入年限展开。
        let center = (years - 0.5).ceil().max(6.0);
        let step = (center / 5.0).round();
        [(center / 2.0).floor(), center - step, center, center + step]
    }
}

fn nearest_term(terms: &[f64; 4], years: f64) -> f64 {
    // 正好落在两个期限的中点时，优先较短的期限。
    for pair in terms.windows(2) {
        if years <= pair[0] + (pair[1] - pair[0]) / 2.0 {
            return pair[0];
        }
    }
    terms[3]
}

pub(super) fn draw_comparison(
    frame: &mut Frame,
    area: Rect,
    inputs: Option<Inputs>,
    terms: [f64; 4],
) {
    let mut block = Block::bordered().title(" 期限对比 ");
    let nearest = inputs.map(|value| nearest_term(&terms, value.years));
    if let Some(nearest) = nearest {
        block = block
            .title(Line::from(format!(" 最近期限 {nearest} 年 ").light_yellow()).right_aligned());
    }
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let [numbers, bars] =
        Layout::horizontal([Constraint::Length(41), Constraint::Min(0)]).areas(inner);
    frame.render_widget(
        Paragraph::new(" 期限          临界汇率       相对当前").dim(),
        numbers,
    );
    let show_bars = bars.width >= 12;
    if show_bars {
        frame.render_widget(Paragraph::new("变动幅度").dim(), bars);
    }
    let Some(inputs) = inputs else { return };
    let terms = terms.map(|years| (years, rate_and_change(inputs, years)));
    let max_change = terms
        .iter()
        .filter_map(|(_, result)| result.map(|(_, change)| change.abs()))
        .fold(0.0, f64::max);
    for (index, (years, result)) in terms.into_iter().enumerate() {
        let y = inner.y + 1 + index as u16;
        let row = Rect::new(numbers.x, y, numbers.width, 1);
        let Some((rate, change)) = result else {
            frame.render_widget(
                Paragraph::new(format!(" {years} 年             超出计算范围")),
                row,
            );
            continue;
        };
        let line = format!(
            " {:<7} {:>12}    {:>11}",
            format!("{years} 年"),
            format_rate(rate),
            format_percent(change)
        );
        let selected = Some(years) == nearest;
        frame.render_widget(
            Paragraph::new(if selected {
                line.light_yellow().bold()
            } else {
                line.into()
            }),
            row,
        );
        if show_bars && max_change > 0.0 {
            let width = (change.abs() / max_change * f64::from(bars.width - 1)).round() as usize;
            let bar = "━".repeat(width);
            let bar = if selected {
                bar.light_yellow().bold()
            } else {
                bar.dim()
            };
            frame.render_widget(Paragraph::new(bar), Rect::new(bars.x, y, bars.width, 1));
        }
    }
}
