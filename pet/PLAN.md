# Plan (dev lead's working copy)

## Decisions for the first 5 boards
**Board v1.5, "simplest board" (owner, 19 Dec): JLC places every part. The owner fits only the screen.**
- One assembler, Standard PCBA (needed for the next three items). Two-sided: only LS1/LS2 sit on the front, everything else
  on the back.
- Medium-temperature solder paste (JLC oven 210 +- 5 C, about +$32), so JLC can reflow the KXOB25 solar cells (220 C max).
  The Elna coins take 250 C but must arrive discharged (under 0.5 V); confirm with JLC before ordering.
- U1, the solar cells and the Elna coins are bought through JLC (Global Sourcing or consignment from DigiKey).
- Memory: **GD25Q128EWIGR**, 16 MB, WSON-8 6 x 5 mm, 0.8 mm tall, about $1.20 (LCSC showed ~2,800; check on order day).
  It replaces GD25WQ128ESIGR, whose 208-mil SOP-8 is up to 2.16 mm tall and 7.9 mm wide: too big for the 1.8 mm back space.
  It runs from 2.7 V, not 1.65 V: the firmware powers it only at 2.7 V or more (`energy_flash_ok`), and a small "hungry"
  set of art lives in the main chip's own flash.
- Removed for simplicity: NFC footprint (U5, ANT1, R13, C22); solar-sense divider (R6, R7, C16) - the light eyes give the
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
4. **Schematic + layout in KiCad** from the netlist (PDF page 11). Board v1.5: U2 as WSON-8 6 x 5, parts
   removed as above, LS1/LS2 the only front-side parts; then do the 1:1 paper test with the real panel.
5. **Order 5 boards** (JLC, assembled), then bring-up, then a 2-week soak by a window.
6. **Her art**: replace the placeholder face with 1-bit poses drawn from the owner's line art, stored in flash (art stays
   outside this public repo until the owner says otherwise).

## Firmware backlog
- Keep a "hungry" art set (a few poses) in the main chip, for when the store is under 2.7 V and U2 must stay off.
- Store the diary and her state in flash: wear-levelled ring and CRC; survive brown-outs.
- Load the word book from flash: about 3,000 words and 600 patterns, compiled by a tool from a text file.
- Mini-games for the double tap, and the "choose" menu actions: story, diary page, sun report, game.
- QR export page: diary and her words as QR codes on the screen (tested decodable at 2 dots per module).
- Partial refresh for small changes, if the panel allows it without ghosting; it would save energy.
