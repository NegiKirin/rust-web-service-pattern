# OpenAPI integration plan

- **Requirements:** Describe the six business operations; preserve HTTP behavior; export without application startup; expose docs only on an opted-in development loopback listener.
- **Architecture:** Generate one document at the HTTP boundary with Utoipa. Keep application routing and dependencies unchanged. Merge a separate, read-only Swagger UI router after checking the bound address.
- **Technical design:** Use Axum-compatible pinned Swagger assets, explicit schemas for heterogeneous errors, and a file export that does not overwrite existing files.
- **Verification:** Add startup and router contract tests first. Run Rust tests, Clippy, architecture checks, and offline export checks; document feature maintenance.
