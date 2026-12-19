/* Energy rules. The store is 6 x 0.2 F coins (1.2 F), usable between the clamp (about 3.1-3.2 V) and 2.5 V.
 * Everything here works on millivolts read from VREFINT, so it runs the same on the board and in the simulator. */
#pragma once
#include <stdint.h>

#define EN_STORE_mF        1200u   /* 6 x 200 mF */
#define EN_FLOOR_mV        2500u   /* below this the panel will not refresh reliably */
#define EN_REDRAW_uJ       30000u  /* one full refresh of the 2.13" panel (estimate: measure on the dev kit) */
#define EN_BROWNOUT_mV     2400u   /* MCU brown-out reset */
#define EN_FLASH_MIN_mV    2700u   /* U2 GD25Q128EWIGR runs from 2.7 V: below it, use the art kept in the main chip */

typedef enum { EN_FULL, EN_OK, EN_LOW, EN_CRITICAL } en_level_t;

en_level_t energy_level(uint16_t mv);
const char *energy_level_name(en_level_t l);
uint32_t energy_stored_uJ(uint16_t mv);        /* energy above the 2.5 V floor */
uint32_t energy_redraws_left(uint16_t mv);
int      energy_can_redraw(uint16_t mv);        /* 1 if a refresh leaves us above the floor with margin */
uint32_t energy_wake_period_s(en_level_t l);    /* how often she wakes up to think */
uint32_t energy_min_redraw_gap_s(en_level_t l); /* fewest seconds between two unprompted redraws */
uint8_t  energy_bars(uint16_t mv);              /* 0..4 for the status bar */
int      energy_flash_ok(uint16_t mv);          /* 1 if the 16 MB flash may be powered and read */
