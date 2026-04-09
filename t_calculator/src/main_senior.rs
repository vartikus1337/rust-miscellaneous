use chrono::Utc;
use std::{fmt, io};

// 1. Создаем Enum для операций.
// Теперь логика "что делать" привязана к самому действию.
#[derive(Debug)]
enum Action {
    Add, Sub, Mul, Div,
}

impl Action {
    fn from_str(s: &str) -> Option<Self> {
        match s.trim() {
            "+" => Some(Action::Add),
            "-" => Some(Action::Sub),
            "*" => Some(Action::Mul),
            "/" => Some(Action::Div),
            _ => None,
        }
    }

    fn perform(&self, v1: f32, v2: f32) -> f32 {
        match self {
            Action::Add => v1 + v2,
            Action::Sub => v1 - v2,
            Action::Mul => v1 * v2,
            Action::Div => v1 / v2,
        }
    }

    fn as_char(&self) -> char {
        match self {
            Action::Add => '+',
            Action::Sub => '-',
            Action::Mul => '*',
            Action::Div => '/',
        }
    }
}

struct HistoryTemp {
    value1: f32,
    value2: f32,
    action: Action, // Храним Enum
    result: f32,
    time: String,
}

impl fmt::Display for HistoryTemp {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "[{}] {:.2} {} {:.2} = {:.2}",
            self.time, self.value1, self.action.as_char(), self.value2, self.result
        )
    }
}

fn main() {
    let mut history: Vec<HistoryTemp> = Vec::new();

    println!("Calculator: <val1>, <val2>, <action> | 'e' - exit, 'h' - history");

    loop {
        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() { continue; }

        let input = input.trim();

        match input {
            "e" => break,
            "h" => {
                show_history(&history);
                continue;
            }
            _ => {}
        }

        // 2. Выносим парсинг в отдельную логику
        if let Some(entry) = parse_and_calculate(input) {
            println!("Result: {}", entry.result);
            history.push(entry);
        } else {
            println!("Invalid input. Example: 10, 5, +");
        }
    }
}

fn parse_and_calculate(input: &str) -> Option<HistoryTemp> {
    let parts: Vec<&str> = input.split(',').map(|s| s.trim()).collect();

    if parts.len() != 3 { return None; }

    let v1 = parts[0].parse::<f32>().ok()?;
    let v2 = parts[1].parse::<f32>().ok()?;
    let action = Action::from_str(parts[2])?;

    let result = action.perform(v1, v2);

    Some(HistoryTemp {
        value1: v1,
        value2: v2,
        action,
        result,
        time: Utc::now().format("%H:%M:%S").to_string(),
    })
}

fn show_history(history: &[HistoryTemp]) {
    println!("=============== HISTORY ===============");
    if history.is_empty() {
        println!("Empty");
    }
    for (i, entry) in history.iter().enumerate() {
        println!("{}. {}", i + 1, entry);
    }
    println!("=======================================");
}