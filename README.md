<div align="center">

<img src="apps/rustcord/assets/rustcord.svg" width="96" alt="RustCord logo">

# RustCord, Game Shelf edition

**Discord for gaming evenings on a small PC: one native program, no browser inside.**

[Why](#why) • [Benchmarks](#benchmarks) • [What's new](#whats-new) • [Compare](#compare) • [Build it](#quick-start) • [Guide](docs/guide.md)

<img src="docs/screenshots/game-shelf.png" width="900" alt="A server's chat in Game Shelf: servers as named game cases on the left, the call in a red column on the right">

</div>

> [!WARNING]
> RustCord is unofficial and not made or endorsed by Discord. Third-party clients are against
> Discord's Terms of Service and could get your account flagged. Use it at your own risk.

<a id="why"></a>
## Why

Discord's app runs a whole browser in six processes. On a PC with 8 GB of RAM your game pays for
that. RustCord does the same job in one process, written in Rust: chat, calls, camera, Go Live,
soundboard, overlay.

This is a fork of [VRonGitHub/RustCord](https://github.com/VRonGitHub/RustCord), which did the
heavy lifting. The fork adds a look of its own, fixes screen share sound and trims memory further.

<a id="benchmarks"></a>
## Benchmarks

### Against Discord

<img src="docs/charts/discord.svg" width="900" alt="Bar charts, Discord and this fork. Private memory signed in: 686 MB and 149 MB. CPU time over 10 idle seconds: 156 ms and 16 ms. Size on disk: 480 MB and 71 MB.">

### Against the original RustCord

<img src="docs/charts/original.svg" width="900" alt="Bar chart of private memory in demo mode: original RustCord 0.4.58 122 MB, this fork 117 MB.">

The original was already light, so the gain here is small. Both start equally fast.

### Building it

<img src="docs/charts/build.svg" width="900" alt="Bar chart of a debug rebuild after a one-line change: 365 seconds with the default settings on a hard disk, 125 seconds on an SSD without debug info.">

This one is about build settings, not the code: see [Faster rebuilds](#faster-rebuilds).

<details>
<summary><b>How these were measured</b></summary>

On 25 December 2026, on one PC: Core i5-8400, 8 GB of RAM, Windows 11. Other PCs and busier
accounts will give other numbers.

- **Discord 1.0.9275:** all six processes added up, signed in, about 35 seconds after starting. Ten
  seconds earlier it used 787 MB; the chart has the lower number.
- **This fork, signed in:** the same account, its window open but idle, after more than 15 minutes.
  CPU was between 0 and 16 ms; the chart has the higher number.
- **Original and fork:** release builds in demo mode (`--demo`), four runs each. The original wasn't
  measured signed in.
- **Private memory** is what a program has reserved for itself. Task Manager shows a lower number
  for both, because Windows takes back memory from idle programs.
- **Start time has no chart:** Discord took 6.4 seconds to its main window, but that includes its
  update check and signing in, so it isn't like for like.

</details>

<a id="whats-new"></a>
## What's new in this fork

**A look of its own.** Game Shelf is the default. Servers are game cases with their names on the
spine, corners are square, and a call gets a red column with big Mute and Leave buttons. Prefer
Discord's look? Settings → Appearance → UI Themes → Classic.

**Fixed**

- **Silent screen shares.** On Windows 11 the computer's sound failed at random. It is captured
  again, retried if it fails, and RustCord tells you when a stream has no sound.
- **The hidden sound option.** "Share Stream Audio" is a visible box in the share window.
- **Other apps heard in your stream.** Sharing one window could send every application's sound after
  a brief failure. That now only happens when Windows refuses access to that window's application.
- **Pictures that stayed in memory** after you sent them.
- **Narrow windows and high zoom.** The member list makes room for the chat.
- **Keyboard and screen readers.** Focus is visible, Shift + Tab leaves the message box, and servers
  and switches say their name and state.

**Lighter**

- Compact permissions, smaller message records and a font texture a quarter of the size
- 20 channels kept loaded instead of 40
- Saving memory in the tray is on by default

<a id="compare"></a>
## Compare

| | Discord | Original RustCord | This fork |
| --- | :---: | :---: | :---: |
| Chat, calls, camera, Go Live, soundboard, overlay | ✅ | ✅ | ✅ |
| Runs in one process | ❌ | ✅ | ✅ |
| Colour gradient themes without Nitro | ❌ | ✅ | ✅ |
| Built-in mods and Vencord/BetterDiscord themes | ❌ | ✅ | ✅ |
| Server names beside their icons | ❌ | ❌ | ✅ |
| The call in a column of its own | ❌ | ❌ | ✅ |
| Tells you when your stream has no sound | – | ❌ | ✅ |
| Ready-made installer and updates | ✅ | ✅ | ❌ |
| Activities (apps played together in a call) | ✅ | ❌ | ❌ |
| Made and supported by Discord | ✅ | ❌ | ❌ |

The [full feature list](docs/guide.md#features) and the [mods](docs/guide.md#rencord) are in the guide.

<a id="quick-start"></a>
## Build it

This fork has no installer yet, so you build it yourself. On Windows, first install the
[tools](docs/guide.md#quick-start): Rust 1.98 or newer, Git, CMake, LLVM, NASM and the Visual
Studio C++ Build Tools. Then:

```powershell
git clone https://github.com/vincenzoallocca/RustCord.git
cd RustCord
cargo run --release -- --demo   # try it with simulated servers, no account needed
cargo run --release             # log in with your Discord account
```

The program is `target\release\rustcord.exe`. Building on [Linux and macOS](docs/guide.md#quick-start)
is in the guide, but this fork has only been tried on Windows 11. Trouble?
[Usual causes and fixes](docs/guide.md#build-problems).

A copy you build doesn't update itself: run `git pull` and build again. Releases that RustCord
offers under **Settings → About** are the original's, without this fork's changes.

<a id="faster-rebuilds"></a>
### Faster rebuilds

If you change the code, put the build folder on an SSD and leave out debug info:

```powershell
$env:CARGO_TARGET_DIR = "C:\rustcord-build"
$env:CARGO_PROFILE_DEV_DEBUG = "0"
cargo build -p rustcord
```

## Privacy

RustCord sends no telemetry. You log in on Discord's own page, and your token is kept in your
system's credential store and only sent to discord.com.
[Everything it connects to](docs/guide.md#privacy) is listed in the guide.

## Contributing

[Pull requests](https://github.com/vincenzoallocca/RustCord/pulls) are welcome: run
`cargo test --workspace` first, and see [CONTRIBUTING.md](CONTRIBUTING.md). Report a bug to the
[original](https://github.com/VRonGitHub/RustCord/issues) only if it happens there too.

## Licence

[PolyForm Noncommercial 1.0.0](LICENSE): free to use, change and share, not to sell. Every copy
must keep this line:

`Required Notice: Copyright (c) 2026 VRonGitHub (https://github.com/VRonGitHub/RustCord)`

Third-party code keeps its own licences ([list](THIRD_PARTY_NOTICES.md)). Discord's name, logo,
artwork and fonts belong to Discord Inc. and its licensors.
