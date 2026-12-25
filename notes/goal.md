## The goal in one sentence

Rebuild STRUTHIO as a game written in Rust that draws every pixel itself, so it starts every time on every device, plays exactly the way you already love, and looks, sounds and surprises better than the version you sent me.

## Where the goal comes from

You sent the handheld v0.9 package and asked me to make it AAA and blow your mind. Then you narrowed it, message by message: work on the game, not the hardware; use Rust; make it pure Rust, because you are sick of WebGPU errors; keep the code clean, hygienic and beautiful; surprise you; improve the look; a whole new game is fine, because you have backups; and show you progress as it happens.

Those instructions are the goal. The rest of this is how I read them.

## 1. It always starts

The game you have today is JavaScript that draws through WebGPU. When the graphics device is missing, asleep or lost, you get the STRUTHIO CANNOT START screen. I hit it myself while testing: "The graphics device was lost twice."

The new game never asks for a graphics device. Rust works out the finished picture in memory and the page copies it to the screen, which every browser can do. That whole family of errors has nothing left to fail on.

Two honest limits. A browser cannot run Rust without a small page around it, so "pure Rust" means the game itself is all Rust (rules, drawing, effects, menus, sound design, saves, replays), and a short loader passes pixels out and touches in. And drawing without a graphics card has to hold 60 frames a second on a phone. I have planned for that, but I still have to prove it with measurements.

## 2. It feels exactly the same

You called it perfect, so the flight is not mine to change. Gravity, flap strength, wing stamina, jousts, lava, eggs, rings, the rivals' habits, scoring and lives all carry over unchanged: the same 60 ticks a second, the same tower eight screens tall, the same six rings and the gold ring at the moon.

This is checked, not hoped for. I recorded four complete runs of the old game, 115,497 ticks in all, with deaths, darts, eggs, eleven rounds and a game over. The Rust rules replay all four and match the old game's fingerprint at every checkpoint. This part is finished.

## 3. It looks better

Your art stays: the painted night, the islands, the riders. What changes is what the art lives in. The plan is light that glows, a colour mood that shifts as you climb from the lava to the moon, a living sky (turning moon, twinkling stars, shooting stars), sparks and feathers when lances meet, rings that burst when you take them, and a HUD, wing pads and menus drawn by the game itself, so a tall phone screen is properly filled.

None of that touches the rules, so better looks cannot change how it plays.

## 4. It surprises you

These are planned, not built:

- **Your ghost.** Your best run flies the tower beside you as a translucent bird.
- **LAST FLIGHT.** A slow-motion replay of your final moments. Grab the controls mid-replay for a second chance that does not count toward records.
- **Attract mode.** The game plays itself behind the title, like a real cabinet.
- **A keepsake.** A picture of the whole tower with your path drawn up it.
- **A daily tower.** Everyone meets the same rivals that day.
- **A service menu.** Input and sound tests, as on a real arcade machine.

The first two are commitments. The others go in only if they meet the same quality bar; I will not ship a half-working surprise.

## 5. The code is clean, hygienic and beautiful

One small Rust crate with named parts, each with one job: rules, drawing, art, sound, input, saves, replays, the session, and the boundary to the page. No `unsafe` code except in the one file a browser calls into. One outside library, to decode your WebP art. Formatted, lint-clean with warnings treated as errors, tested, and written in the game's own words (wings, lances, islands, rings) instead of engine jargon.

## 6. You watch it happen

You have the first frame, rough on purpose. Next come the drawing test card, the backdrop, the islands and the riders, then whole game frames, then a build you can play.

## Where we are

Done: the rules in Rust, proven identical; the foundation (the pixel surface, the boundary to the page, the art decoder); the first frame. All of it is committed and pushed to the branch `claude/confident-hamilton-qxth4h`. Your current game is untouched in the repository and stays as the reference until the new one replaces it.

Next, starting right after this message: a team of agents builds eleven parts in parallel (drawing, backdrop, islands, riders, sound, input, saves, replays and ghost, the autopilot, extra proof of the rules, and the browser page), and a second, independent reviewer checks each one. Then I assemble the picture and the session, review the whole for correctness and code quality, and give you something to play.

The main risk is losing small touches the old game has that nobody wrote down: a timing, a flicker, a sound. That is why the old game stays in the repository, why each part is built by reading the old code, and why each gets an independent review against it.

## What done means

- You open the page on your phone and it starts. No graphics error is possible.
- A run feels the same in your thumbs as it does today.
- It visibly looks better than the version you sent.
- The ghost and LAST FLIGHT work.
- Your old high scores carry over, and it still installs and plays offline.
- The code is something you would be glad to read.

## What is not in the goal

The handheld hardware, its case and its firmware: you told me to leave those. I also will not open a pull request unless you ask.
