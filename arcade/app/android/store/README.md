# STRUTHIO on Google Play

What the Play Console asks for, ready to paste. The pictures are in this folder.

## Store listing

**App name** (30 characters at most): STRUTHIO

**Short description** (80 at most): Ride a war bird up a tower of floating islands, through six rings, to the moon.

**Full description**

Six rings. One last flight to the moon.

You ride an armoured war bird up a tower of floating crystal islands, eight screens tall, from the grid floor to the moon. Take the six rings in any order. Then take the gold ring at the moon: it destroys every rival and begins the next, harder round.

FLY WITH TWO THUMBS
Tap the left wing or the right to flap that way. Tap both to rise straight up. Flick down to dart. Flapping spends your strength, and any island gives it back.

STRIKE FROM ABOVE
Rival riders haunt the tower. Meet them from higher up, lance first, and they fall.

ALWAYS ONE MORE RUN
• Race the ghost of your own best run
• A daily flight, the same for everyone that day
• Watch your last flight again, and take the wings back at any moment of it
• Keep a photograph of a run
• Plays with touch, a keyboard or a game controller

YOURS, WHOLE
No ads. No in-app purchases. No account. No internet needed. Your runs stay on your phone.

IN THE BOX
Under Settings, two extras to save and keep:
• STRUTHIO: The Source Code, a 330-page book with every line of the game
• Make your own stencil: a template for a phone grip that shows your thumbs where the wings are. Type in the size of your phone on a free web page, and print it in 3D or cut it from card. A ready-made grip for an iPhone 13 mini is there too.

George A. Skelly · GAS Project

**Category**: Game, Arcade · **Paid, US$2.99**, no ads, no in-app purchases

Set the price before the first release: Google Play never lets an app that was once free become a paid one. A paid app needs a payments profile in the Play Console.

**Privacy policy**: https://c8wf7gt28n-prog.github.io/Struthio/privacy.html (once GitHub Pages is on)

| Picture | File |
| --- | --- |
| App icon | `icon-512.png` |
| Feature graphic | `feature-1024x500.jpg` |
| Phone screenshots | `phone-1.png` to `phone-4.png` |

## App content

- **Data safety**: no data is collected, and none is shared. The app has no internet permission.
- **App access**: everything is open, without a login.
- **Ads**: none.
- **Content rating**: answer the questionnaire yourself. What it asks about: riders knock each other off birds with lances, in a fantasy style; sparks and feathers fly, and there is no gore. No words from other players, no gambling, no purchases.
- **Target audience**: yours to choose. Naming ages under 13 brings in Google's rules for families.

## Uploading

    STRUTHIO_KEYSTORE=… STRUTHIO_KEYSTORE_PASSWORD=… app/android/bundle.sh

makes `target/bundle/STRUTHIO.aab`, with the book and the stencil kit in it if they are in `arcade/extras` (`book.pdf`
and `stencil.zip`). They are sold with the game, so they are not in the repository. Every upload needs a higher `version` in `Cargo.toml` than the last.
The app's ID is `struthio.arcade`, and can never be changed after the first upload.
