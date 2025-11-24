## Rust Server (Actix Web) – Endpoint 6

Implements the user management API defined in `ROUTES.md` using Actix Web, served on port **5006** with permissive CORS for localhost usage.

### Requirements
- Rust toolchain with `cargo` (stable; e.g., `rustc 1.76+`, installed via `rustup`).
- No Node.js dependency for this server (frontend uses its own toolchain separately).
- Key crates: `actix-web 4.5`, `actix-cors 0.7`, `serde 1.x`.

### Setup & Run
1) Install Rust (if needed): `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh` then `rustup default stable`.
2) From repo root, go to the server: `cd src/servers/rust-server`.
3) Build: `cargo build`.
4) Run (with logs): `RUST_LOG=info cargo run`.
5) The server listens on `http://localhost:5006`. Test endpoints with curl/httpie or the frontend (select “Rust” endpoint in the UI).

### Routes (per `ROUTES.md`)
- `GET /users` → list all users.
- `GET /users/{id}` → fetch single user; `404` if missing.
- `POST /users` with `{ "name": "string" }` → create, `201` on success, `400` if name missing/empty.
- `PUT /users/{id}` with optional `{ "name": "string" }` → update name; `404` if missing.
- `PATCH /users/{id}` with `{ "hoursToAdd": number }` → add hours; `400` invalid payload; `404` if missing.
- `DELETE /users/{id}` → delete user; returns deleted user; `404` if missing.
- `DELETE /users` → delete all users; resets ID counter.

### Platform Notes / Testing
- Designed to be cross-platform (Mac/Windows/Linux) using standard Rust tooling.
- Mac: install via Homebrew `brew install rustup-init` then `rustup-init`; run commands in Terminal (`cargo build`, `RUST_LOG=info cargo run`).
- Windows: install rustup from https://win.rustup.rs (or the MSI); run commands in PowerShell or Command Prompt (`cargo build`, `set RUST_LOG=info && cargo run`).
- Local build/run not executed here (Rust toolchain unavailable in this environment); please run `cargo build && cargo run` on your machine to verify. If issues arise, `cargo check` will provide compilation details.
