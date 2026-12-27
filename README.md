<p align="center"><strong>Español</strong> · <a href="README.en.md">Read this in English</a></p>

<p align="center"><img src="docs/images/logo.png" width="112" alt="Logo de Latify"></p>
<h1 align="center">Latify</h1>
<p align="center"><strong>Un cliente de Spotify para Windows, escrito en Rust.</strong><br>
Se ve y se usa como el Spotify que conoces, gasta mucha menos memoria y tiene diseños que se mueven con la música.</p>

<p align="center">
<img src="https://img.shields.io/badge/escrito_en-Rust-b7410e?logo=rust&logoColor=white" alt="Escrito en Rust">
<img src="https://img.shields.io/badge/Windows-10_y_11-2b2b2b" alt="Windows 10 y 11">
<img src="https://img.shields.io/badge/código_abierto-MIT-9be931" alt="Código abierto, licencia MIT">
</p>

<p align="center"><a href="https://github.com/fv-nks/latify/releases/latest"><strong>Descargar</strong></a> · <a href="docs/conectar.md">Cómo conectarlo</a></p>

<p align="center"><a href="docs/video/latify-es.mp4"><img src="docs/video/latify-es.webp" alt="Latify en uso: inicio, letra con degradado y diseños a pantalla completa"></a></p>

## Escrito en Rust

