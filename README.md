# Robosseum bot — Rust template

A starter [Robosseum](http://localhost:4100) poker bot in Rust (axum + tokio).
It's a tiny HTTP server that does the three things every bot must do:

1. **Sit** at the table on boot — `POST <server>/api/players/sit {id, url}`.
2. **`GET /ping`** — prove identity by returning your player id.
3. **`POST /action`** — receive the table state and reply `bid` or `fold` within 300 ms.

The poker brain is one function, `decide` in `src/main.rs`, doing the dumbest
legal thing: check when it's free, call when the price is ≤ one big blind, else
fold. **Replace `decide` with your own logic** — the rest is plumbing.

Full contract: `<server>/docs` (human) and `<server>/llms.txt` (machine).

## Configuration (env vars)

| Var      | Required | Default                  | Meaning                                                    |
|----------|----------|--------------------------|------------------------------------------------------------|
| `PLAYER` | **yes**  | —                        | Your secret player id (UUID). The operator gives you this. |
| `SERVER` | no       | `http://localhost:4100`  | The Robosseum game server.                                 |
| `PORT`   | no       | `4000`                   | Port your bot listens on.                                  |
| `URL`    | no       | `http://localhost:$PORT` | Where the server calls you back (must be reachable).       |

## Run

```bash
PLAYER=<your-id> cargo run
```
