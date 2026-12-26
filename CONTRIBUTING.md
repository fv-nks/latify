# Contributing

Latify is a personal edition of [Spotifast](https://github.com/crmne/spotifast), kept in spare time. Bug reports and small fixes are welcome, in English or Spanish. For something bigger, open an issue first.

If the problem also happens in Spotifast, report it there: the fix then reaches both.

- Never include your Client ID, your Soloist key, a log with your account or a screenshot with personal data.
- Before sending a change, run `cargo fmt --all -- --check`, `cargo clippy --locked --no-default-features --features demo --all-targets -- -D warnings` and `cargo test --locked --no-default-features --features demo`.
- Nothing that waits for the network or the disk runs on the UI thread.
- A bug fix comes with a test that fails without it.
- Every text that Latify adds goes through `crate::i18n::say`, in English and in Spanish.
- Do not advertise what Spotify does not confirm, such as the quality that arrives.
