/* PC simulator: runs the real firmware core through simulated days with a light and energy model,
 * scripted gestures, and saves every screen she draws as a 250 x 122 PBM image.
 * Model numbers are ESTIMATES until measured on the dev kit; they are all here, in one place. */
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "../core/pet.h"

/* ---- energy model (estimates) ---- */
#define C_F            1.2      /* 6 x 0.2 F */
#define V_CLAMP        3.08     /* TPS3839G33 trip point (first build) */
#define V_RESTART      2.60     /* after a brown-out she restarts when the store is back to this */
#define P_SLEEP_W      10e-6    /* MCU Stop + RTC ~1 uA, accel ~2 uA at 1 Hz, clamp 0.2 uA, flash 0.1 uA, leakage; x 3 V */
#define E_WAKE_J       150e-6   /* one think: ~3 ms awake at ~3 mA plus ADC reads */
#define E_GESTURE_J    300e-6   /* reading the gesture, light sensors */
#define E_REDRAW_J     30e-3    /* full refresh of the 2.13" panel */
#define HARVEST_W_LUX  0.12e-6  /* 4 cells, ~4.9 cm2: ~0.12 uW per lux indoors after the diode (estimate) */

typedef struct { int day; int h, m; gesture_t g; } script_t;
static const script_t SCRIPT[] = {
    {0, 7, 40, G_TAP}, {0, 8, 5, G_TILT_LEFT}, {0, 12, 15, G_DOUBLE_TAP}, {0, 12, 16, G_DOUBLE_TAP},
    {0, 15, 30, G_SHAKE}, {0, 19, 0, G_COVER_RIGHT}, {0, 19, 1, G_COVER_RIGHT}, {0, 19, 2, G_TAP}, {0, 22, 30, G_FACE_DOWN},
    {1, 9, 0, G_FACE_UP}, {1, 9, 1, G_TAP}, {1, 18, 30, G_TAP}, {1, 18, 31, G_COVER_LEFT},
    {2, 7, 50, G_TAP}, {2, 13, 0, G_DOUBLE_TAP},
    {4, 10, 30, G_TAP},
};

/* Room light: a window by day (day 1 cloudy), a lamp in the evening; on day 2 at 20:00 she goes in a drawer
 * until day 4 at 10:00 (38 hours of darkness) to test that she survives and wakes up. */
static double lux_at(long t) {
    int day = (int)(t / 86400); double h = (double)(t % 86400) / 3600.0;
    double drawer_from = 2 * 86400 + 20 * 3600, drawer_to = 4 * 86400 + 10 * 3600;
    if (t >= drawer_from && t < drawer_to) return 0;
    double lux = 0;
    if (h > 6.5 && h < 18.5) lux = 1500 * sin(M_PI * (h - 6.5) / 12.0) * (day == 1 ? 0.35 : 1.0) + 80;
    if (h >= 18.5 && h < 23.0) lux = 200;
    return lux;
}

static void save_pbm(const fb_t *f, const char *dir, int n, long t, const char *why) {
    char path[256];
    snprintf(path, sizeof path, "%s/%03d_d%ld_%02ld%02ld_%s.pbm", dir, n, t / 86400, (t / 3600) % 24, (t / 60) % 60, why);
    FILE *o = fopen(path, "wb");
    if (!o) { perror(path); exit(1); }
    fprintf(o, "P4\n%d %d\n", FB_W, FB_H);
    for (int y = 0; y < FB_H; y++) fwrite(f->px[y], 1, (FB_W + 7) / 8, o);
    fclose(o);
}

