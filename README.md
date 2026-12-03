# NewRust — 일일 스케줄 CLI

터미널에서 오늘의 일정을 관리하는 Rust 프로그램입니다.

## 실행 방법

```bash
cargo run -- list
```

## 명령어

| 명령 | 설명 |
|---|---|
| `cargo run -- add "아침 운동" --at 07:00` | 시간과 함께 일정 추가 (시간은 생략 가능) |
| `cargo run -- list` | 오늘 일정을 시간순으로 보기 |
| `cargo run -- done 2` | 2번 일정 완료 표시 |

일정은 `todos.json` 파일에 저장되어 프로그램을 껐다 켜도 유지됩니다.
