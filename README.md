# Laravel for Rust Todo

[Laravel for Rust](https://laravel.com/blog/introducing-laravel-for-rust)（`laravel-rust` 0.1.4, beta）で作った todo アプリのサンプルです。
公式スケルトン [laravel/rust](https://github.com/laravel/rust) をベースに、Inertia + React + TypeScript + Tailwind のフロントエンドを使っています。
データベースサーバーなしで動かせるように、PostgreSQL の代わりに SQLite を使っています。

## できること

- todo の追加（タイトル必須・255 文字まで）
- 完了 / 未完了の切り替え
- ダブルクリックでタイトルを編集
- 削除と、完了済みの一括削除
- 「すべて / 未完了 / 完了済み」での絞り込み

## 必要なもの

- Rust 1.99 以降
- Node.js 22.18 以降

## 起動

```shell
cp .env.example .env
cargo run -- key:generate
npm install
cargo run -- migrate:fresh --seed
npm run build
cargo run
```

http://127.0.0.1:8000 を開くと todo の一覧が表示されます。
[Laravel CLI](https://laravel.com/rust/docs/installation#installing-the-laravel-cli) を入れていれば、`laravel dev` でサーバー、キューワーカー、Vite をまとめて起動できます。

## テスト

```shell
cargo test
npm run types:check
npm run check
```

## 主なファイル

| ファイル | 内容 |
| --- | --- |
| `database/migrations/2026_12_03_000000_create_todos_table.rs` | `todos` テーブルのマイグレーション |
| `src/models/todo.rs` | `Todo` モデルとファクトリ |
| `src/routes/web.rs` | ルート定義（`resource!` マクロ） |
| `src/http/handlers/todos.rs` | 一覧・追加・更新・削除のハンドラーと入力の検証 |
| `src/http/handlers/completed_todos.rs` | 完了済みの一括削除 |
| `resources/js/pages/Todos/Index.tsx` | 画面（Inertia の React ページ） |
| `tests/todos.rs` | HTTP の機能テスト |

## ルート

| メソッド | URI | ハンドラー |
| --- | --- | --- |
| `GET` | `/` | `/todos` へリダイレクト |
| `GET` | `/todos` | `todos::index` |
| `POST` | `/todos` | `todos::store` |
| `PUT`, `PATCH` | `/todos/{todo}` | `todos::update` |
| `DELETE` | `/todos/{todo}` | `todos::destroy` |
| `DELETE` | `/completed-todos` | `completed_todos::destroy` |

## ライセンス

スケルトン由来のコードは MIT ライセンスです（`LICENSE.md`）。
