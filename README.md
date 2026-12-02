<p align="center">
  <img src="docs/assets/images/logo.svg" alt="ZapFast Plus logo" width="96" height="96">
</p>

<h1 align="center">ZapFast Plus</h1>

<p align="center">Personal fork of <a href="https://github.com/crmne/zapfast">ZapFast</a> (v0.21.3) with GB-inspired privacy, productivity, media, status, and interface options.</p>

<p align="center">
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Built_with-Rust-e01616" alt="Built with Rust"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-111114" alt="MIT license"></a>
  <a href="https://discord.gg/8MnXbuKWaq"><img src="https://img.shields.io/badge/Discord-Join%20Community-5865F2?logo=discord&logoColor=white" alt="Join Discord"></a>
</p>

<p align="center">
  <a href="https://discord.gg/8MnXbuKWaq"><strong>Join the ZapFast Plus Discord Server</strong></a> for support, bug reports, release notes, and community discussions (EN / PT / ES).
</p>

## ZapFast Plus com som (esta versão)

Esta é uma versão do [ZapFast Plus](https://github.com/lucasapolinarioo/zapfast-plus)
com figurinhas com som e outras melhorias. Ela não é oficial e não tem ligação
com o ZapFast Plus, o ZapFast, o WhatsApp ou a Meta.

### O que tem de diferente

**Figurinhas com som**
- Crie figurinhas com som no criador de figurinhas: escolha uma imagem, um GIF
  ou um vídeo e junte um som (MP3, OGG, WAV, M4A ou o som de outro vídeo).
- Corte o trecho do som numa linha do tempo com a forma de onda, ouça antes
  de criar e use o som do próprio vídeo, se quiser.
- Sons longos são comprimidos para caber no limite de 1 MB do WhatsApp.
- O som fica guardado junto da figurinha: ela sai com som de qualquer lugar de
  onde você mandar (Salvas, Recentes, pacotes ou reenviada de uma conversa).
- Um ícone de carregando aparece enquanto a imagem, o vídeo ou o som escolhido
  é preparado, e o Windows não abre mais janelas de terminal ao criar figurinhas.

**Grupos**
- A conversa mostra quando alguém entra, sai, é adicionado, é removido ou vira
  admin (ou deixa de ser).
- Ao adicionar pessoas, dá para compartilhar as mensagens recentes do grupo com
  elas, como no WhatsApp do celular. Funciona para admins, ou se o grupo
  permitir, e só para quem foi adicionado direto, não por link.

**Atualizações**
- A busca automática de atualizações está desligada. As versões do ZapFast Plus
  original não têm as figurinhas com som e as apagariam ao instalar.

### Como usar no Windows

Compile com `cargo build --release` (precisa do Rust, do CMake e, no Windows,
do [Strawberry Perl](https://strawberryperl.com)) e abra
`target\release\zapfast.exe`.

O restante deste documento é do ZapFast Plus original.

## Install on Arch Linux

```sh
yay -S zapfast-plus-bin
```

Prebuilt release for `x86_64` and `aarch64`. Also on the AUR as
`zapfast-plus` (builds the release tag from source) and `zapfast-plus-git`
(development branch). Without an AUR helper:

```sh
git clone https://aur.archlinux.org/zapfast-plus-bin.git && cd zapfast-plus-bin && makepkg -si
```

Other platforms can use the [releases page](https://github.com/lucasapolinarioo/zapfast-plus/releases) or [build from source](#build-and-install-on-linux).

## About this fork

ZapFast Plus is an unofficial personal fork of [crmne/zapfast](https://github.com/crmne/zapfast), written in Rust with [egui](https://www.egui.rs), [fastframe](https://fastframe.dev), and [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust). It is not affiliated with ZapFast upstream, WhatsApp, or Meta.

Original copyright, license terms, and third-party notices remain in [LICENSE](LICENSE) and [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md). The auto-updater in `src/updates.rs` points to `lucasapolinarioo/zapfast-plus` so upstream ZapFast releases do not overwrite fork builds.

## What this fork adds

All extra controls live under the GB sections in Settings and in chat/message context menus.

### Privacy and discretion
- Ghost mode master switch (freezes online presence, hides second tick, hides typing indicator, and blocks read, played, and status receipts)
- Freeze last seen / online presence
- Hide second tick (keeps delivery receipts in passive `inactive` mode and blocks read and played receipts from ZapFast Plus; if the primary phone is online, WhatsApp on the phone still sends its own delivery receipt)
- Send read receipts only after replying in a chat
- Anti-delete messages (keeps local copy when a sender revokes a message and marks the bubble)
- Anti-delete status (retains captured status updates locally even if revoked)
- View-Once preservation: automatically decrypts and caches incoming view-once photos, videos, and voice notes locally when media keys arrive, with unlimited replay, one-click Save as, suppressed played receipts, and an optional click-to-reveal mask
- Opt-in Android pairing mode for View-Once compatibility: registers fresh sessions with `ClientProfile::android("13")` (`UserAgent.platform = ANDROID`, or `ClientProfile::smb_android("13")` with `web_info` for WhatsApp Business accounts) and `DeviceProps` `PlatformType::ANDROID_PHONE` so WhatsApp delivers live View-Once media keys (requires unlinking and scanning the QR code again)
- Anonymous status viewing (suppresses status read receipts)
- Screen privacy blur mode (`Ctrl+Shift+B`) for the chat list, with an optional toggle to blur open message bubbles until hovered
- Additional inactivity auto-lock intervals (1, 5, 15, 30, and 60 minutes)

### Messaging and productivity
- Scheduled messages (dispatched automatically while the app is open)
- Keyword and time-window auto-replies (with a 5-minute cooldown per chat)
- Quick message to an unsaved phone number
- Multi-chat broadcast dialog
- Quick reply `/shortcut` templates (space-triggered inline expansion or on send)
- Inline message translation inside the bubble (selectable target language)
- Confirmation dialogs before sending stickers, sending voice notes, or starting calls
- Option to hide call buttons from the chat header
- Message reminders (15 minutes, 1 hour, or tomorrow) with desktop notifications and in-app banners

### Media, audio, stickers, and status
- Built-in status viewer with anonymous viewing and one-click media download
- Bulk export of downloaded media from the open conversation (automatically queues missing items for download)
- Custom voice playback speeds (`1x`, `1.25x`, `1.5x`, `1.75x`, `2x`, `2.5x`)
- Full WhatsApp audio sticker support (`audio_sticker_message` and `StickerMessage.audio`), including automatic startup backfill of older archived `Unsupported: message` rows, continuous default animation in chats, and click-to-play audio
- All animated stickers (regular animated WebP, Lottie, and audio stickers) play continuously by default in conversations instead of staying static until hovered
- Built-in sticker creator accessible from the bottom-left navigation rail (and the sticker picker): supports static images (PNG, JPG, WebP), animated images (GIF, animated WebP), and video clips (MP4, WebM, MOV, MKV) with interactive square cropping, video trim controls, live preview, and a direct "Adicionar ao WhatsApp" button that uploads and syncs the sticker into your WhatsApp favorites
- Full automatic sticker synchronization on login / QR scan (favorites via `RegularLow` AppState snapshot replay plus recent and chat stickers), along with a manual "Sincronizar figurinhas" button in the sticker menu to force a fresh resync at any time
- Save stickers directly as PNG or original WebP from the context menu
- High-quality JPEG (quality 98) when converting PNG, WebP, or clipboard images (original JPEGs are already sent without recompression)

### Interface, updates, and branding
- Default AMOLED Crimson theme with pure black backgrounds (`#000000`), white text and inactive sidebar icons, crimson active controls and accents, and a full-colour black-and-red taskbar/tray icon
- Automatic update modal with a blurred fullscreen backdrop whenever a new GitHub release is published: detects the user's OS and Linux distribution/package format (Windows MSI/ZIP, macOS Universal DMG, Linux AppImage, `.deb`, `.rpm`, Flatpak, or local binary), verifies SHA-256 checksums, downloads and installs the new release in one click, and restarts while preserving the user's login, chats, stickers, and settings
- Optional GB-style top filter tabs (Chats, Unread, Groups, Favorites) with unread counters
- Unlimited local pinned chats (persisted locally beyond WhatsApp's 3-pin sync limit)
- Contact online alert notifications
- Bubble corner radius slider, message font scale multiplier, and monospace message toggle
- Per-chat custom wallpaper overrides (color or local image)
- Custom ZapFast Plus icon (black circular background, red message outline, red `+` mark)

## Community

Join the official **[ZapFast Plus Discord Server](https://discord.gg/8MnXbuKWaq)** to get help, report bugs, follow release changelogs, and chat with other users and contributors in English, Portuguese, or Spanish.

## Build and install on Linux

Requirements: Rust toolchain (edition 2024, `rust-version = 1.98`), `cmake`, and standard Linux audio/window development libraries (`libasound2-dev` / `alsa-lib`, Wayland/X11, `pkg-config`).

```sh
cargo build --release --locked
./packaging/install-user.sh
```

`packaging/install-user.sh` installs the binary to `~/.local/bin/zapfast`, the icon to `~/.local/share/icons/hicolor/scalable/apps/zapfast.svg`, and the launcher entry (`ZapFast Plus`) to `~/.local/share/applications/zapfast.desktop`.

### Arch Linux (AUR)

Packages: `zapfast-plus-bin` (prebuilt release, recommended), `zapfast-plus`
(builds the release tag from source) and `zapfast-plus-git` (development
branch).

All three install the `zapfast` binary and share its state folder, so remove
`zapfast`, `zapfast-bin` or `zapfast-git` first. The recipes live in
[`packaging/arch-plus/`](packaging/arch-plus/), with update and publish steps in
its [README](packaging/arch-plus/README.md).

To preview the interface without linking an account:

```sh
cargo run --features demo -- --demo
```

## Disclaimer and license

Using an unofficial WhatsApp client may violate WhatsApp's terms of service and carries account suspension risk. Use at your own risk. WhatsApp is a trademark of WhatsApp LLC.

Licensed under the [MIT License](LICENSE). Notification sounds in `assets/sounds/` come from [Pidgin](https://pidgin.im) under the GPL-2.0 (see [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md)).
