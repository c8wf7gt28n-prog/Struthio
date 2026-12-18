/*
 * smoke_core.c — the core linked with the real renderer (core/scene.c,
 * core/draw.c, core/font.c) instead of test/stub_render.c: three days of her
 * life with a look every evening, a held near glass until she turns, and every
 * frame the core asks for drawn by the real code. Checks only that nothing
 * breaks: each redraw leaves ink on the frame, the state stays valid.
 *
 * Build and run: make smoke
 */
#include <stdio.h>
#include <stdlib.h>
#include "../core/kas.h"

#define FAIL(...) do { printf("FAIL %s:%d: ", __FILE__, __LINE__); \
                       printf(__VA_ARGS__); printf("\n"); exit(1); } while (0)

static kas_state *S;
static kas_input  in;
static uint64_t   ms;
static unsigned   draws, blank;

static void step(void)
{
    in.ms = (uint32_t)ms;
    in.unix_s = 1797379200u + (uint32_t)(ms / 1000u);   /* 2026-12-16 00:00 UTC */
    {
        uint32_t mod = (in.unix_s / 60u) % 1440u;
        in.face_lux = (mod >= 420u && mod < 1380u) ? 150u : 0u;
        in.back_lux = (mod >= 480u && mod < 960u) ? 500u : 0u;
    }
    kas_output o = kas_step(S, &in);
    in.knocks = 0;
    if (o.redraw) {
        const uint8_t *fb = kas_fb(S);
        unsigned ink = 0;
        draws++;
        for (unsigned i = 0; i < KAS_FB_BYTES; i++)
            ink += fb[i] ? 1u : 0u;
        if (ink == 0u)
            blank++;
    }
}

static void run(uint32_t span_ms, uint32_t every)
{
    for (uint32_t t = 0; t < span_ms; t += every) {
        ms += every;
        step();
    }
}

static void hold(uint32_t span_ms)
{
    in.pad = 1;
    run(span_ms, 250);
    in.pad = 0;
    run(1000, 250);
}

int main(void)
{
    static uint8_t blob[KAS_STATE_BYTES];
    S = (kas_state *)(void *)blob;
    if (kas_state_size() > sizeof blob)
        FAIL("state too big");
    kas_init(S, 7u, 21u);
    ms = 1000;
    step();
    for (int day = 0; day < 3; day++) {
        /* to 21:05 of this day */
        uint64_t to = (uint64_t)day * 86400000u + (21u * 3600u + 5u * 60u) * 1000u;
        while (ms + 60000u <= to) {
            ms += 60000u;
            step();
        }
        in.lifted = 1;
        run(2000, 250);
        hold(4000);                 /* far */
        hold(day == 2 ? 60000 : 4000);  /* near; on the third night, held long */
        in.knocks = 3;
        step();
        in.lifted = 0;
        run(12000, 1000);
        to = (uint64_t)(day + 1) * 86400000u;
        while (ms + 60000u <= to) {
            ms += 60000u;
            step();
        }
    }
    if (!kas_valid(S))
        FAIL("state not valid");
    if (draws == 0u || blank)
        FAIL("%u draws, %u blank", draws, blank);
    printf("smoke: three days with the real renderer, %u frames drawn, none blank\n", draws);
    return 0;
}
