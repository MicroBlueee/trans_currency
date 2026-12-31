use super::result::format_rate;
use crate::calculator::{Inputs, rate_and_change};
use ratatui::{
    Frame,
    layout::{Alignment, Rect},
    style::{Color, Stylize},
    symbols::Marker,
    text::{Line, Span},
    widgets::{Axis, Block, Chart, Dataset, GraphType, Padding, Paragraph},
};

pub(super) fn draw_curve(frame: &mut Frame, area: Rect, inputs: Option<Inputs>, terms: [f64; 4]) {
    let block = Block::bordered()
        .title(" 临界汇率 ")
        .padding(Padding::horizontal(1));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let Some(inputs) = inputs else {
        frame.render_widget(
            Paragraph::new("\n\n\n\n填好左侧参数后显示曲线")
                .centered()
                .dim(),
            inner,
        );
        return;
    };

    let start = inputs.current_rate;
    let Some((end, _)) = rate_and_change(inputs, terms[3]) else {
        frame.render_widget(
            Paragraph::new("\n\n\n\n超出计算范围").centered().yellow(),
            inner,
        );
        return;
    };
    let low = start.min(end);
    let high = start.max(end);
    let ticks = if start == end {
        [
            Line::default(),
            Line::from(format_rate(start)),
            Line::default(),
        ]
    } else {
        [low, low + (high - low) / 2.0, high].map(|rate| Line::from(format_rate(rate)))
    };
    // 每个期限占一格，格内按实际年限插值，3 到 5 年也只占一格。
    let height_at = |years| {
        if low == high {
            0.5
        } else {
            (inputs.break_even_rate(years) - low) / (high - low)
        }
    };
    let mut points = vec![(0.0, height_at(0.0))];
    let mut previous = 0.0;
    let steps = usize::from(inner.width) / terms.len();
    let mut marker_position = 0.0;
    for (index, &term) in terms.iter().enumerate() {
        if previous < inputs.years && inputs.years <= term {
            marker_position = index as f64 + (inputs.years - previous) / (term - previous);
        }
        for step in 1..=steps {
            let t = step as f64 / steps as f64;
            let years = previous + t * (term - previous);
            points.push((index as f64 + t, height_at(years)));
        }
        previous = term;
    }
    // 按所选存期比较到期汇率。两段曲线共用实际到期点，避免在采样点之间断开。
    let marker_height = height_at(inputs.years);
    let split = points.partition_point(|&(x, _)| x < marker_position);
    if points[split].0 != marker_position {
        points.insert(split, (marker_position, marker_height));
    }
    let (left, right) = if start > end {
        (Color::LightBlue, Color::LightRed)
    } else if start < end {
        (Color::LightRed, Color::LightBlue)
    } else {
        (Color::Cyan, Color::Cyan)
    };
    let curve = Dataset::default()
        .graph_type(GraphType::Line)
        .marker(Marker::Braille);
    let label_width = ticks.iter().map(Line::width).max().unwrap_or(0) as u16;
    let plot_left = inner.x + label_width.min(inner.width / 3) + 1;
    let plot_width = inner.right() - plot_left;
    let chart = Chart::new(vec![
        curve.clone().fg(left).data(&points[..=split]),
        curve.fg(right).data(&points[split..]),
    ])
    .x_axis(
        Axis::default()
            .bounds([0.0, terms.len() as f64])
            .labels(["", ""])
            .dark_gray(),
    )
    .y_axis(
        Axis::default()
            .bounds([0.0, 1.0])
            .labels(ticks)
            .labels_alignment(Alignment::Right)
            .dark_gray(),
    );
    frame.render_widget(chart, inner);

    // 手动对齐横轴刻度和曲线采样点，避免图表组件按标签宽度偏移刻度。
    let column = |position: f64| {
        plot_left + (position / terms.len() as f64 * f64::from(plot_width - 1)).round() as u16
    };
    let bottom = inner.bottom() - 1;
    frame.render_widget(Span::raw("起存"), Rect::new(plot_left - 2, bottom, 4, 1));
    for (i, &term) in terms.iter().enumerate() {
        let x = column((i + 1) as f64);
        let mut label = match term {
            0.5 => Span::raw("半年"),
            _ if term < 100.0 => Span::raw(format!("{term}年")),
            _ if term < 10000.0 => Span::raw(format!("{term}")),
            _ => Span::raw(format!("{}档", i + 1)),
        };
        if term == inputs.years {
            label = label.light_yellow().bold();
        }
        let width = label.width() as u16;
        frame.render_widget(label, Rect::new(x - width / 2, bottom, width, 1));
    }
    let y = inner.y + ((1.0 - marker_height) * f64::from(inner.height - 3)).round() as u16;
    frame.render_widget(
        Span::raw("●").light_yellow(),
        Rect::new(column(marker_position), y, 1, 1),
    );
}
