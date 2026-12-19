#include "brain.h"
#include <string.h>

uint32_t rng_next(uint32_t *s) { /* xorshift32 */
    uint32_t x = *s ? *s : 0x9e3779b9u;
    x ^= x << 13; x ^= x >> 17; x ^= x << 5;
    return *s = x;
}

static int16_t clampi(int v, int lo, int hi) { return (int16_t)(v < lo ? lo : v > hi ? hi : v); }

const char *mood_name(mood_t m) {
    static const char *n[] = {"happy", "calm", "sleepy", "lonely", "bored", "excited", "shy", "sad", "asleep"};
    return m < M__COUNT ? n[m] : "?";
}

const char *intent_name(intent_t i) {
    static const char *n[] = {"greet-morning", "greet", "thank-sun", "ask-play", "miss-you", "sleepy", "surprised",
                              "happy-play", "dark-worry", "look-left", "look-right", "goodnight", "morning-after-dark",
                              "low-energy", "remember", "choose", "idle-thought"};
    return i < I__COUNT ? n[i] : "-";
}

void brain_init(brain_t *b, uint32_t seed, uint32_t now_s) {
    memset(b, 0, sizeof *b);
    b->rng = seed ? seed : 1;
    for (int i = 0; i < 4; i++) rng_next(&b->rng);
    b->curious = (uint8_t)(rng_next(&b->rng) >> 24);
    b->shy = (uint8_t)(rng_next(&b->rng) >> 24);
    b->cheer = (uint8_t)(rng_next(&b->rng) >> 24);
    for (int i = 0; i < N__COUNT; i++) b->need[i] = 600;
    b->bond = 100;
    b->last_seen_s = b->last_tick_s = now_s;
    b->today = (uint16_t)(now_s / 86400u);
    b->day.day = b->today;
    b->mood = M_CALM;
}

static void close_day(brain_t *b) {
    if (b->diary_n < BRAIN_DIARY) b->diary[b->diary_n++] = b->day;
    else { memmove(b->diary, b->diary + 1, sizeof(day_rec_t) * (BRAIN_DIARY - 1)); b->diary[BRAIN_DIARY - 1] = b->day; }
    memset(&b->day, 0, sizeof b->day);
}

mood_t brain_mood(const brain_t *b) {
    if (b->asleep) return M_ASLEEP;
    const int16_t *n = b->need;
    if (n[N_REST] < 200) return M_SLEEPY;
    if (n[N_CHAT] < 200 && b->bond > 300) return M_LONELY;
    if (n[N_SUN] < 150) return M_SAD;
    if (n[N_PLAY] < 220) return M_BORED;
    int avg = (n[N_SUN] + n[N_PLAY] + n[N_CHAT] + n[N_REST]) / 4;
    if (avg > 760) return b->cheer > 120 ? M_EXCITED : M_HAPPY;
    if (avg > 560) return M_HAPPY;
    return M_CALM;
}

void brain_tick(brain_t *b, uint32_t now_s, uint16_t lux, uint8_t hour) {
    uint32_t dt = now_s - b->last_tick_s;
    if (dt == 0) return;
    if (dt > 86400u) dt = 86400u;
    b->last_tick_s = now_s;
    uint16_t day = (uint16_t)(now_s / 86400u);
    if (day != b->today) { close_day(b); b->today = day; b->day.day = day; }
    /* per-hour rates, scaled to dt (all integer: rate * dt / 3600) */
    int sun = lux > 50 ? (int)(lux > 2000 ? 2000 : lux) / 10 : -25;      /* light feeds her, dark slowly hungers */
    int play = -40, chat = -30;
    int rest = (lux < 20 || b->asleep) ? 120 : (hour >= 21 || hour < 6) ? -60 : -15;
    if (b->asleep) { play = -5; chat = -5; }
    b->need[N_SUN] = clampi(b->need[N_SUN] + sun * (int)dt / 3600, 0, 1000);
    b->need[N_PLAY] = clampi(b->need[N_PLAY] + play * (int)dt / 3600, 0, 1000);
    b->need[N_CHAT] = clampi(b->need[N_CHAT] + chat * (int)dt / 3600, 0, 1000);
    b->need[N_REST] = clampi(b->need[N_REST] + rest * (int)dt / 3600, 0, 1000);
    if (lux > 50) b->day.sun_min = (uint16_t)(b->day.sun_min + dt / 60);
    /* she falls asleep on her own in the dark when tired; wakes with light in the morning */
    if (!b->asleep && lux < 10 && (b->need[N_REST] < 500 || hour >= 21 || hour < 6)) b->asleep = 1;
    /* she wakes on her own only for morning daylight, never for an evening lamp */
    if (b->asleep && lux > 100 && b->need[N_REST] > 800 && hour >= 6 && hour < 12) b->asleep = 0;
    b->mood = brain_mood(b);
    if (b->mood > b->day.peak_mood) b->day.peak_mood = (uint8_t)b->mood;
}

