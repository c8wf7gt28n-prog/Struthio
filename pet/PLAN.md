# Plan (dev lead's working copy)

## Decisions for the first 5 boards
**Board v1.6 (owner, 19 Dec): v1.5's "simplest board" plus NFC. JLC places every part. The owner fits only the screen.**
- NFC is back: it is the most impressive thing she does. U5 ST25DV16KC-IE6C3 (UFDFPN8 2 x 3 mm, 0.55 mm), R13 1 M, C22 100 nF,
  ANT1 a ~4.8 uH copper loop (tuned by the tag's internal 28.5 pF to 13.56 MHz). It is a passive tag, like a bank card: a
  phone's field powers it, so a phone can write a note or read her diary even while she sleeps or her store is empty. Her
  firmware reads the tag over I2C when she wakes; GPO (PC14) tells her a phone wrote. VCC from PA9 only while she reads it.
  DigiKey lead time 14-20 weeks: order now. The loop needs a metal-free zone (no coins, cells or battery over it).
- One assembler, Standard PCBA (needed for the next three items). Two-sided: only LS1/LS2 sit on the front, everything else
  on the back.
- Medium-temperature solder paste (JLC oven 210 +- 5 C, about +$32), so JLC can reflow the KXOB25 solar cells (220 C max).
  The Elna coins take 250 C but must arrive discharged (under 0.5 V); confirm with JLC before ordering.
- U1, the solar cells and the Elna coins are bought through JLC (Global Sourcing or consignment from DigiKey).
- Memory: **GD25Q128EWIGR**, 16 MB, WSON-8 6 x 5 mm, 0.8 mm tall, about $1.20 (LCSC showed ~2,800; check on order day).
  It replaces GD25WQ128ESIGR, whose 208-mil SOP-8 is up to 2.16 mm tall and 7.9 mm wide: too big for the 1.8 mm back space.
  It runs from 2.7 V, not 1.65 V: the firmware powers it only at 2.7 V or more (`energy_flash_ok`), and a small "hungry"
  set of art lives in the main chip's own flash.
- Removed for simplicity: solar-sense divider (R6, R7, C16) - the light eyes give the
  light level and the store voltage shows charging; I2C pull-ups R8, R9 (the chip's internal pull-ups, one sensor, 100 kHz);
  ADC filter caps C19, C20 (use a long ADC sample time instead).
- C12 100 uF 1206 (too tall) becomes two 47 uF 0805 capacitors, 1.25 mm tall.
- Clamp: TPS3839G33 (in stock) rather than XC6136C32 (out of stock). It holds the store at 3.08 V instead of 3.2 V, which costs
  about 15 % of the stored energy. Switch to the XC6136C32 when it can be bought.
- Programming: a strip of 5 pogo pads (3V, GND, SWDIO, SWCLK, NRST). JLC can program after assembly (Standard PCBA,
  about $8 plus labour, HEX or BIN file); for the first 5 the owner flashes with an ST-LINK because the screen is fitted
  by hand anyway. Use JLC programming for larger runs.
- Light sensors (owner's idea, v1.4): both sit at the end away from the screen ribbon, 25 mm apart, beside U1 and far from
  the 20 V booster. Stood in portrait they sit side by side under the screen.
- Firmware comes before boards: the energy numbers in `sim/sim.c` must be measured before the layout is frozen.

## Option B: Kas on a coin cell (no solar)
- Same board size, screen, NFC and chips. Out: SC1-4, CS1-6, D4, U4, Q2, R12 (and the medium-temperature paste). In: a coin
  cell the owner fits, on a 30 mm SMD retainer (CR3032, 30 x 3.2 mm, ~500 mAh, body 7.0 mm, ~10 years in the model) or an
  MPD BRX1-0001 holder (CR2477, 24.5 x 7.7 mm, ~1,000 mAh, the biggest coin cell, body ~11.6 mm). 42 parts, about $13.75
  of electronics, about $33-39 a unit at 5 (estimates).
- The cell sits at one end of the back; electronics and the NFC loop share the other end, nothing metal over the loop.
- Firmware battery mode: count energy spent instead of watching the store; warn when the cell sags under 2.7 V in a redraw.
- Reese's Law: cell behind the screwed back (needs a tool) and warning labels on the back and the box.

## Milestones
1. **Firmware core + simulator** (done): needs, moods, words, gestures, energy rules, screens, unit tests.
2. **Dev kit** (about $50 of parts):
   - NUCLEO-U083RC (the same STM32U0 family)
   - Waveshare 2.13" e-paper V4 module (SSD1680)
   - LIS2DH12 breakout
   - 2 x TEMT6200 on a scrap board
   - a 1 F supercap
   - a small solar cell

   Goal: `board/` drivers (SPI panel, I2C accelerometer, ADC, RTC, Stop mode), then measure:
   - sleep current
   - redraw energy at 2.5-3.2 V
   - real lux to harvest
3. **Tune**: put the measured numbers into `sim/sim.c` and the energy rules, and re-run the 5-day simulation.
4. **Schematic + layout in KiCad** from the netlist (PDF page 11). Board v1.6: U2 as WSON-8 6 x 5, U5 + NFC loop in a
   metal-free zone, parts removed as above, LS1/LS2 the only front-side parts; then do the 1:1 paper test with the real panel.
5. **Order 5 boards** (JLC, assembled), then bring-up, then a 2-week soak by a window.
6. **Her art**: replace the placeholder face with 1-bit poses drawn from the owner's line art, stored in flash (art stays
   outside this public repo until the owner says otherwise).

## Firmware backlog
- Keep a "hungry" art set (a few poses) in the main chip, for when the store is under 2.7 V and U2 must stay off.
- Store the diary and her state in flash: wear-levelled ring and CRC; survive brown-outs.
- Load the word book from flash: about 3,000 words and 600 patterns, compiled by a tool from a text file.
- Mini-games for the double tap, and the "choose" menu actions: story, diary page, sun report, game.
- NFC: on GPO wake, read the tag's mailbox (256 B) over I2C; keep her latest diary page in the tag's 2 KB so a phone can
  read it while she sleeps; power U5 only while reading.
- Battery mode (option B): energy accounting by counting wakes and redraws; tired-battery line under 2.7 V.
- QR export page: diary and her words as QR codes on the screen (tested decodable at 2 dots per module).
- Partial refresh for small changes, if the panel allows it without ghosting; it would save energy.
