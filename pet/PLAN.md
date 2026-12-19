# Plan (dev lead's working copy)

## Decisions for the first 5 boards
- Clamp: TPS3839G33 (in stock) rather than XC6136C32 (out of stock). It holds the store at 3.08 V instead of 3.2 V, which costs
  about 15 % of the stored energy. Switch to the XC6136C32 when it can be bought.
- Memory: GD25WQ128ESIGR, 16 MB, SOP-8. It is in stock, cheaper than the 8 MB part, and works down to 1.65 V.
- NFC: the board leaves room for it, but it is not fitted on the first 5. Its standby current (76 uA) needs its own power
  switch, and the part is out of stock.
- U1 and the solar cells come from DigiKey and are consigned to JLC.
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
4. **Schematic + layout in KiCad** from the netlist (PDF page 11). Redraw with U2 as SOP-8, then do the 1:1 paper test with the
   real panel.
5. **Order 5 boards** (JLC, assembled), then bring-up, then a 2-week soak by a window.
6. **Her art**: replace the placeholder face with 1-bit poses drawn from the owner's line art, stored in flash (art stays
   outside this public repo until the owner says otherwise).

## Firmware backlog
- Store the diary and her state in flash: wear-levelled ring and CRC; survive brown-outs.
- Load the word book from flash: about 3,000 words and 600 patterns, compiled by a tool from a text file.
- Mini-games for the double tap, and the "choose" menu actions: story, diary page, sun report, game.
- QR export page: diary and her words as QR codes on the screen (tested decodable at 2 dots per module).
- Partial refresh for small changes, if the panel allows it without ghosting; it would save energy.
