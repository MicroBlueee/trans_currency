use std::io::{self, IsTerminal};
use std::process;

mod calculator;
mod cli;
mod tui;

use calculator::Inputs;
use cli::Command;

fn main() {
    match cli::parse() {
        Command::Calculate(inputs) => {
            let rate = inputs.break_even_rate(inputs.years);
            if !rate.is_finite() || rate <= 0.0 {
                eprintln!("错误: 结果超出计算范围，请检查输入");
                process::exit(1);
            }
            println!("{rate:.4}");
        }
        Command::Interactive(inputs) => run_tui(inputs),
    }
}

fn run_tui(inputs: Option<Inputs>) {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        eprintln!("错误: 交互模式需要在终端中运行");
        process::exit(1);
    }
    if let Err(error) = tui::run(inputs) {
        eprintln!("错误: 终端交互失败（{error}）");
        process::exit(1);
    }
}
