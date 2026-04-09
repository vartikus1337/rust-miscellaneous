use chrono::Utc;
use std::{fmt, io};

struct HistoryTemp {
    value1: f32,
    value2: f32,
    action: char,
    result: f32,
    time: String,
}

impl fmt::Display for HistoryTemp {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "Time: {}, Task: {}{}{}={}",
            self.time, self.value1, self.action, self.value2, self.result
        )
    }
}

fn main() {
    let mut history: Vec<HistoryTemp> = Vec::new();

    println!("Calculator, press e - to exit, h - show history, ");

    loop {
        let mut input = String::new();
        let result: f32;

        println!("1 value, 2 value, action (+,-,*,/)");

        io::stdin()
            .read_line(&mut input)
            .expect("Error in readline");

        let mut iter = input.split(',').into_iter();

        if input.contains('e') {
            break;
        }

        if input.contains('h') {
            println!("=============== HISTORY ===================");
            for (i, temp) in history.iter().enumerate() {
                println!("{}. {}", i + 1, temp);
            }
            println!("=============== END HISTORY ===============");
            continue;
        }

        let (Some(value1), Some(value2), Some(action), None) =
            (iter.next(), iter.next(), iter.next(), iter.next())
        else {
            println!("Incorrect input data! Format: 10.5, 2, +");
            continue;
        };

        let value1: f32 = match value1.trim().parse() {
            Ok(val) => val,
            Err(e) => {
                println!("Error parse value1, {}", e);
                continue;
            }
        };

        let value2: f32 = match value2.trim().parse() {
            Ok(val) => val,
            Err(e) => {
                println!("Error parse value2, {}", e);
                continue;
            }
        };

        match action.trim() {
            "+" => result = value1 + value2,
            "-" => result = value1 - value2,
            "*" => result = value1 * value2,
            "/" => result = value1 / value2,
            _ => {
                println!("Unknown action: {}", action);
                continue;
            }
        }

        println!("Result: {}", result);

        history.push(HistoryTemp {
            value1,
            value2,
            action: action.trim().chars().next().unwrap_or('?'),
            result,
            time: Utc::now().format("%Y-%m-%d_%H:%M:%S").to_string(),
        });
    }
}
