# sample-laravel-rust

[Laravel for Rust](https://laravel.com/rust)（Beta）で作った、シンプルなTODOアプリのサンプルです。

## できること

- TODOの一覧表示（ID順）
- TODOの追加（タイトル必須、255文字まで）
- 完了／未完了の切り替え、タイトルの変更
- TODOの削除

ログインなどの認証は扱っていません。

## 使っている技術

- バックエンド：Laravel for Rust（`laravel-rust` 0.1）
- フロントエンド：Inertia + React + TypeScript + Tailwind CSS + Vite Plus
- DB：SQLite

## 動作確認した環境

- Windows11 バージョン 25H2
- WSL2（Ubuntu 26.04）
- Rust：rustc 1.100.0
- Node.js：v26.14.0（nvmで入れたLTS版）
- Laravel CLI：0.3.0

## セットアップ

### 1. 必要なもの

- Rust 1.99以上
- Node.js（LTS版）
- Git
- Laravel CLI

Laravel CLIは次のコマンドで入れられます。

```bash
$ curl -fsSL https://laravel.com/install.sh | sh
```

> WSLを使う場合は、Ubuntu側にNode.jsを入れてください。Ubuntu側にないと、Windows側のnpmが呼ばれてインストールに失敗することがあります。

### 2. クローンと依存パッケージのインストール

```bash
$ git clone https://github.com/yutakoo/sample-laravel-rust.git
$ cd sample-laravel-rust
$ npm install
```

### 3. .env の作成

```bash
$ cp .env.example .env
```

`.env` のDB設定を、PostgreSQLからSQLiteに書き換えます（`Cargo.toml` はSQLite用に設定済みです）。

```
# DB_CONNECTION=postgres
# DATABASE_URL=postgres://postgres@127.0.0.1/laravel
DB_CONNECTION=sqlite
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc
```

### 4. マイグレーションと起動

```bash
$ laravel migrate
$ laravel dev
```

ブラウザで http://127.0.0.1:8000/todos を開くと、TODOの一覧画面が表示されます。

## テスト

```bash
$ cargo test
```

一覧・追加・更新・削除のテストは `tests/todos.rs` にあります。

## 主なファイル

```
.
├── database/migrations/
│   └── 2026_12_02_163738_create_todos_table.rs  # todosテーブル
├── resources/js/pages/Todos/
│   └── Index.tsx                                # 一覧画面（React）
├── src/
│   ├── app.rs                                   # ルートやミドルウェアの登録
│   ├── http/handlers/todos.rs                   # 一覧・追加・更新・削除の処理
│   ├── models/todo.rs                           # Todoモデル
│   └── routes/web.rs                            # ルート定義
└── tests/
    └── todos.rs                                 # テスト
```

## ルート

| メソッド | URI | 処理 |
| --- | --- | --- |
| GET | `/todos` | 一覧 |
| POST | `/todos` | 追加 |
| PATCH | `/todos/{todo}` | 更新（完了の切り替え・タイトル変更） |
| DELETE | `/todos/{todo}` | 削除 |

## 参考

- [Laravel for Rust 公式サイト](https://laravel.com/rust)
- [Installation（公式ドキュメント）](https://laravel.com/rust/docs/installation)
- [laravel/rust-framework（GitHub）](https://github.com/laravel/rust-framework)

## ライセンス

[MIT License](LICENSE.md)
