# Cómo conectar Latify

[English](connect.md)

Esto se hace una sola vez. Necesitas Spotify Premium y la [app de Spotify para Windows](https://www.spotify.com/download/windows/), que se usa solo en el último paso.

## 1. Registra la app en tu cuenta

Spotify ya no deja que un solo registro sirva para todos, así que cada persona hace el suyo. Es gratis y no hay que programar nada. Latify te muestra estos mismos pasos al abrirlo.

1. Entra al [panel para desarrolladores de Spotify](https://developer.spotify.com/dashboard) con tu cuenta de Spotify.
2. Elige **Create app**. Ponle cualquier nombre y descripción: nadie más los ve.
3. En **Redirect URIs** agrega exactamente esta dirección:

   ```
   http://127.0.0.1:8989/login
   ```

4. Marca **Web API**, acepta las condiciones de Spotify y guarda.
5. Copia el **Client ID** que te muestra Spotify. El Client secret no hace falta: no se lo des a nadie.

## 2. Inicia sesión

Pega el Client ID en Latify y elige **Iniciar sesión con Spotify**. Se abre la página de Spotify en tu navegador: autoriza ahí y vuelve. Latify nunca ve tu contraseña.

## 3. Activa el sonido

Spotify tiene su propio reproductor para esto, llamado Soloist. Latify lo descarga desde Spotify y lo usa por detrás.

1. En Latify, elige **Configurar Soloist**.
2. Abre la [página de Soloist de Spotify](https://developer.spotify.com/dashboard/soloist) y copia tu clave personal. No es el Client ID. Cuídala como una contraseña.
3. Pégala en Latify y elige **Descargar Soloist**.
4. Abre la app de Spotify en este computador, con la misma cuenta, y pon una canción.
5. En esa app, abre la lista de dispositivos y elige el que te indica Latify, por ejemplo **Latify (1a2b3c4d)**.
6. Cuando Latify lo confirme, elige **Empezar a escuchar**. Ya puedes cerrar la app de Spotify.

Si prefieres no usar Soloist, elige **Usar el reproductor integrado**. Funciona sin la clave, pero no en calidad sin pérdida.

## Si algo falla

| Qué ves | Qué hacer |
|---|---|
| **Invalid redirect URI** | Falta la dirección del paso 1 o tiene un carácter distinto. Agrégala exacta, guarda e inicia sesión de nuevo. |
| Spotify no reconoce el Client ID | Cópialo otra vez desde el panel. |
| Spotify no deja que la cuenta lo use | Entra con la misma cuenta que registró la app y revisa que tenga Premium. |
| Soloist no aparece entre los dispositivos | Pon una canción primero: muchas veces aparece recién ahí. Si Windows pregunta por la red, permite las redes privadas. Una VPN o una Wi-Fi de invitados puede esconderlo. |
| La calidad es menor que la pedida | Depende de tu cuenta, tu país y la canción. Después de cambiarla, prueba con la canción siguiente. |

¿Sigue sin funcionar? [Cuéntalo aquí](https://github.com/fv-nks/latify/issues), en español o inglés. Es una página pública: no pongas tu clave de Soloist, tu Client ID ni tu correo.

## Desconectar

En Latify, abre Ajustes y cierra sesión: eso borra de este computador la sesión y la clave. Para cortar el acceso desde Spotify, entra a [las apps de tu cuenta](https://www.spotify.com/account/apps/) y quita la que creaste.
