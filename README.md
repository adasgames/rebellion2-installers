# Rebellion 2

Download and install **Rebellion 2** for Windows, macOS, or Linux.

## Download

<table>
  <tr>
    <td align="center" width="33%">
      <a href="https://github.com/adasgames/rebellion2-installers/releases/latest/download/Rebellion2-Windows-Setup.exe">
        <img src="docs/assets/windows.svg" width="64" alt="Windows"><br>
        <strong>Install latest for Windows</strong>
      </a><br>
      <sub>64-bit Windows installer</sub>
    </td>
    <td align="center" width="33%">
      <a href="https://github.com/adasgames/rebellion2-installers/releases/download/latest-macos-download/Rebellion2-macOS.zip">
        <img src="docs/assets/apple.svg" width="64" alt="macOS"><br>
        <strong>Download latest for macOS</strong>
      </a><br>
      <sub>Universal Intel + Apple Silicon app</sub>
    </td>
    <td align="center" width="33%">
      <a href="https://github.com/adasgames/rebellion2-installers/releases/download/latest-linux-download/Rebellion2-Linux-x86_64.AppImage">
        <img src="docs/assets/linux.svg" width="64" alt="Linux"><br>
        <strong>Download latest for Linux</strong>
      </a><br>
      <sub>64-bit x86 AppImage</sub>
    </td>
  </tr>
</table>

[View release notes and all assets](https://github.com/adasgames/rebellion2-installers/releases).

The launcher verifies ownership automatically before downloading game content. You must own
either *Star Wars: Rebellion* or *Star Wars: Empire at War: Gold Pack* on **GOG** or **Steam**.

## Install

### Windows
1. Run **`Rebellion2-Windows-Setup.exe`**.
2. Windows may show a blue **"Windows protected your PC"** box. Click **More info → Run anyway**.
3. Follow the installer. Rebellion 2 lands in your Start Menu.

When included with your game version, the Content Pack Editor also appears in the Start Menu.
Setup offers a separate optional desktop shortcut. You can also choose **Open mod manager** or **Open mod editor** in the launcher.

Before launching the game or editor on Windows, the launcher records an audio diagnostic in
`launcher.log` beside the launcher. It includes default output devices, their current formats,
and Windows results for temporary shared audio streams. The format comparisons separate two
versus eight channels, 16-bit versus 32-bit integer PCM, and 32-bit floating-point output at
48 kHz. Both ordinary and event-driven opens are tested, along with the actual closest format
Windows suggests. Players launch normally and provide the existing `launcher.log`; no separate
diagnostic download, script or repository checkout is required. The check does not play sound or
change audio settings. If its separate helper fails or exceeds five seconds, the launcher records
that and continues launching normally.

### macOS
1. Unzip **`Rebellion2-macOS.zip`**.
2. Drag **`Rebellion II.app`** into your **Applications** folder. The launcher and game are both
   contained in that single app.
3. The first time, **right-click the app → Open**, then click **Open** in the dialog. (A normal
   double-click will be blocked — you only need the right-click trick once.)

### Linux
1. Download **`Rebellion2-Linux-x86_64.AppImage`** using the Linux button above.
2. Make it executable with **`chmod +x Rebellion2-*-x86_64.AppImage`**.
3. Run the AppImage. The launcher stores the installed game and update metadata in your XDG data
   directory, normally **`~/.local/share/rebellion2`**.

The launcher's **Options** dialog includes **Audio output** on Linux, alongside graphics selection:

- **Automatic (recommended)** keeps working system audio and tries the installed PipeWire ALSA
  plugin after a failed PulseAudio connection. Explicit ALSA environment overrides are preserved.
- **System default** uses Unity's normal audio selection without the launcher fallback.
- **PipeWire** explicitly selects the PipeWire ALSA route, including when PulseAudio is working.
  If the server or plugin is unavailable, the launcher reports an error so another option can
  be chosen.

The selection is saved for the next game or content pack editor launch. It applies only to
the launched player process; no packages are installed or system audio settings modified.
PipeWire requires a running server and its ALSA plugin. Automatic mode preserves normal startup
when its preflight is unavailable or exceeds five seconds. Direct executable launches bypass
launcher options.

The launcher checks separate signed channels for launcher updates and game updates. A launcher
update downloads in the background, applies the next time the launcher starts, and does not replace
the game. Game releases update the Windows, macOS, or Linux player together with its matching game
content.

## Multiplayer sign-in

The game reuses the store identity cached by the launcher. When another sign-in is needed, it opens
the launcher with `--auth-only --provider steam|gog --session-file <absolute path>`. This mode opens
store verification without starting installation or updates. The launcher passes the installed
session and executable paths to the game, including the outer AppImage path on Linux.

## FAQ

### How do I change the graphics API?

Open **Options** using the launcher's gear icon, choose **Graphics API**, and save.
Windows offers DirectX 12 and DirectX 11, macOS uses Metal, and Linux uses Vulkan.
**Automatic (recommended)** keeps the game's default selection. Your choice is saved per user
and applies the next time you launch the game or editor.

### What if the game crashes during a video?

Open the gear menu in the launcher, check **Disable video playback**, and select **Save**.
On the next launch the game skips cinematics, including startup and battle movies. If the
installed game or editor lacks this option, update it before launching. If the launcher
cannot read your settings, review and save them again in the gear menu.

The content pack editor skips previews and checks video file locations without decoding
them. To export or publish a package that includes video files, clear the checkbox and
restart the editor. Packs that only inherit their videos can still be exported.
When starting the game directly, pass `--disable-videos` for the same behavior.

### Why is Empire at War accepted?

*Star Wars: Rebellion* is no longer available for purchase through its former digital storefronts,
leaving new players without the original—and preferred—ownership path. To keep Rebellion II
accessible while still requiring ownership of a commercially available Star Wars strategy game,
the installer also accepts *Star Wars: Empire at War: Gold Pack*.

This is only an alternative ownership check. Rebellion II does not copy, extract, install, or
otherwise use any files, code, artwork, audio, or other assets from *Empire at War*. Existing
owners can continue verifying *Rebellion*; players who can no longer purchase it may instead
verify ownership of *Empire at War: Gold Pack*.

### Where does store sign-in happen?

Steam sign-in opens in your default browser on Steam's website. After ownership is verified,
the launcher continues automatically. If you close the browser before finishing, use
**Open browser** to reopen sign-in or **Back** to choose another sign-in method.

GOG sign-in opens GOG's website inside the launcher. After ownership is verified,
the launcher continues automatically. No return link needs to be copied or pasted.

Developer sign-in uses the launcher's embedded browser.

## License

Original source code authored by David Adams for this project is available under the
[PolyForm Noncommercial License 1.0.0](LICENSE.md). It may be used, modified, and redistributed for
permitted noncommercial purposes.

**The license does not cover content or assets.** This includes images, icons, artwork, 3D models,
textures, animations, audio, video, fonts, game data, other media, and any third-party software,
names, or trademarks. The software license grants no permission to use, modify, or redistribute
those excluded materials; they remain subject to their respective rights and licenses.

---

*Building the installers yourself or maintaining the release pipeline? See [`docs/BUILD.md`](docs/BUILD.md).*

## Mods and content packs

Browse, install, and update mods through the content pack editor’s mod manager, using
[Thunderstore](https://thunderstore.io/c/rebellion-2/). The launcher updates the game and its
bundled content. Existing packs in `Content/Packs` are left in place, including local edits.
