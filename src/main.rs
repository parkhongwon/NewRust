use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs;

const TODO_FILE: &str = "todos.json";

#[derive(Parser)]
#[command(name = "todo", about = "간단한 할 일 관리 CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add { task: String },
    List,
}

#[derive(Debug, Serialize, Deserialize)]
struct Todo {
    id: usize,
    task: String,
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
        Commands::Add { task } => {
            let id = todos.len() + 1;
            println!("추가됨: [{}] {}", id, task);
            todos.push(Todo {
                id,
                task,
                done: false,
            });
            save_todos(&todos);
        }
        Commands::List => {
            if todos.is_empty() {
                println!("할 일이 없습니다.");
            } else {
                for todo in &todos {
                    let mark = if todo.done { "x" } else { " " };
                    println!("[{}] {}. {}", mark, todo.id, todo.task);
                }
            }
        }
    }
}