intent_t brain_gesture(brain_t *b, gesture_t g, uint32_t now_s, uint8_t hour) {
    uint32_t away = now_s - b->last_seen_s;
    b->last_seen_s = now_s;
    b->bond = clampi(b->bond + 4, 0, 1000);
    if (b->asleep && g != G_FACE_DOWN) {
        if (g == G_SHAKE || g == G_DOUBLE_TAP || (hour >= 6 && hour < 21)) b->asleep = 0;
        else return I_SLEEPY; /* a gentle tap at night: she mumbles and keeps sleeping */
    }
    intent_t say;
    switch (g) {
    case G_TAP:
        b->day.taps++; b->need[N_CHAT] = clampi(b->need[N_CHAT] + 120, 0, 1000);
        if (away > 6u * 3600u && b->bond > 250) say = I_MISS_YOU;
        else if (hour >= 5 && hour < 10 && b->day.taps == 1) say = I_GREET_MORNING;
        else say = I_GREET;
        break;
    case G_DOUBLE_TAP:
        b->day.plays++; b->need[N_PLAY] = clampi(b->need[N_PLAY] + 220, 0, 1000);
        b->need[N_REST] = clampi(b->need[N_REST] - 30, 0, 1000); say = I_HAPPY_PLAY; break;
    case G_SHAKE:
        b->need[N_REST] = clampi(b->need[N_REST] - 60, 0, 1000); say = I_SURPRISED; break;
    case G_TILT_LEFT: say = I_LOOK_LEFT; break;
    case G_TILT_RIGHT: say = I_LOOK_RIGHT; break;
    case G_FACE_DOWN: b->asleep = 1; say = I_GOODNIGHT; break;
    case G_FACE_UP: say = (hour >= 6 && hour < 21) ? I_GREET : I_SLEEPY; if (hour >= 6 && hour < 21) b->asleep = 0; break;
    case G_COVER_LEFT: b->choice = (uint8_t)(b->choice + 3) % 4; b->day.chats++;
        b->need[N_CHAT] = clampi(b->need[N_CHAT] + 80, 0, 1000); say = I_CHOOSE; break;
    case G_COVER_RIGHT: b->choice = (uint8_t)(b->choice + 1) % 4; b->day.chats++;
        b->need[N_CHAT] = clampi(b->need[N_CHAT] + 80, 0, 1000); say = I_CHOOSE; break;
    default: say = I_GREET;
    }
    b->mood = brain_mood(b);
    if (g == G_SHAKE && b->mood != M_ASLEEP) b->mood = M_EXCITED;
    if (g == G_TAP && b->shy > 200 && b->bond < 300) b->mood = M_SHY;
    return say;
}

/* Weighted choice: each candidate gets a weight from her needs and personality; pick one in proportion
 * (a softmax without floats). Most wakes return I__COUNT: she only speaks when it is worth a redraw. */
intent_t brain_wants_to_say(brain_t *b, uint32_t now_s, uint16_t lux, uint8_t hour, int low_energy) {
    if (b->asleep) return I__COUNT;
    if (low_energy) return I_LOW_ENERGY;
    uint32_t w[I__COUNT]; memset(w, 0, sizeof w);
    const int16_t *n = b->need;
    if (lux < 10 && n[N_SUN] < 400) w[I_DARK_WORRY] = 40;
    if (lux > 800 && n[N_SUN] > 700) w[I_THANK_SUN] = 30;
    if (n[N_PLAY] < 300) w[I_ASK_PLAY] = (uint32_t)(300 - n[N_PLAY]) / 4 + b->curious / 16;
    if (n[N_CHAT] < 250 && now_s - b->last_seen_s > 3u * 3600u) w[I_MISS_YOU] = (uint32_t)(250 - n[N_CHAT]) / 5 + b->bond / 50;
    if (n[N_REST] < 250 || hour >= 22) w[I_SLEEPY] = 25;
    if (b->diary_n > 0 && hour >= 17 && hour < 21) w[I_REMEMBER] = 8 + b->curious / 32;
    w[I_IDLE_THOUGHT] = 6 + b->curious / 32;
    uint32_t total = 0;
    for (int i = 0; i < I__COUNT; i++) total += w[i];
    /* chance to speak at all on this wake: grows with how strongly she wants something */
    uint32_t r = rng_next(&b->rng) % 1000u;
    if (r >= total) return I__COUNT;
    uint32_t pick = rng_next(&b->rng) % total;
    for (int i = 0; i < I__COUNT; i++) { if (pick < w[i]) return (intent_t)i; pick -= w[i]; }
    return I__COUNT;
}
