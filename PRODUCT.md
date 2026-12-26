# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Stack

Existing codebase: a native desktop app (Windows, Linux, macOS) in Rust with egui/eframe and glow. No web runtime. "web" above only means it follows no phone platform's design language.

## Users

Primary: someone who spends evenings gaming with friends on a modest Windows PC (8 GB of RAM), in voice calls and Go Live shares, with text chat beside them.

## Product Purpose

A complete Discord client that leaves the computer's memory to the game. Success: joining a call, sharing the screen and answering a message are quick, and the client stays light.

## Positioning

Discord's functions in native Rust, without Electron or a browser engine.

## Operating Context

Often beside or behind a full-screen game, on one monitor, for hours at a time; the window is glanced at between matches. Voice, mute and screen share are used mid-game.

## Capabilities and Constraints

- Servers, channels, DMs, threads, forums, voice, video, Go Live, plugins and colour themes all stay reachable.
- The main areas may be rearranged and redrawn; no function may be removed.
- A redesign may not use more memory or drop frames: no large images, blur passes or constant animation.
- Interface text goes through `crate::i18n::tr` and has to fit about thirty languages.
- Server icons, avatars, role colours and messages are other people's content and are never restyled.

## Brand Commitments

- The name RustCord.
- It must not look like Discord, yet its controls must be where people expect them.

## Evidence on Hand

- Demo mode (`--demo`) with simulated servers and messages; screenshots in `docs/screenshots/`.
- No user research or testimonials; do not invent any.

## Product Principles

1. The call and the conversation come first; everything else recedes.
2. Lightness is a feature: every visual choice is paid for in memory and frames.
3. Its own identity in form and colour, familiar behaviour in use.
4. Anything the mouse does, the keyboard and a screen reader can do too.

## Accessibility & Inclusion

Body text at 4.5:1 or better in every built-in theme, visible keyboard focus, Reduced Motion and High Contrast respected, usable at 200 % zoom.
