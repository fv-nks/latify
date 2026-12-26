# How to connect Latify

[Español](conectar.md)

You do this once. You need Spotify Premium and the [Spotify app for Windows](https://www.spotify.com/download/windows/), which is used in the last step only.

## 1. Register the app on your account

Spotify no longer lets one registration serve everyone, so each person makes their own. It is free and needs no code. Latify shows these same steps when you open it.

1. Open the [Spotify developer dashboard](https://developer.spotify.com/dashboard) and sign in with your Spotify account.
2. Choose **Create app**. Any name and description will do: nobody else sees them.
3. Under **Redirect URIs**, add exactly this address:

   ```
   http://127.0.0.1:8989/login
   ```

4. Tick **Web API**, accept Spotify's terms and save.
5. Copy the **Client ID** that Spotify shows. You do not need the Client secret: do not give it to anyone.

## 2. Sign in

Paste the Client ID in Latify and choose **Sign in with Spotify**. Your browser opens Spotify's page: approve there and come back. Latify never sees your password.

## 3. Turn on the sound

Spotify has its own player for this, called Soloist. Latify downloads it from Spotify and runs it in the background.

1. In Latify, choose **Set up Soloist**.
2. Open [Spotify's Soloist page](https://developer.spotify.com/dashboard/soloist) and copy your personal key. It is not the Client ID. Treat it like a password.
3. Paste it in Latify and choose **Download Soloist**.
4. Open the Spotify desktop app on this computer, with the same account, and play a song.
5. In that app, open the list of devices and choose the one Latify shows, such as **Latify (1a2b3c4d)**.
6. When Latify confirms it, choose **Start listening**. You can close the Spotify app.

If you prefer not to use Soloist, choose **Use the built-in player**. It works without the key, but not in lossless.

## If something fails

| What you see | What to do |
|---|---|
| **Invalid redirect URI** | The address from step 1 is missing or has a different character. Add it exactly, save and sign in again. |
| Spotify does not know the Client ID | Copy it again from the dashboard. |
| Spotify does not let the account use it | Sign in with the same account that registered the app, and check that it has Premium. |
| Soloist is not in the list of devices | Play a song first: it often appears only then. If Windows asks about the network, allow private networks. A VPN or guest Wi-Fi can hide it. |
| The quality is lower than you asked for | It depends on your account, your country and the song. Try the next song after changing it. |

Still not working? [Report it here](https://github.com/fv-nks/latify/issues), in English or Spanish. It is a public page: leave out your Soloist key, your Client ID and your email.

## Disconnect

In Latify, open Settings and sign out: that removes the sign-in and the key from this computer. To cut access from Spotify's side, open [your account's apps](https://www.spotify.com/account/apps/) and remove the one you created.
