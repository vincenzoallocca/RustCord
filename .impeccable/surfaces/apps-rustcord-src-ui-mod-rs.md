---
version: 1
slug: "apps-rustcord-src-ui-mod-rs"
primary_target: "apps/rustcord/src/ui/mod.rs"
related_targets: []
---

Scope: the main window (servers, channels, chat, call, members). Mode: operate.
Audience and job: an evening of games and calls on an 8 GB PC; glance, answer, talk, share the screen.
Constraints: no new images or fonts, no function removed, about thirty languages, Discord's behaviour stays familiar.

## Direction contract

THESIS: every server is the printed spine of a game case, its name always readable; refuses the column of anonymous round icons.
OWN-WORLD: near-black brown ground, case red, paper white, spines in green, amber, blue, plum and clay; square 3-4 px corners; Hanken Grotesk, already in the app. Red says where you are and that you're in a call; green is what you can press to go ahead.
STORY: you see which server, channel and call you're in at a glance, and reach mute, share and leave without looking for them.
FIRST VIEWPORT: spines 184 wide at the left, the open one pulled out to the channel list; channels 248; chat in the middle; the call as a red column at the right with its people and controls, the members under it. Primary action: the message box.
FORM: game shelf, position 1 of 7, picked by the user. seed:5a78c876a0b89c2d
FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance

Unresolved: how members and the call share the right side below 1180 px (today the call goes back into the account panel).
