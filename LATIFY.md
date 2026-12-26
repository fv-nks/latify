# Latify para Windows

Latify es una edición personal de [Spotifast 0.18.0](https://github.com/crmne/spotifast/tree/v0.18.0), basada en el commit `fbda30df6d74`. La aplicación de escritorio usa Rust, egui y OpenGL. El audio en este equipo se pidió a Spotify Soloist, un proceso que distribuye Spotify por separado. Latify no está afiliado a Spotify.

Este documento es para quien quiera leer o cambiar el código. Para instalarlo y conectarlo, mira [README.es.md](README.es.md) y [docs/conectar.md](docs/conectar.md).

## Dónde guarda sus datos

- **Instalado:** `%APPDATA%\fv-nks\Latify` y `%LOCALAPPDATA%\fv-nks\Latify`. No comparte ninguna carpeta con Spotifast.
- **Portátil:** con `latify-portable.txt` al lado del programa, en la carpeta `latify-data`.
- **Copias anteriores al nombre Latify:** con `spotifast-portable.txt` al lado, siguen en `spotifast-data`, con la misma sesión y el mismo nombre de dispositivo. `src/paths.rs` las reconoce.

Los ajustes están en `config/surco.json` y la geometría de la ventana en `state/surco.ron`. La sesión y la clave de Soloist van en el almacén de credenciales de Windows. No abras dos copias a la vez con la misma cuenta. La X puede dejar el reproductor en la bandeja; **Ctrl+Q** lo cierra.

## Cambios de esta edición

- Barra global con Inicio y buscar. Biblioteca compacta a la izquierda. Portada, título de varias líneas, artista, fuente de reproducción, cola y dispositivo a la derecha.
- El micrófono abre la letra en el centro y permite conservar a la derecha la portada, la actividad de escucha o la cola. El botón con el rectángulo y el triángulo recupera la portada. El fondo es un degradado en movimiento con los colores de la portada. Si la música suena en este equipo, también sigue su fuerza con el medidor de volumen que Windows tiene para Soloist, sin capturar audio. Con el movimiento reducido queda quieto. Si hay sincronización, pulsa una línea para saltar a ella. Mueve la rueda para leer a tu ritmo y pulsa «Seguir la letra» para volver al verso actual.
- La pantalla completa (tecla `F`) muestra 26 diseños abstractos con los colores de la portada, que se transforman uno en otro. Cada uno tiene su propia materia. Catorce son esculturas en 3D, con entre miles y cientos de miles de caras, luz, sombras y profundidad de campo: ferrofluido, satén, columnas, aros, papel, escamas, láminas, caracola, origami, pelaje, coral, telar, esquirlas y cables. Los demás son líquidos con relieve (tormenta, aceite, mercurio, ágata, remolino), tinta, estratos, cavernas, plumas, caleidoscopio y estelas de luz. En «Solo visuales» el mouse también los toca: la materia se levanta y gira a su paso, y se hunde al mantener el clic. Si se queda quieto, vuelve a su lugar. Cada visita usa otra semilla, así que un mismo diseño sale distinto cada vez. De fábrica duran unos 15 segundos y cambian con un golpe, con una sección nueva de la canción o con la canción siguiente. «Portada y letra» los deja desenfocados y más oscuros detrás de la portada y la letra. «Solo visuales» quita todo lo demás, y los controles vuelven al mover el mouse. `V` cambia de vista, `N` pasa a otro diseño y `Esc` sale. Al salir vuelve lo que había a la derecha antes de entrar. Latify recuerda la última vista.
- Ajustes, Visuales, muestra una miniatura de cada diseño. Al pasar el mouse se mueve, con la canción que suena en Soloist o, si no suena nada, con un ritmo inventado. Un clic lo quita o lo deja; si no queda ninguno elegido, se usan todos. Ahí también se elige el tiempo de cada uno (de 5 a 180 segundos, o uno por canción), si el cambio espera a la música, qué tan lento es el paso y si el movimiento es más suave. En pantalla completa hay botones para quitar el diseño que se ve y para abrir esa página. Las miniaturas de `assets/visuals` se dibujaron con los propios diseños.
- La biblioteca de la izquierda abre siempre en Álbumes.
- Una nota principal, por ejemplo de guitarra, provoca un acontecimiento en esa materia: la tela se frunce, las esquirlas se dispersan, los estratos se separan, el tejido se abre. Ocurre cada vez en otro lugar, muchas veces desde un borde, y tiene peso: parte rápido, se pasa un poco y vuelve lento. Una nota corta lo suelta enseguida, una sostenida lo mantiene abierto y un bend lo curva. Mientras no pasa nada se acumula tensión, y el siguiente sale más fuerte. Si no hay una nota clara, un golpe grande también puede provocarlo.
- Para seguir el ritmo, mientras esos visuales están en pantalla Latify escucha el sonido de Soloist, solo el de ese programa, con la función que Windows ofrece para eso. Reconoce por separado el bombo, la caja, los platillos, las notas, el bajo y cuánto hay de ruido, y cada uno mueve algo distinto: el bombo empuja, la caja tuerce un poco la imagen, el bajo le da cuerpo, los platillos la hacen brillar y el ruido la revuelve y elige los diseños más salvajes. Cada ataque mueve tanto como suena, aunque no se sepa qué instrumento es, y el tempo permite anticipar el golpe siguiente. Convierte el sonido en esos pocos números en memoria y lo descarta. No lo graba, no lo guarda ni lo envía, y deja de escuchar un par de segundos después de salir. Los diseños tienen además un recorrido propio: siguen avanzando y la cámara gira aunque la música baje, se calle o esté en pausa, y los golpes destacan sobre ese movimiento. Si la música suena en otro dispositivo, los visuales se mueven sin seguir el ritmo. Con el movimiento reducido quedan quietos.
- La página de un artista muestra su foto grande arriba, y más abajo «Acerca de», con su biografía, sus fotos, los oyentes y el puesto en el mundo si lo tiene. Un clic abre una ventana con todo, incluidas las ciudades donde más se escucha y sus enlaces; las flechas pasan las fotos. El panel derecho muestra una versión corta del artista que suena. Todo llega en la misma respuesta de Spotify que ya traía las reproducciones. Si Spotify no tiene fotos o biografía de alguien, esa parte no aparece.
- La cabecera de álbumes, listas, artistas, pódcasts y radios tiene un degradado con estelas suaves en los colores de la portada. Se mueve mientras suena música y durante unos segundos al abrir la página. Al bajar, deja de dibujarse. Con el movimiento reducido queda quieto; Inicio, Buscar, Ajustes y los fondos claros no lo usan.
- Inicio muestra «Sigue reproduciendo» a partir de las escuchas recientes y una sección de álbumes guardados cuando hay datos. Los algoritmos de selección de Spotify pueden producir resultados distintos.
- Al pasar el cursor sobre el formato del audio puedes distinguir el formato recibido de la calidad solicitada. Desde diciembre de 2026 Spotify guarda la calidad de cada dispositivo en sus servidores y Soloist obedece ese valor por sobre el de sus archivos. Latify lo escribe al elegir la calidad y lo revisa en cada arranque; antes quedaba en automático y llegaba Vorbis 160. Si una canción llega con menos de lo pedido, la columna derecha lo dice. El máximo depende de la cuenta, el país y la canción.
- Seis fondos oscuros, color de acento y velocidad de rueda (Original, Suave o Ágil) en la paleta superior y en Ajustes. La intensidad máxima protege el contraste. Figtree sustituye a la fuente original en los textos principales y la letra de las canciones conserva Inter.
- Los cuadros de animación se piden durante el movimiento. La caché que conserva texturas y datos de portadas tiene un presupuesto de 32 MiB. Este presupuesto no representa la RAM total del programa.
- La versión ligera omite MilkDrop y la captura opcional de audio. Mantiene la salida de audio de Soloist. Avisa cuando hay una versión nueva en la página del proyecto, pero no la instala: las versiones de Latify no están firmadas. El reproductor de Spotify conserva su propio mecanismo de renovación.
- Las funciones de Spotify y el nombre interno del paquete se mantienen para preservar la compatibilidad con la sesión y los accesos existentes. El nombre Spotifast queda en las pieles de Winamp que vienen de ese proyecto.

## Compilar

Para el ejecutable entregado se utilizó Windows x64 con Git, Rust 1.98.0 para x86_64-pc-windows-gnu y MinGW-w64 UCRT x64 con GCC 16. La carpeta bin de MinGW debe estar en PATH. El repositorio incluye Cargo.lock y fija las dependencias de Git. La primera compilación descarga dichas dependencias. El perfil release utiliza LTO ligero y una unidad de generación de código.

```powershell
cargo +1.98.0-x86_64-pc-windows-gnu build --release --locked --no-default-features --bin spotifast
Copy-Item -LiteralPath .\target\release\spotifast.exe -Destination .\target\release\Latify.exe
```

Para una copia portátil, guarda `packaging/windows/latify-portable.txt` junto a Latify.exe. Para armar el instalador, con Inno Setup 6.7:

```powershell
ISCC.exe /DVersion=1.0.0 /DBinary=C:\ruta\Latify.exe /DOutputDir=C:\ruta packaging\windows\latify.iss
```

El código conserva el nombre anterior en sus archivos, sus variables de prueba y `config/surco.json`, para no perder los ajustes. `src/i18n.rs` pone el nombre nuevo en los textos traducidos y `src/surco_icon.rs` dibuja el logo. Los textos que agrega Latify pasan por `say`, con el inglés y el español juntos.

## Verificar sin conectar una cuenta

```powershell
cargo fmt --all -- --check
cargo clippy --locked --no-default-features --features demo --all-targets -- -D warnings
cargo test --locked --no-default-features --features demo --no-fail-fast -- --test-threads=3
cargo build --release --locked --no-default-features --features demo --bin spotifast
.\target\release\spotifast.exe --demo --demo-data .\target\perfil-prueba --demo-page home --demo-language es --demo-size 1820x976 --demo-show dark --demo-shot .\target\inicio.png --demo-shot-delay 6500
```

El modo de prueba usa datos de ejemplo y solicita portadas públicas de muestra. La compilación de distribución prescinde de la característica demo y de todo lo que sigue.

Para revisar el movimiento usa `--demo-page playlist:pl1 --demo-show dark,soloist-playing --demo-shot-delay 7500` con una de estas variables. Junto a la captura queda un archivo `.trace.csv` con un renglón por cuadro: segundo de inicio, reloj del sistema, milisegundos de interfaz, milisegundos de CPU del cuadro anterior sin la espera, desplazamiento y movimiento pedido.

- `SURCO_WHEEL`: `mouse` simula una rueda de 12 impulsos por segundo, `touchpad` simula deslizamientos con inercia y `none` solo registra.
- `SURCO_NEXT_MS`: pasa a la canción siguiente cada tantos milisegundos.
- `SURCO_PULSE`: toca en silencio una canción inventada para los fondos. `pop`, `rock`, `storm` (solo ruido) o `strings` (sin batería) dejan una fija; `1` las alterna cada 12 segundos.
- `SURCO_STILL=1`: muestra la demo con el movimiento reducido, sin tocar los ajustes de Windows.
- `SURCO_DESIGN`: deja fijo un diseño de la pantalla completa, por ejemplo `strata` o `storm`. Los nombres están en la tabla `DESIGNS` de `src/ui/voyage.rs`.
- `SURCO_FRESH`: solo en la demostración. Con un valor nuevo cada vez, el controlador de video no puede reutilizar diseños ya preparados y se mide la primera entrada real a pantalla completa.
- `SURCO_BASELINE=1`: desactiva el filtro de Latify y deja el desplazamiento original.
- `SURCO_PACE=eframe`: vuelve a la espera original de eframe. `SURCO_PHASE` mueve el inicio de cada cuadro dentro del refresco (0 a 1).

El registro dice cuándo empieza a dibujarse cada cuadro. Lo que llega al monitor se midió aparte con la API Desktop Duplication de Windows, que entrega la hora de cada imagen compuesta. Desactiva las variables para las capturas normales. Para la vista de letra usa `--demo-page home --demo-show dark,soloist-playing,stage`. Para la pantalla completa usa `lyrics-fullscreen-view` en lugar de `stage`, agrega `surco-visuals` para ver solo los visuales y `SURCO_PULSE` para que se muevan con una canción inventada.

El registro de la aplicación también guarda tiempos: `Start:` con cada paso del inicio, `Play answered over` con lo que tardó una orden de reproducir y el camino que usó, `The visuals were ready` con la preparación de los diseños y `The last frame took` con cualquier cuadro de más de 250 ms.

## Archivos principales

- `src/ui/voyage.rs` elige y dibuja los diseños de pantalla completa. Sus programas están en `src/voyage/`, con una escena por archivo en `src/voyage/scenes/` y una escultura por archivo en `src/voyage/solids/`. Una escultura es una función `form`, que pone en el espacio cada punto de una malla, y otra `matter`, que dice de qué está hecha; `solid.vert` y `solid_end.frag` ponen la cámara, la luz y las sombras, y `lens.frag` el desenfoque. `relief.frag` da relieve a los diseños planos. `src/surco_listen.rs` captura el sonido de Soloist y `src/surco_ear.rs` reconoce los golpes, las notas y el ruido. `src/surco_gesture.rs` convierte las notas principales en acontecimientos con masa e inercia (`uAct`, `uArc` y `uLoad` en `common.glsl`). `src/surco_artist.rs` lee las fotos y la biografía de un artista y `src/ui/surco_artist.rs` las muestra. `src/soloist/kept.rs` guarda la calidad elegida en Spotify. Los diseños se preparan de a uno, sin detener la ventana, desde unos segundos después de abrir Latify; al salir de la pantalla completa se conservan.
- `src/ui/stage.rs` dibuja las letras centrales, `src/ui/aurora.rs` su fondo y el de las cabeceras, y `src/surco_level.rs` lee el volumen del reproductor. `src/surco_scroll.rs` reparte el movimiento de la rueda y del touchpad entre varios cuadros. `src/surco_pace.rs` decide cuándo empieza cada cuadro en Windows. `src/surco_trace.rs` contiene la medición del modo demo.

- `src/ui/surco.rs` contiene la columna de escucha y el selector de color.
- `src/ui/mod.rs`, `topbar.rs`, `sidebar.rs`, `home.rs` y `player_bar.rs` fijan la distribución.
- `src/theme.rs` y `assets/` contienen los estilos, las fuentes y los iconos.
- `src/app.rs`, `src/model.rs` y `src/settings.rs` manejan acciones y preferencias.
- `packaging/windows/surco-icon.rs` regenera el icono de Windows desde `src/surco_icon.rs` si se ejecuta en la raíz del repositorio.

La documentación del proyecto original está en [spotifast.rocks](https://spotifast.rocks) y sus archivos de publicación en [su repositorio](https://github.com/crmne/spotifast).

## Créditos y límites

Spotifast se distribuye bajo MIT. Se incluyen las licencias de [Figtree](https://github.com/erikdkennedy/figtree), Inter, Noto Emoji y los iconos de Lucide. La tipografía y la marca de Latify son distintas de las oficiales de Spotify.

[Spotify Soloist](https://developer.spotify.com/personal/documentation/soloist) se obtiene desde Spotify y usa una clave personal. Nunca compartas tu clave ni la carpeta de datos. La disponibilidad del audio sin pérdida, los dispositivos, las canciones y las funciones sociales depende del servicio. [La conexión opcional para la actividad de escucha](https://spotifast.rocks/how-it-connects/) usa una sesión adicional de librespot y servicios privados que pueden cambiar. [Las limitaciones del reproductor](https://spotifast.rocks/soloist/) también siguen vigentes.
