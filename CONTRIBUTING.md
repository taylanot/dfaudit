# Contributing to dfaudit

Thank you for your interest in contributing to `dfaudit`!

## Development Setup

### Prerequisites
- [Rust](https://www.rust-lang.org/tools/install) (stable toolchain with `rustfmt` and `clippy`)
- `podman` or `docker` (for integration and end-to-end tests)
- Optional: `prek` / `pre-commit` for running the hooks in `.pre-commit-config.yaml`

### Local Checks
Before opening a pull request, make sure formatting, linting, and tests pass:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --lib --bins
cargo test --test smoke
```

To run the Podman integration and end-to-end tests locally:

```bash
cargo test --test e2e -- --ignored
cargo test --test integ -- --ignored
```

## Branching & Pull Requests

- `main` is the protected release branch. Do not push directly to `main`.
- `develop` is the integration branch for ongoing work. After every merge to `main`, `develop` is automatically synced with `main` via `.github/workflows/sync-develop.yml`.
- Create a short-lived feature or fix branch off `develop` (e.g., `feat/my-feature` or `fix/my-bug`) and open a Pull Request against `develop`.
- Keep PRs focused and include tests for new behavior or bug fixes.

## Commit Messages & Versioning

Look at previous commit messages (`git log --oneline`) and follow the same structure:

- Start with a single imperative verb (no participle—e.g., `Add ...`, `Fix ...`, `Update ...`, not `Adding ...` or `Fixed ...`)
- No trailing punctuation
- Keep it simple and short

Releases follow [Semantic Versioning](https://semver.org/) (`MAJOR.MINOR.PATCH`).

## License

`dfaudit` is licensed under the **GNU General Public License v3.0 or later** (`GPL-3.0-or-later`). See [COPYING](COPYING) for the full text.

By contributing, you agree that your contributions will be licensed under `GPL-3.0-or-later`. Any new `.rs` file must include the SPDX identifier and GPL v3 header at the top of the file:

```rust
// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 <Your Name>
//
// This file is part of dfaudit.
//
// dfaudit is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// dfaudit is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with dfaudit.  If not, see <https://www.gnu.org/licenses/>.
```
