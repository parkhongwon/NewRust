use clap::{Parser, Subcommand};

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

#[derive(Debug)]
struct Todo {
    id: usize,
    task: String,
    done: bool,
}

fn main() {
    let cli = Cli::parse();

    let mut todos: Vec<Todo> = Vec::new();

    match cli.command {
        Commands::Add { task } => {
            let id = todos.len() + 1;
            println!("추가됨: [{}] {}", id, task);
            todos.push(Todo {
                id,
                task,
                done: false,
            });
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
