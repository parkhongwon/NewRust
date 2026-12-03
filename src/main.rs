use axum::{
    extract::State,
    response::{Html, Redirect},
    routing::{get, post},
    Form, Router,
};
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs;
use std::sync::{Arc, Mutex};

const TODO_FILE: &str = "todos.json";

#[derive(Parser)]
#[command(name = "todo", about = "일일 스케줄 CLI + 웹")]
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
    Serve,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

fn is_valid_time(s: &str) -> bool {
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() != 2 {
        return false;
    }
    match (parts[0].parse::<u32>(), parts[1].parse::<u32>()) {
        (Ok(h), Ok(m)) => h < 24 && m < 60,
        _ => false,
    }
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Serve => start_server().await,
        Commands::Add { task, at } => {
            if let Some(time) = &at {
                if !is_valid_time(time) {
                    println!("시간 형식은 HH:MM 이어야 합니다. 예: --at 14:30");
                    return;
                }
            }
            let mut todos = load_todos();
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
        Commands::List => {
            let todos = load_todos();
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
        Commands::Done { id } => {
            let mut todos = load_todos();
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
    }
}

#[derive(Clone)]
struct AppState {
    todos: Arc<Mutex<Vec<Todo>>>,
}

async fn start_server() {
    let state = AppState {
        todos: Arc::new(Mutex::new(load_todos())),
    };

    let app = Router::new()
        .route("/", get(index))
        .route("/add", post(add))
        .route("/done", post(done))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("포트 3000 열기 실패");
    println!("브라우저에서 http://localhost:3000 열기 (종료: Ctrl+C)");
    axum::serve(listener, app).await.unwrap();
}

async fn index(State(state): State<AppState>) -> Html<String> {
    let todos = state.todos.lock().unwrap();
    let mut sorted: Vec<Todo> = todos.clone();
    sorted.sort_by_key(|t| (t.at.clone().unwrap_or_else(|| "99:99".to_string()), t.id));
    drop(todos);
    Html(render_page(&sorted))
}

#[derive(Deserialize)]
struct AddForm {
    task: String,
    at: Option<String>,
}

async fn add(State(state): State<AppState>, Form(form): Form<AddForm>) -> Redirect {
    let task = form.task.trim().to_string();
    let at = form
        .at
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    if task.is_empty() {
        return Redirect::to("/");
    }
    if let Some(time) = &at {
        if !is_valid_time(time) {
            return Redirect::to("/");
        }
    }

    let mut todos = state.todos.lock().unwrap();
    let id = todos.iter().map(|t| t.id).max().unwrap_or(0) + 1;
    todos.push(Todo {
        id,
        task,
        at,
        done: false,
    });
    save_todos(&todos);
    Redirect::to("/")
}

#[derive(Deserialize)]
struct DoneForm {
    id: usize,
}

async fn done(State(state): State<AppState>, Form(form): Form<DoneForm>) -> Redirect {
    let mut todos = state.todos.lock().unwrap();
    if let Some(todo) = todos.iter_mut().find(|t| t.id == form.id) {
        todo.done = true;
        save_todos(&todos);
    }
    Redirect::to("/")
}

fn render_page(todos: &[Todo]) -> String {
    let mut rows = String::new();
    for todo in todos {
        let time = match &todo.at {
            Some(t) => escape_html(t),
            None => "—".to_string(),
        };
        let class = if todo.done { "done" } else { "pending" };
        let button = if todo.done {
            String::new()
        } else {
            format!(
                r#"<form method="post" action="/done" class="inline">
                        <input type="hidden" name="id" value="{}">
                        <button type="submit" class="btn-done">완료</button>
                    </form>"#,
                todo.id
            )
        };
        rows.push_str(&format!(
            r#"<li class="{}">
                    <span class="time">{}</span>
                    <span class="task">{}</span>
                    {}
                </li>"#,
            class,
            time,
            escape_html(&todo.task),
            button
        ));
    }

    let empty_note = if todos.is_empty() {
        r#"<p class="empty">오늘 일정이 없습니다. 아래에서 추가해보세요!</p>"#
    } else {
        ""
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="ko">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>오늘의 일정</title>
    <style>
        * {{ box-sizing: border-box; margin: 0; padding: 0; }}
        body {{
            font-family: -apple-system, "Malgun Gothic", sans-serif;
            background:
                radial-gradient(1200px 600px at 80% -10%, rgba(120, 90, 255, 0.25), transparent 60%),
                radial-gradient(900px 500px at -10% 110%, rgba(79, 110, 247, 0.18), transparent 60%),
                linear-gradient(160deg, #14152b 0%, #1a1b2e 50%, #241a3f 100%);
            background-attachment: fixed;
            color: #eee;
            display: flex;
            justify-content: center;
            padding: 40px 16px;
            min-height: 100vh;
        }}
        .wrap {{
            width: 100%; max-width: 560px;
            background: rgba(30, 32, 55, 0.55);
            border: 1px solid rgba(255, 255, 255, 0.08);
            border-radius: 20px;
            padding: 28px 24px;
            box-shadow: 0 20px 60px rgba(0, 0, 0, 0.45);
            backdrop-filter: blur(10px);
            height: fit-content;
        }}
        h1 {{
            font-size: 24px; margin-bottom: 20px;
            background: linear-gradient(90deg, #fff, #8fa3ff);
            -webkit-background-clip: text;
            background-clip: text;
            color: transparent;
        }}
        form.add {{
            display: flex; gap: 8px; margin-bottom: 24px;
        }}
        form.add input[type="text"] {{
            flex: 1; padding: 10px 12px; border-radius: 10px;
            border: 1px solid rgba(255, 255, 255, 0.12);
            background: rgba(255, 255, 255, 0.06); color: #eee;
            font-size: 15px; transition: border-color 0.2s;
        }}
        form.add input[type="text"]:focus {{
            outline: none; border-color: #4f6ef7;
        }}
        form.add input[name="at"] {{ flex: 0 0 100px; text-align: center; }}
        form.add button {{
            padding: 10px 18px; border: none; border-radius: 10px;
            background: linear-gradient(135deg, #4f6ef7, #7b5cff);
            color: white; font-size: 15px; cursor: pointer;
            transition: transform 0.15s, box-shadow 0.15s;
        }}
        form.add button:hover {{
            transform: translateY(-1px);
            box-shadow: 0 6px 18px rgba(79, 110, 247, 0.4);
        }}
        ul {{ list-style: none; }}
        li {{
            display: flex; align-items: center; gap: 12px;
            padding: 12px 14px; margin-bottom: 8px;
            background: rgba(255, 255, 255, 0.05);
            border: 1px solid rgba(255, 255, 255, 0.06);
            border-radius: 12px;
            transition: background 0.2s;
        }}
        li:hover {{ background: rgba(255, 255, 255, 0.09); }}
        li.done .task {{ text-decoration: line-through; color: #777; }}
        .time {{
            color: #8fa3ff; font-weight: 600; min-width: 48px;
            font-variant-numeric: tabular-nums;
        }}
        .task {{ flex: 1; }}
        .inline {{ display: inline; }}
        .btn-done {{
            padding: 6px 12px; border: none; border-radius: 8px;
            background: linear-gradient(135deg, #2f9e63, #37c47a);
            color: white; cursor: pointer;
            transition: transform 0.15s;
        }}
        .btn-done:hover {{ transform: translateY(-1px); }}
        .empty {{ color: #999; padding: 20px 0; text-align: center; }}
    </style>
</head>
<body>
    <div class="wrap">
        <h1>📅 오늘의 일정</h1>
        <form class="add" method="post" action="/add">
            <input type="text" name="task" placeholder="할 일 입력" required>
            <input type="text" name="at" placeholder="07:00">
            <button type="submit">추가</button>
        </form>
        {empty_note}
        <ul>{rows}</ul>
    </div>
</body>
</html>"#,
        empty_note = empty_note,
        rows = rows
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{to_bytes, Body};
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    fn test_app() -> Router {
        let state = AppState {
            todos: Arc::new(Mutex::new(vec![])),
        };
        Router::new()
            .route("/", get(index))
            .route("/add", post(add))
            .route("/done", post(done))
            .with_state(state)
    }

    #[tokio::test]
    async fn add_then_view_then_done() {
        let app = test_app();

        let res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/add")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from("task=%EC%9B%B9+%ED%85%8C%EC%8A%A4%ED%8A%B8&at=14%3A00"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::SEE_OTHER);

        let res = app
            .clone()
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        let body = to_bytes(res.into_body(), 100_000).await.unwrap();
        let html = String::from_utf8(body.to_vec()).unwrap();
        assert!(html.contains("웹 테스트"));
        assert!(html.contains("14:00"));

        let res = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/done")
                    .header("content-type", "application/x-www-form-urlencoded")
                    .body(Body::from("id=1"))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::SEE_OTHER);
    }
}
