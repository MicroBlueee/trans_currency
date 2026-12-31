use crate::calculator::{
    Inputs, NumberKind,
    NumberKind::{InterestPercent, Positive},
};
use std::env;
use std::io::{self, IsTerminal};
use std::process;

pub enum Command {
    Calculate(Inputs),
    Interactive(Option<Inputs>),
}

fn print_usage() {
    eprintln!("交互模式: trans [--tui]");
    eprintln!("预填参数: trans --tui <当前汇率> <外币利率%> [人民币利率%] [年限]");
    eprintln!(
        "用法: trans <当前汇率> <外币利率%> [人民币利率%] [年限] [-c <人民币利率%>] [-y <年限>]"
    );
    eprintln!("当前汇率和年限须大于 0，两种年利率均须大于 -100%。");
    eprintln!("示例:");
    eprintln!("  trans 6.72 -0.1 1.7        # 外币年利率 -0.1%，人民币年利率 1.7%");
    eprintln!("  trans 6.70 3.3             # 默认人民币利率 0%，1 年");
    eprintln!("  trans 6.70 3.3 2.0         # 按顺序指定人民币利率 2.0%，默认 1 年");
    eprintln!("  trans 6.70 3.3 2.0 3       # 按顺序指定人民币利率 2.0%，3 年");
    eprintln!("  trans 6.70 3.3 -y 3        # 跳过人民币利率（默认 0%），直接指定 3 年");
    eprintln!("  trans 6.70 3.3 -y 3 -c 2.0 # 不按顺序，用参数显式指定");
}

fn parse_f64(val: &str, name: &str, kind: NumberKind) -> f64 {
    match kind.parse(val) {
        Some(number) => number,
        None => {
            eprintln!("错误: 无效的{name} '{val}'，{}", kind.requirement());
            process::exit(1);
        }
    }
}

pub fn parse() -> Command {
    let mut args = env::args().skip(1).peekable();
    if args.peek().is_none() {
        if io::stdin().is_terminal() && io::stdout().is_terminal() {
            return Command::Interactive(None);
        }
        print_usage();
        process::exit(1);
    }

    let mut interactive = false;
    let mut positional = Vec::new();
    let mut cny_flag: Option<f64> = None;
    let mut years_flag: Option<f64> = None;

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_usage();
                process::exit(0);
            }
            "--tui" => interactive = true,
            "-c" | "--cny" => {
                let val = args.next().unwrap_or_else(|| {
                    eprintln!("错误: {} 后需要跟一个利率数值", arg);
                    process::exit(1);
                });
                cny_flag = Some(parse_f64(&val, "人民币利率", InterestPercent));
            }
            "-y" | "--years" => {
                let val = args.next().unwrap_or_else(|| {
                    eprintln!("错误: {} 后需要跟一个年限数值", arg);
                    process::exit(1);
                });
                years_flag = Some(parse_f64(&val, "年限", Positive));
            }
            _ if arg.starts_with('-') && arg.parse::<f64>().is_err() => {
                eprintln!("错误: 未知参数 '{}'", arg);
                print_usage();
                process::exit(1);
            }
            _ => positional.push(arg),
        }
    }

    if interactive && positional.is_empty() && cny_flag.is_none() && years_flag.is_none() {
        return Command::Interactive(None);
    }

    if !(2..=4).contains(&positional.len()) {
        print_usage();
        process::exit(1);
    }

    let current_rate = parse_f64(&positional[0], "当前汇率", Positive);
    let fx_rate_percent = parse_f64(&positional[1], "外币利率", InterestPercent);

    let cny_rate_percent = match (positional.get(2), cny_flag) {
        (Some(_), Some(_)) => {
            eprintln!("错误: 不能同时通过位置参数和 -c/--cny 指定人民币利率");
            process::exit(1);
        }
        (Some(val), None) => parse_f64(val, "人民币利率", InterestPercent),
        (None, Some(val)) => val,
        (None, None) => 0.0,
    };

    let years = match (positional.get(3), years_flag) {
        (Some(_), Some(_)) => {
            eprintln!("错误: 不能同时通过位置参数和 -y/--years 指定年限");
            process::exit(1);
        }
        (Some(val), None) => parse_f64(val, "年限", Positive),
        (None, Some(val)) => val,
        (None, None) => 1.0,
    };

    let inputs = Inputs {
        current_rate,
        fx_rate_percent,
        cny_rate_percent,
        years,
    };
    if interactive {
        Command::Interactive(Some(inputs))
    } else {
        Command::Calculate(inputs)
    }
}
