# Saola Example

This project starts from the Laravel CLI Rust skeleton. Follow the installed Laravel for Rust skills in `.agents/skills/` for framework APIs.

- Register web and API routes on the owning Saola module. Keep database access and business rules in its service.
- Author pages in `resources/saola/` and run `bash scripts/build-web.sh` after editing the view. Keep generated Jinja current.
- Use SQLite for this local example. The web and SwiftUI clients use the same Todo API.
- Views link only through `href('route.name', params)`; every route outside `api` is named. Rules: `.agents/saola/urls-and-auth.md`.
- Work in batches: write a whole feature or all the fixes, tests included, with only `cargo check` in between; then run `cargo fmt --check` and `cargo test` once. Rules: `.agents/saola/delivery.md`, section "Work in batches".


For Saola application design and implementation, read [.agents/saola/README.md](.agents/saola/README.md).
