# TinyASR upstream

This directory vendors `tinyasr` and its built-in `tinylid` language
identification module from the Apache-2.0 licensed upstream project:

- Repository: <https://github.com/dkaraush/tinyasr>
- Pinned commit: `c2e03f26442ab2e4b9e14c3919a85eede2f86d84` (2026-12-29)
- License: Apache-2.0 (see `LICENSE` in this directory)

The source was copied from the upstream `Cargo.toml`, `src/`, and `include/`
paths, with only local build cleanups: the crate's ignored `[profile]` table
was removed, clippy is allowed for this vendored crate in `Cargo.toml`, and
`LangInfo::code0` is allowed dead code when the optional `c-api` feature is
off.

Model weights are not vendored here; Hex downloads the pinned model files from
the upstream Hugging Face repository `TelegramMessenger/TinyASR` at revision
`0b8ad96c026b90e3d47e20fa2b3d7b0c87a68239` and unzips them on install.
