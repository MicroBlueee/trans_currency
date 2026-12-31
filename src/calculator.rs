#[derive(Clone, Copy)]
pub struct Inputs {
    pub current_rate: f64,
    pub fx_rate_percent: f64,
    pub cny_rate_percent: f64,
    pub years: f64,
}

impl Inputs {
    pub fn break_even_rate(&self, years: f64) -> f64 {
        let ratio = (1.0 + self.cny_rate_percent / 100.0) / (1.0 + self.fx_rate_percent / 100.0);
        self.current_rate * ratio.powf(years)
    }
}

pub fn rate_and_change(inputs: Inputs, years: f64) -> Option<(f64, f64)> {
    let rate = inputs.break_even_rate(years);
    let change = (rate / inputs.current_rate - 1.0) * 100.0;
    (rate > 0.0 && rate.is_finite() && change.is_finite()).then_some((rate, change))
}

pub fn parse_number(value: &str, must_be_positive: bool) -> Option<f64> {
    let number = value.trim().parse::<f64>().ok()?;
    let valid_range = if must_be_positive {
        number > 0.0
    } else {
        number >= 0.0
    };
    (number.is_finite() && valid_range).then_some(number)
}