int main(int argc, char **argv) {
    const char *out = argc > 1 ? argv[1] : "sim_out";
    long days = argc > 2 ? atol(argv[2]) : 5;
    uint32_t seed = argc > 3 ? (uint32_t)strtoul(argv[3], 0, 0) : 0x5eed1234u;
    char logp[256]; snprintf(logp, sizeof logp, "%s/log.csv", out);
    FILE *log = fopen(logp, "w");
    if (!log) { perror(logp); return 1; }
    fprintf(log, "t_s,day,hhmm,lux,store_mV,mood,sun,play,chat,rest,bond,event,line\n");

    double v = 2.9;              /* she arrives part-charged */
    int alive = 1, frames = 0, brownouts = 0;
    double v_min = v, e_in = 0, e_redraw = 0, e_other = 0;
    long dark_alive_s = 0, t_end = days * 86400;
    pet_t pet; fb_t fb; world_t w = {0, (uint16_t)(v * 1000), (uint16_t)lux_at(0), 210};
    pet_init(&pet, seed, &w);
    long next_wake = 0; size_t si = 0;
    for (long t = 0; t < t_end; t++) {
        double lux = lux_at(t);
        /* energy flows every second */
        double e = 0.5 * C_F * v * v + HARVEST_W_LUX * lux * 1.0 - (alive ? P_SLEEP_W : 1e-6) * 1.0;
        e_in += HARVEST_W_LUX * lux; e_other += alive ? P_SLEEP_W : 1e-6;
        v = sqrt(2 * e / C_F);
        if (v > V_CLAMP) v = V_CLAMP;
        if (alive && v < EN_BROWNOUT_mV / 1000.0) { alive = 0; brownouts++; fprintf(log, "%ld,,,,%d,,,,,,,brown-out,\n", t, (int)(v * 1000)); }
        if (!alive && v >= V_RESTART) { alive = 1; next_wake = t; fprintf(log, "%ld,,,,%d,,,,,,,restart,\n", t, (int)(v * 1000)); }
        if (alive && lux < 10) dark_alive_s++;
        if (v < v_min) v_min = v;
        if (!alive) continue;
        w.now_s = (uint32_t)t; w.store_mv = (uint16_t)(v * 1000); w.lux = (uint16_t)lux;
        w.temp_c10 = (int16_t)(200 + 30 * sin(2 * M_PI * ((t % 86400) / 86400.0 - 0.3)));
        int redraw = 0; const char *ev = 0; char evbuf[32];
        if (si < sizeof SCRIPT / sizeof SCRIPT[0] && t == SCRIPT[si].day * 86400L + SCRIPT[si].h * 3600L + SCRIPT[si].m * 60L) {
            gesture_t g = SCRIPT[si++].g;
            double e2 = 0.5 * C_F * v * v - E_GESTURE_J; v = sqrt(2 * (e2 > 0 ? e2 : 0) / C_F); e_other += E_GESTURE_J;
            w.store_mv = (uint16_t)(v * 1000);
            redraw = pet_gesture(&pet, g, &w);
            snprintf(evbuf, sizeof evbuf, "%s", gesture_name(g)); ev = evbuf;
        } else if (t >= next_wake) {
            double e2 = 0.5 * C_F * v * v - E_WAKE_J; v = sqrt(2 * (e2 > 0 ? e2 : 0) / C_F); e_other += E_WAKE_J;
            w.store_mv = (uint16_t)(v * 1000);
            redraw = pet_tick(&pet, &w);
            next_wake = t + pet_next_wake_s(&pet, &w);
            ev = redraw ? "wake" : 0;
        }
        if (redraw) {
            pet_draw(&pet, &w, &fb);
            double e2 = 0.5 * C_F * v * v - E_REDRAW_J; v = sqrt(2 * (e2 > 0 ? e2 : 0) / C_F); e_redraw += E_REDRAW_J;
            save_pbm(&fb, out, frames++, t, ev ? ev : "draw");
        }
        if (ev || t % 1800 == 0) {
            const int16_t *n = pet.brain.need;
            fprintf(log, "%ld,%ld,%02ld%02ld,%d,%d,%s,%d,%d,%d,%d,%d,%s,\"%s\"\n", t, t / 86400, (t / 3600) % 24, (t / 60) % 60,
                    (int)lux, (int)(v * 1000), mood_name(pet.brain.mood), n[N_SUN], n[N_PLAY], n[N_CHAT], n[N_REST], pet.brain.bond,
                    ev ? ev : "", redraw ? pet.line : "");
        }
    }
    fclose(log);
    printf("simulated %ld days, seed 0x%08x\n", days, (unsigned)seed);
    printf("redraws %d (%.1f a day), brown-outs %d, lowest store %.2f V, end %.2f V\n", frames, frames / (double)days, brownouts, v_min, v);
    printf("energy: harvested %.2f J, screen %.2f J, sleep+thinking %.2f J\n", e_in, e_redraw, e_other);
    printf("awake in the dark %.1f h; personality curious %u shy %u cheer %u; diary days %u\n", dark_alive_s / 3600.0,
           pet.brain.curious, pet.brain.shy, pet.brain.cheer, pet.brain.diary_n);
    return 0;
}
