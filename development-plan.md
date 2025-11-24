## Development Plan - Rust Server (Acts as Endpoint 6)

### Approach
- Use **Actix Web** as the HTTP framework with **actix-cors** for permissive local CORS.
- Store users in-memory (Vec) guarded by **Mutex** + **Arc** for thread-safe shared state.
- Mirror the routes and behaviors defined in `ROUTES.md` (GET/POST/PUT/PATCH/DELETE on `/users`).
- Validate inputs to match existing servers (non-empty `name`, numeric `hoursToAdd`), returning appropriate status codes.
- Run server on port **5006** to align with the frontend Rust endpoint.

### Key Components
- `main.rs`: Bootstraps Actix Web server, configures middleware (JSON extractor size, CORS), registers routes.
- `models.rs`: Defines `User`, `CreateUser`, `UpdateHours` payloads with Serde support.
- `state.rs`: Manages shared `AppState` holding `users` vector and `next_id` counter.
- `handlers.rs`: Request handlers implementing each route with state coordination and validation.

### Language-Specific Considerations
- Enable `serde` + `serde_json` for payloads; derive traits for easy serialization.
- Use `actix-web` error responses (`HttpResponse`) to control status codes explicitly.
- Keep dependencies minimal to ease setup; favor stable crates (`actix-web 4.x`, `actix-cors 0.7`).
- Include a `Cargo.lock` for reproducible builds and document required Rust toolchain (tested with `rustup` stable). 
