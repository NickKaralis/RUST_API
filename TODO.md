# TODO

## Build blockers (must fix first)
- [X] Fix `src/main.rs` X: declare/use `routes` correctly, add `#[tokio::main]`, use `TcpListener::bind(...)`, bind to `0.0.0.0:3000`, and propagate/startup errors cleanly.
- [ ] Fix `src/routes.rs`: correct handler imports, add missing `handler` module wiring (`src/handler/mod.rs`), and only register routes that have real handlers.
- [ ] Implement missing handler modules/functions (`src/handler/auth.rs`, `src/handler/index.rs`, `src/handler/users.rs`) or remove placeholder routes until implemented.
- [ ] Fix/complete DB layer (`src/db/mod.rs`, `src/db/users.rs`): valid structs/models, Mongo client/collection setup, and basic CRUD/query functions.
- [ ] Add app state (`src/state.rs`) and wire it into the router (DB client/config/shared services).
- [ ] Implement or remove empty middleware (`src/middleware.rs`) and register it in the router if needed.

## Minimal server setup
- [ ] Add configuration loading from environment (`MONGODB_URI`, `MONGODB_DATABASE`, `REDIS_URL`, `PORT`/bind addr) with sensible defaults for local dev.
- [ ] Add health/readiness endpoint (e.g. `/health`) that verifies app is up (and optionally DB connectivity).
- [ ] Add basic logging/tracing setup and request logging.
- [ ] Add error handling pattern (typed app errors -> HTTP responses).
- [ ] Serve static files/templates correctly (fill `templates/index.html`, `templates/login.html` or switch to JSON responses; wire static asset route if needed).

## Docker/devops alignment
- [ ] Align Docker build args/names (`dockerfile` uses `APP_BIN=rust_api` but Cargo package is `RUST_API`) and ensure binary name is consistent.
- [ ] Update `dockerfile` to copy runtime assets required by the app (e.g. `templates/`) and set correct `WORKDIR`/paths.
- [ ] Expand `.dockerignore` to exclude `target/`, `.git/`, local artifacts, etc.
- [ ] Verify `compose.yaml` env vars match what the app actually reads; add Redis service wiring in app only if/when used.

## Project hygiene
- [ ] Add `.env.example` documenting required environment variables.
- [ ] Update `README.md` with local run, Docker run, and endpoint/docs notes.
- [ ] Add basic tests (route smoke test / handler unit tests) and a check command (`cargo check`, `cargo test`).
