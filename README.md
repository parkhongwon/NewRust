# NewRust — 일일 스케줄 CLI + 웹

터미널과 브라우저에서 오늘의 일정을 관리하는 Rust 프로그램입니다.

## 실행 방법

```bash
cargo run -- list
cargo run -- serve
```

## 명령어

| 명령 | 설명 |
|---|---|
| `cargo run -- add "아침 운동" --at 07:00` | 시간과 함께 일정 추가 (시간은 생략 가능) |
| `cargo run -- list` | 오늘 일정을 시간순으로 보기 |
| `cargo run -- done 2` | 2번 일정 완료 표시 |
| `cargo run -- serve` | 웹 서버 실행 → http://localhost:3000 에서 브라우저로 관리 |

## 웹 버전

`serve` 실행 후 브라우저에서 http://localhost:3000 을 열면:

- 일정 입력란에 할 일과 시간(HH:MM)을 넣고 추가
- 각 일정 옆의 "완료" 버튼으로 체크
- 다크 테마로 보기 좋게 표시

일정은 `todos.json` 파일에 저장되어 프로그램을 껐다 켜도 유지됩니다.
(웹 서버는 실행 중인 동안의 메모리를 기준으로 하며, 추가/완료 시 파일에 즉시 저장됩니다.)

## 테스트

```bash
cargo test
```
