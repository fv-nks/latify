# Cómo contribuir

[English](#contributing)

Latify es una edición personal de [Spotifast](https://github.com/crmne/spotifast) que se mantiene en los ratos libres. Los avisos de errores y los arreglos pequeños son bienvenidos, en español o en inglés. Para algo más grande, abre primero un [issue](https://github.com/fv-nks/latify/issues) y lo conversamos.

Si el problema también ocurre en Spotifast, avisa allá: así el arreglo llega a los dos.

- Nunca incluyas tu Client ID, tu clave de Soloist, un registro con tu cuenta ni una captura con datos personales.
- Antes de enviar un cambio, ejecuta `cargo fmt --all -- --check`, `cargo clippy --locked --no-default-features --features demo --all-targets -- -D warnings` y `cargo test --locked --no-default-features --features demo`.
- Nada que espere a la red o al disco corre en el hilo de la interfaz.
- Todo arreglo de un error trae una prueba que falla sin él.
- Cada texto que agrega Latify pasa por `crate::i18n::say`, en inglés y en español.
- No anuncies lo que Spotify no confirma, como la calidad que llega.

# Contributing

[Español](#cómo-contribuir)

Latify is a personal edition of [Spotifast](https://github.com/crmne/spotifast), kept in spare time. Bug reports and small fixes are welcome, in English or Spanish. For something bigger, open an issue first.

If the problem also happens in Spotifast, report it there: the fix then reaches both.

- Never include your Client ID, your Soloist key, a log with your account or a screenshot with personal data.
- Before sending a change, run `cargo fmt --all -- --check`, `cargo clippy --locked --no-default-features --features demo --all-targets -- -D warnings` and `cargo test --locked --no-default-features --features demo`.
- Nothing that waits for the network or the disk runs on the UI thread.
- A bug fix comes with a test that fails without it.
- Every text that Latify adds goes through `crate::i18n::say`, in English and in Spanish.
- Do not advertise what Spotify does not confirm, such as the quality that arrives.
