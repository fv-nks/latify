<p align="center"><a href="README.md">Leer en español</a> · <strong>English</strong></p>

<p align="center"><img src="docs/images/logo.png" width="112" alt="Latify logo"></p>
<h1 align="center">Latify</h1>
<p align="center"><strong>A Spotify client for Windows, written in Rust.</strong><br>
It looks and works like the Spotify you know, uses far less memory, and has designs that move with the music.</p>

<p align="center">
<img src="https://img.shields.io/badge/written_in-Rust-b7410e?logo=rust&logoColor=white" alt="Written in Rust">
<img src="https://img.shields.io/badge/Windows-10_and_11-2b2b2b" alt="Windows 10 and 11">
<img src="https://img.shields.io/badge/open_source-MIT-9be931" alt="Open source, MIT license">
</p>

<p align="center"><a href="https://github.com/fv-nks/latify/releases/latest"><strong>Download</strong></a> · <a href="docs/connect.md">How to connect</a></p>

<p align="center"><a href="docs/video/latify-en.mp4"><img src="docs/video/latify-en.webp" alt="Latify in use: home, lyrics over a gradient and full-screen designs"></a></p>

## Written in Rust

The Spotify desktop app carries a whole web browser inside. Latify does not: it is a native Windows program, written in [Rust](https://www.rust-lang.org), that draws its window straight on the graphics card. That is why it takes much less.

| Just opened | Latify | Spotify app |
|---|---|---|
| Memory, as Task Manager shows it | **115 MB** | 356 MB |
| Processes | **3** | 7 |
| Disk space | **63 MB** | 460 MB |

Measured on December 26 and 27, 2026, on the same computer, with Windows 11, a Ryzen 7 5700X and 16 GB of memory. Latify's figures include Soloist, the Spotify player it uses for sound. The Spotify app was version 1.314.3042 from the Microsoft Store, with no music playing. Your figures will differ, and the full-screen designs use the graphics card while they are open.

## What it has

- **Reactive designs in full screen.** There are 26, abstract and in the colors of the album cover: ferrofluid, ink, mercury, origami, coral and more. They move with the drums, the bass and the main notes. You choose which ones to see and for how long.
- **Lyrics over a moving gradient**, also in the colors of the cover. Click a line to jump to that part of the song.
- **A familiar layout.** Library on the left, your music in the center and the cover on the right.
- **Speed.** The window appears in under a second, and the designs are prepared in the background so full screen opens right away.
- **Artist pages** with photos, biography, listeners and cities, when Spotify has them.
- **Audio quality in plain sight.** It shows the format that actually arrives, next to the one you asked for.
- **Yours to adjust.** Six dark backgrounds and any accent color.
- **English and Spanish** throughout.

| | |
|---|---|
| ![Home](docs/images/home.jpg) | ![Lyrics over a gradient](docs/images/lyrics.jpg) |
| ![A playlist with its gradient header](docs/images/playlist.jpg) | ![Choosing the designs](docs/images/settings.jpg) |
| ![A full-screen design](docs/images/visual-1.jpg) | ![Another full-screen design](docs/images/visual-2.jpg) |

The pictures and the video come from the demo in the source code, with sample songs and covers.

## How it differs from Spotifast

Latify starts from [Spotifast 0.18.0](https://github.com/crmne/spotifast) by Carmine Paolino, which is also written in Rust. The engine and the connection to Spotify come from there. Latify adds:

- A layout closer to Spotify's, with the cover and the artist always on the right.
- The 26 reactive designs, and the gradients behind the lyrics and at the top of albums, playlists and artists.
- Artist pages with photos and a biography.
- A smoother mouse wheel, and playback commands that go ahead of everything else.
- An installer in English and Spanish.

Spotifast also runs on Linux and macOS, and includes MilkDrop. If you need those, it is the one to choose.

## Install

You need Windows 10 or 11, 64-bit, **Spotify Premium** and the [Spotify app](https://www.spotify.com/download/windows/), which is used only once, to turn on the sound.

1. Download [`Latify-Setup-1.0.0.exe`](https://github.com/fv-nks/latify/releases/latest) and open it. It needs no administrator rights.
2. The installer has no paid signature, so Windows may say **Windows protected your PC**. If you downloaded it from this page, choose **More info**, then **Run anyway**.
3. Open Latify and follow [How to connect](docs/connect.md). It takes about five minutes, once.

To uninstall it, open **Settings > Apps** in Windows, find Latify and choose **Uninstall**.

## Use it

| Key | What it does |
|---|---|
| `Space` | Play or pause |
| `Ctrl` + `→` / `Ctrl` + `←` | Next or previous song |
| `Ctrl` + `↑` / `Ctrl` + `↓` | Volume up or down |
| `F` | Open or close full screen |
| `V` | In full screen, leave only the design, without cover or lyrics |
| `N` | In full screen, go to the next design |
| `L` | Show the lyrics |
| `Ctrl` + `F` | Search |
| `?` | See more shortcuts |

Something fails? Look at [the list of problems](docs/connect.md#if-something-fails) and, if yours is not there, [report it here](https://github.com/fv-nks/latify/issues). That page is public: leave out your Soloist key, your Client ID and your email.

## Open source

Latify is open source under the [MIT](LICENSE) license: you can use it, study it, change it and share it, in your own projects too. You only have to keep the license notice.

To build it you need Git, Rust 1.98.0 for `x86_64-pc-windows-gnu` and MinGW-w64 UCRT:

```powershell
git clone https://github.com/fv-nks/latify.git
cd latify
cargo build --release --locked --no-default-features --bin spotifast
```

The program is `target\release\spotifast.exe`; inside, the package keeps Spotifast's name. [LATIFY.md](LATIFY.md) explains how it is made and how to try it without an account (in Spanish), and [CONTRIBUTING.md](CONTRIBUTING.md) how to propose a change. You can write in Spanish or in English.

## Privacy and limits

- Latify has no server and no analytics. Your sign-in and your key are kept in the Windows credential store; your settings and history, on your computer. It talks to Spotify, to the lyrics services you leave on, and to GitHub to look for new versions.
- The designs listen only to the sound of Spotify's player and turn it into a few numbers in memory. It is not recorded, saved or sent.
- Lossless depends on your account, your country and the song.
- Artist photos and friend activity use Spotify services that are not public and can change without notice. Read [its terms](https://developer.spotify.com/terms) and decide for yourself.

## Credits

Based on [Spotifast](https://github.com/crmne/spotifast) by Carmine Paolino (MIT). Fonts and icons: [Figtree](https://github.com/erikdkennedy/figtree), Inter, Noto Emoji and [Lucide](https://lucide.dev), each with its license included. [Soloist](https://developer.spotify.com/documentation/soloist) is Spotify's own program and is downloaded from Spotify.

Latify is not affiliated with, endorsed by or supported by Spotify or Spotifast. Spotify is a trademark of Spotify AB.
