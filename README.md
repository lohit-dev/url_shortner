# url_shortner

A simple URL shortener API built with Rust and Axum.

## Configuration

Create a `Settings.toml` in the project root (or run from the directory that contains it):

```toml
port = 6969
base_url = "http://localhost:6969"
```

## Run

```bash
cargo run
```

## API

| Method | Path       | Description                                          |
| ------ | ---------- | ---------------------------------------------------- |
| GET    | `/health`  | Health check. Returns `OK`.                          |
| POST   | `/shorten` | Create a short link. Body: `{"url": "https://..."}`. |
| GET    | `/{code}`  | Redirect to the long URL (307).                      |

## Examples

**Create a short link:**

```bash
curl -X POST http://localhost:6969/shorten \
  -H "Content-Type: application/json" \
  -d '{"url":"https://example.com"}'
```

**Follow a short link (redirect):**

```bash
curl -L http://localhost:6969/YourShortCode
```

Links are stored in memory and are lost when the server restarts.
