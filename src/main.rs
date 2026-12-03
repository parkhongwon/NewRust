use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs;

const TODO_FILE: &str = "todos.json";

#[derive(Parser)]
#[command(name = "todo", about = "일일 스케줄 관리 CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add {
        task: String,
        #[arg(short, long)]
        at: Option<String>,
    },
    List,
    Done { id: usize },
}

#[derive(Debug, Serialize, Deserialize)]
struct Todo {
    id: usize,
    task: String,
    at: Option<String>,
    done: bool,
}

fn load_todos() -> Vec<Todo> {
    match fs::read_to_string(TODO_FILE) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

fn save_todos(todos: &[Todo]) {
    let text = serde_json::to_string_pretty(todos).expect("JSON 변환 실패");
    fs::write(TODO_FILE, text).expect("파일 쓰기 실패");
}

fn main() {
    let cli = Cli::parse();

    let mut todos = load_todos();

    match cli.command {
        Commands::Add { task, at } => {
            if let Some(time) = &at {
                if !is_valid_time(time) {
                    println!("시간 형식은 HH:MM 이어야 합니다. 예: --at 14:30");
                    return;
                }
            }
            let id = todos.iter().map(|t| t.id).max().unwrap_or(0) + 1;
            todos.push(Todo {
                id,
                task,
                at,
                done: false,
            });
            save_todos(&todos);
            println!("추가됨: [{}] {}", id, todos.last().unwrap().task);
        }
        Commands::Done { id } => {
            let task = {
                match todos.iter_mut().find(|t| t.id == id) {
                    Some(todo) => {
                        todo.done = true;
                        todo.task.clone()
                    }
                    None => {
                        println!("{}번 일정이 없습니다.", id);
                        return;
                    }
                }
            };
            save_todos(&todos);
            println!("완료! ✓ {}", task);
        }
        Commands::List => {
            if todos.is_empty() {
                println!("오늘 일정이 없습니다.");
                return;
            }
            let mut sorted: Vec<&Todo> = todos.iter().collect();
            sorted.sort_by_key(|t| (t.at.clone().unwrap_or_else(|| "99:99".to_string()), t.id));
            println!("📅 오늘의 일정");
            println!("--------------");
            for todo in &sorted {
                let mark = if todo.done { "✓" } else { " " };
                match &todo.at {
                    Some(time) => println!("[{}] {:>5}  {}. {}", mark, time, todo.id, todo.task),
                    None => println!("[{}]      ?  {}. {}", mark, todo.id, todo.task),
                }
            }
        }
    }
}

fn is_valid_time(s: &str) -> bool {
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() != 2 {
        return false;
    }
    let hour: Result<u32, _> = parts[0].parse();
    let minute: Result<u32, _> = parts[1].parse();
    match (hour, minute) {
        (Ok(h), Ok(m)) => h < 24 && m < 60,
        _ => false,
    }
}
