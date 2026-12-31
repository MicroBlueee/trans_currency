#[derive(Clone, Copy)]
pub struct Inputs {
    pub current_rate: f64,
    pub fx_rate_percent: f64,
    pub cny_rate_percent: f64,
    pub years: f64,
}

impl Inputs {
    pub fn break_even_rate(&self, years: f64) -> f64 {
        // 先加 100，避免接近 -100% 时先除再加造成精度损失。
        let ratio = (100.0 + self.cny_rate_percent) / (100.0 + self.fx_rate_percent);
        self.current_rate * ratio.powf(years)
    }
}

pub fn rate_and_change(inputs: Inputs, years: f64) -> Option<(f64, f64)> {
    let rate = inputs.break_even_rate(years);
    let change = (rate / inputs.current_rate - 1.0) * 100.0;
    (rate > 0.0 && rate.is_finite() && change.is_finite()).then_some((rate, change))
}

#[derive(Clone, Copy)]
pub enum NumberKind {
    Positive,
    InterestPercent,
}

impl NumberKind {
    pub fn parse(self, value: &str) -> Option<f64> {
        let number = value.trim().parse::<f64>().ok()?;
        let lower_bound = match self {
            Self::Positive => 0.0,
            Self::InterestPercent => -100.0,
        };
        (number.is_finite() && number > lower_bound).then_some(number)
    }

    pub fn requirement(self) -> &'static str {
        match self {
            Self::Positive => "须大于 0",
            Self::InterestPercent => "须大于 -100%",
        }
    }
}
