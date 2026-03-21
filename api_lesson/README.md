# api_lesson

Axum + SQLx で作る Todo API

## セットアップ

```bash
cargo run
```

サーバーが `http://127.0.0.1:8080` で起動します。

## API 操作手順

### 1. Todo を作成する (POST)

```bash
curl -X POST http://127.0.0.1:8080/todos \
  -H "Content-Type: application/json" \
  -d '{"title": "買い物に行く"}'
```

レスポンス例:

```json
{ "id": 1, "title": "買い物に行く" }
```

### 2. Todo 一覧を取得する (GET)

```bash
curl http://127.0.0.1:8080/todos
```

レスポンス例:

```json
[{ "id": 1, "title": "買い物に行く" }]
```

### 3. Todo を更新する (PUT)

```bash
curl -X PUT http://127.0.0.1:8080/todos \
  -H "Content-Type: application/json" \
  -d '{"id": 1, "title": "買い物に行った"}'
```

レスポンス例:

```json
{ "id": 1, "title": "買い物に行った" }
```

### 4. Todo を削除する (DELETE)

```bash
curl -X DELETE http://127.0.0.1:8080/todos \
  -H "Content-Type: application/json" \
  -d '{"id": 1}'
```

成功時は `200 OK` が返ります（レスポンスボディなし）。
