#include "energy.h"

en_level_t energy_level(uint16_t mv) {
    if (mv >= 3000) return EN_FULL;
    if (mv >= 2800) return EN_OK;
    if (mv >= 2620) return EN_LOW;
    return EN_CRITICAL;
}

const char *energy_level_name(en_level_t l) {
    static const char *n[] = {"full", "ok", "low", "critical"};
    return n[l];
}

uint32_t energy_stored_uJ(uint16_t mv) {
    if (mv <= EN_FLOOR_mV) return 0;
    /* E = C/2 (V^2 - Vf^2); C in mF, V in mV -> mF * mV^2 = 1e-3 F * 1e-6 V^2 = 1e-9 J = 1e-3 uJ */
    uint64_t v2 = (uint64_t)mv * mv - (uint64_t)EN_FLOOR_mV * EN_FLOOR_mV;
    return (uint32_t)((uint64_t)EN_STORE_mF * v2 / 2u / 1000u);
}

uint32_t energy_redraws_left(uint16_t mv) { return energy_stored_uJ(mv) / EN_REDRAW_uJ; }

int energy_can_redraw(uint16_t mv) {
    /* keep one redraw in hand so she can always show "sleeping" before the dark */
    return mv >= 2620 && energy_redraws_left(mv) >= 2;
}

uint32_t energy_wake_period_s(en_level_t l) {
    static const uint32_t p[] = {60, 120, 600, 3600};
    return p[l];
}

uint32_t energy_min_redraw_gap_s(en_level_t l) {
    static const uint32_t g[] = {45 * 60, 90 * 60, 3 * 3600, 0xffffffffu};
    return g[l];
}

uint8_t energy_bars(uint16_t mv) {
    if (mv >= 3000) return 4;
    if (mv >= 2850) return 3;
    if (mv >= 2700) return 2;
    if (mv >= 2580) return 1;
    return 0;
}

int energy_flash_ok(uint16_t mv) { return mv >= EN_FLASH_MIN_mV; }
