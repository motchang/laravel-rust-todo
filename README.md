# Laravel for Rust Todo

A sample todo app built with [Laravel for Rust](https://laravel.com/blog/introducing-laravel-for-rust) (`laravel-rust` 0.1.4, beta).
It starts from the official [laravel/rust](https://github.com/laravel/rust) skeleton and uses its Inertia + React + TypeScript + Tailwind frontend.
It uses SQLite instead of PostgreSQL, so it runs without a database server.

## Features

- Add todos (title required, up to 255 characters)
- Mark todos as completed or active
- Double-click a title to edit it
- Delete a todo, or clear every completed todo at once
- Filter by all, active, or completed

## Requirements

- Rust 1.99 or later
- Node.js 22.18 or later

## Getting started

```shell
cp .env.example .env
cargo run -- key:generate
npm install
cargo run -- migrate:fresh --seed
npm run build
cargo run
```

Open http://127.0.0.1:8000 to see the todo list.
If you have the [Laravel CLI](https://laravel.com/rust/docs/installation#installing-the-laravel-cli) installed, `laravel dev` starts the server, a queue worker, and Vite together.

## Testing

```shell
cargo test
npm run types:check
npm run check
```

## Key files

| File | Contents |
| --- | --- |
| `database/migrations/2026_12_03_000000_create_todos_table.rs` | Migration for the `todos` table |
| `src/models/todo.rs` | `Todo` model and factory |
| `src/routes/web.rs` | Routes (registered with the `resource!` macro) |
| `src/http/handlers/todos.rs` | List, create, update, and delete handlers with input validation |
| `src/http/handlers/completed_todos.rs` | Clearing completed todos |
| `resources/js/pages/Todos/Index.tsx` | The page (an Inertia React page) |
| `tests/todos.rs` | HTTP feature tests |

## Routes

| Method | URI | Handler |
| --- | --- | --- |
| `GET` | `/` | Redirects to `/todos` |
| `GET` | `/todos` | `todos::index` |
| `POST` | `/todos` | `todos::store` |
| `PUT`, `PATCH` | `/todos/{todo}` | `todos::update` |
| `DELETE` | `/todos/{todo}` | `todos::destroy` |
| `DELETE` | `/completed-todos` | `completed_todos::destroy` |

## License

Code from the skeleton is licensed under the MIT license (`LICENSE.md`).
