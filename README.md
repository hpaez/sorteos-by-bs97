# Sorteos by BS97

App de escritorio para Windows que lee el chat de Twitch y hace sorteos entre quienes participan.
Esta es la versión 3, reescrita en Rust. Está en desarrollo y todavía no reemplaza a la versión 2.1 en C#.

## Estructura

```
crates/
  sorteo-core/     Motor del sorteo: reglas, boletos, modos de reparto, re-sorteo (sin Twitch ni interfaz)
.github/workflows/ Compilación y pruebas en Windows en cada PR
```

Irán llegando, un PR a la vez:

- `crates/sorteo-twitch/`: login con Twitch, lectura del chat y lista de quienes miran.
- `crates/sorteo-guardado/`: ajustes e historial en `%AppData%\SorteosByBS97`, compatibles con la versión C#.
- `server/`: Worker de Cloudflare que guarda el secreto de la app y publica los anuncios del bot `Sorteos_by_BS97`.
- `app/`: la ventana, hecha con Tauri.

## Compilar

Requisitos: [Rust](https://rustup.rs) estable (en Windows, con Visual Studio Build Tools y «Desarrollo para el escritorio con C++»).

```
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
```

## Reglas del proyecto

- Cada PR tiene como máximo 500 líneas de código y pruebas añadidas o cambiadas, y compila por sí solo.
- El client secret de Twitch nunca entra al repo: vive solo en el Worker de Cloudflare.
- La versión C# 2.1 queda fuera del repo, solo como referencia.