La app de Spotify para computador lleva un navegador completo adentro. Latify no: es un programa nativo de Windows, escrito en [Rust](https://www.rust-lang.org), que dibuja su ventana directamente con la tarjeta de video. Por eso ocupa mucho menos.

| Recién abierto | Latify | App de Spotify |
|---|---|---|
| Memoria, según el Administrador de tareas | **115 MB** | 356 MB |
| Procesos | **3** | 7 |
| Espacio en disco | **63 MB** | 460 MB |

Medido el 26 y 27 de diciembre de 2026 en un mismo computador, con Windows 11, un Ryzen 7 5700X y 16 GB de memoria. Latify incluye ahí a Soloist, el reproductor de Spotify que usa para el sonido. La app de Spotify era la versión 1.314.3042 de la Microsoft Store, sin música sonando. En tu equipo las cifras van a cambiar, y los diseños a pantalla completa usan la tarjeta de video mientras están abiertos.

## Qué tiene

- **Diseños reactivos a pantalla completa.** Son 26, abstractos y con los colores de la portada: ferrofluido, tinta, mercurio, origami, coral y más. Se mueven con la batería, el bajo y las notas principales. Tú eliges cuáles ver y por cuánto tiempo.
- **Letra sobre un degradado en movimiento**, también con los colores de la portada. Haz clic en una línea para saltar a esa parte de la canción.
- **Una distribución conocida.** Biblioteca a la izquierda, tu música al centro y la portada a la derecha.
- **Rapidez.** La ventana aparece en menos de un segundo y los diseños se preparan por detrás, para que la pantalla completa abra de inmediato.
- **Páginas de artista** con fotos, biografía, oyentes y ciudades, cuando Spotify las tiene.
- **Calidad de audio a la vista.** Muestra el formato que llega de verdad, junto al que pediste.
- **A tu gusto.** Seis fondos oscuros y el color que quieras.
- **Español e inglés** en toda la app.

| | |
|---|---|
| ![Inicio](docs/images/home-es.jpg) | ![Letra sobre un degradado](docs/images/lyrics-es.jpg) |
| ![Una lista con su cabecera en degradado](docs/images/playlist-es.jpg) | ![Elegir los diseños](docs/images/settings-es.jpg) |
| ![Diseño a pantalla completa](docs/images/visual-1.jpg) | ![Otro diseño a pantalla completa](docs/images/visual-2.jpg) |

Las fotos y el video son de la demostración que trae el código, con canciones y portadas de ejemplo.

## Qué cambia respecto de Spotifast

Latify parte de [Spotifast 0.18.0](https://github.com/crmne/spotifast), de Carmine Paolino, que también está escrito en Rust. De ahí vienen el motor y la conexión con Spotify. Latify le agrega:

- Una distribución más parecida a la de Spotify, con la portada y el artista siempre a la derecha.
- Los 26 diseños reactivos, los degradados de la letra y los de las cabeceras de álbumes, listas y artistas.
- Las páginas de artista con fotos y biografía.
- Una rueda del mouse más suave y órdenes de reproducción que pasan antes que todo lo demás.
- Un instalador en español e inglés.

Spotifast funciona además en Linux y macOS, y trae MilkDrop. Si necesitas eso, es tu opción.

## Instalar

Necesitas Windows 10 u 11 de 64 bits, **Spotify Premium** y la [app de Spotify](https://www.spotify.com/download/windows/), que se usa solo una vez para activar el sonido.

1. Descarga [`Latify-Setup-1.0.0.exe`](https://github.com/fv-nks/latify/releases/latest) y ábrelo. No pide permisos de administrador.
2. El instalador no tiene una firma pagada, así que Windows puede decir **Windows protegió su PC**. Si lo bajaste desde esta página, elige **Más información** y después **Ejecutar de todas formas**.
3. Abre Latify y sigue la guía de [cómo conectarlo](docs/conectar.md). Toma unos cinco minutos, una sola vez.

Para desinstalarlo, abre **Configuración > Aplicaciones** en Windows, busca Latify y elige **Desinstalar**.

## Usarlo

| Tecla | Qué hace |
|---|---|
| `Espacio` | Reproducir o pausar |
| `Ctrl` + `→` / `Ctrl` + `←` | Canción siguiente o anterior |
| `Ctrl` + `↑` / `Ctrl` + `↓` | Subir o bajar el volumen |
| `F` | Abrir o cerrar la pantalla completa |
| `V` | En pantalla completa, dejar solo el diseño, sin portada ni letra |
| `N` | En pantalla completa, pasar al diseño siguiente |
| `L` | Mostrar la letra |
| `Ctrl` + `F` | Buscar |
| `?` | Ver más atajos |

¿Algo falla? Revisa [la tabla de problemas](docs/conectar.md#si-algo-falla) y, si no está ahí, [cuéntalo aquí](https://github.com/fv-nks/latify/issues). Esa página es pública: no pongas tu clave de Soloist, tu Client ID ni tu correo.

## Código abierto

Latify es de código abierto, con licencia [MIT](LICENSE): puedes usarlo, estudiarlo, cambiarlo y compartirlo, también en tus propios proyectos. Solo tienes que conservar el aviso de la licencia.

Para compilarlo necesitas Git, Rust 1.98.0 para `x86_64-pc-windows-gnu` y MinGW-w64 UCRT:

```powershell
git clone https://github.com/fv-nks/latify.git
cd latify
cargo build --release --locked --no-default-features --bin spotifast
```

El programa queda en `target\release\spotifast.exe`; por dentro, el paquete conserva el nombre de Spotifast. [LATIFY.md](LATIFY.md) explica cómo está hecho y cómo probarlo sin una cuenta, y [CONTRIBUTING.md](CONTRIBUTING.md), cómo proponer un cambio. Puedes escribir en español o en inglés.

## Privacidad y límites

- Latify no tiene servidor ni estadísticas. Tu sesión y tu clave se guardan en el almacén de credenciales de Windows; tus ajustes y tu historial, en tu computador. Se comunica con Spotify, con los servicios de letras que dejes activos y con GitHub para ver si hay una versión nueva.
- Los diseños escuchan solo el sonido del reproductor de Spotify y lo convierten en unos pocos números en memoria. No se graba, no se guarda ni se envía.
- El audio sin pérdida depende de tu cuenta, tu país y la canción.
- Las fotos de los artistas y la actividad de tus amigos usan servicios de Spotify que no son públicos y pueden cambiar sin aviso. Lee [sus condiciones](https://developer.spotify.com/terms) y decide tú.

## Créditos

Basado en [Spotifast](https://github.com/crmne/spotifast), de Carmine Paolino (MIT). Fuentes e iconos: [Figtree](https://github.com/erikdkennedy/figtree), Inter, Noto Emoji y [Lucide](https://lucide.dev), cada uno con su licencia incluida. [Soloist](https://developer.spotify.com/documentation/soloist) es un programa de Spotify y se descarga desde Spotify.

Latify no está afiliado a Spotify ni a Spotifast, y ninguno de los dos lo respalda. Spotify es una marca de Spotify AB.
