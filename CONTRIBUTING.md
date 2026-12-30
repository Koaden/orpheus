# Contributing

Bug reports and pull requests are welcome. For a new feature, open an issue first: the [scope](docs/product.md) is deliberately narrow.

## Setup

Follow the [quick start](README.md#quick-start-windows), install Node 24 to check the page, then:

```powershell
python -m pip install -r requirements-dev.txt
```

```powershell
cargo install cargo-deny --locked
```

## Checks

CI runs all of these. `cargo fmt` and `ruff format .` fix the formatting.

```powershell
cargo fmt --check
```

```powershell
cargo clippy --all-targets -- -D warnings
```

```powershell
cargo test
```

```powershell
ruff check .
```

```powershell
ruff format --check .
```

```powershell
python -m unittest discover -s tests/python
```

```powershell
cargo deny check
```

The page has no build step. Node lints it and tests what runs without a screen:

```powershell
npm ci
```

```powershell
npm run lint
```

```powershell
npm test
```

`npm run format` fixes what the linter can.

## Rules

Read the [architecture](docs/architecture.md) first. In short:

- Dependencies point inwards: the domain depends on nothing, adapters stay in their layer.
- One test per business rule, in the root `tests/` crate, through public APIs only. The one exception is what the app sends the page, tested in `apps/orpheus`.
- A new port comes with its in-memory fake.
- No `unwrap`, no `unsafe`.
- Code, documentation and commit messages are in English. Commits follow `feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:` or `ci:`.

By contributing, you agree that your work is released under [GPL-3.0-or-later](LICENSE).
