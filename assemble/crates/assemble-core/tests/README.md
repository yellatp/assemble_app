# assemble-core tests

Rust integration tests cover config parsing, the bundled starter pack and developer-local content packs. `config.rs` validates valid and invalid app config; `starter_pack.rs` proves typed YAML loading, webview sanitization, SQLite reopen and repeat-submission hinting; `content_packs.rs` proves capability pairing, line-preserving rendering, citation revalidation, registry views, rejected placeholders and paths, and sector-aware attempt resume.

The `fixtures/` tree is local test content. It is not a career path or an installable content repository.
