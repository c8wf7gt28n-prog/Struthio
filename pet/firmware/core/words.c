#include "words.h"
#include <stdio.h>
#include <string.h>

/* Slots: {part} time of day, {glad} a happy word, {light} how bright it is, {temp} temperature,
 * {pick} the topic picked with the light buttons, {days} days of diary, {sun} minutes of sun yesterday. */
static const char *const P_GREET_MORNING[] = {"Good {part}! I dreamed in black and white again.", "Morning! The light woke me. Hello!",
    "You're up! I'm {glad} you're here.", 0};
static const char *const P_GREET[] = {"Hi! You came back.", "Hello hello! Tap me again?", "Oh, it's you! I'm {glad}.",
    "Good {part}. What shall we do?", "Hi there. I was just thinking about you.", 0};
static const char *const P_THANK_SUN[] = {"Mm, warm light. Thank you for the sunbeam.", "The sun tastes sweet today.",
    "So bright! I'm filling right up.", 0};
static const char *const P_ASK_PLAY[] = {"Play with me? Double-tap!", "I'm a bit bored. Double-tap for a game?",
    "Let's play something. Pretty please?", 0};
static const char *const P_MISS_YOU[] = {"I missed you! Where did you go?", "There you are. It was quiet without you.",
    "You're back! I kept your spot warm.", 0};
static const char *const P_SLEEPY[] = {"Mmh... five more minutes...", "*yawn* It's sleepy time.", "Zz... oh. Hi. Zz...", 0};
static const char *const P_SURPRISED[] = {"Whoa! Earthquake!", "Eek! Gentle, gentle!", "Wheee! Okay, I'm awake now!", 0};
static const char *const P_HAPPY_PLAY[] = {"Yay! You found me! Again?", "Ha! That tickles!", "Best game ever. I win!",
    "Hee hee! Do it again!", 0};
static const char *const P_DARK_WORRY[] = {"It's dark... is anyone there?", "Could you let some light in?",
    "I'm saving my strength until morning.", 0};
static const char *const P_LOOK_LEFT[] = {"What's over there? Ooh.", "Leaning left! Hold still...", 0};
static const char *const P_LOOK_RIGHT[] = {"Wheee, sliding right!", "What's on this side? Hmm.", 0};
static const char *const P_GOODNIGHT[] = {"Goodnight. Wake me with the light.", "Sleep tight. I'll dream of you.",
    "Night night. Thank you for today.", 0};
static const char *const P_AFTER_DARK[] = {"Light! I slept so long. Hello!", "Morning... was that a whole night?", 0};
static const char *const P_LOW_ENERGY[] = {"I'm low on sun. Put me near a window?", "Tired... need light... ({left} pictures left)", 0};
static const char *const P_REMEMBER[] = {"Yesterday I got {sun} minutes of sun.", "I have kept my diary for {days} now.",
    "Remember yesterday? You tapped me {taps} times.", 0};
static const char *const P_CHOOSE[] = {"{pick}", 0};
static const char *const P_IDLE[] = {"I wonder what clouds feel like.", "It's {temp} in here. Just right.",
    "If I had a garden I'd grow sunflowers.", "Counting dots... 1, 2, 30,500!", "Did you know I'm made of light?", 0};

static const char *const *const TABLE[I__COUNT] = {
    P_GREET_MORNING, P_GREET, P_THANK_SUN, P_ASK_PLAY, P_MISS_YOU, P_SLEEPY, P_SURPRISED, P_HAPPY_PLAY,
    P_DARK_WORRY, P_LOOK_LEFT, P_LOOK_RIGHT, P_GOODNIGHT, P_AFTER_DARK, P_LOW_ENERGY, P_REMEMBER, P_CHOOSE, P_IDLE};

static const char *const PICKS[4] = {"< Talk about the sun? >", "< Hear a story? >", "< See my diary? >", "< Play a game? >"};

static uint8_t last_used[I__COUNT];

int words_count(intent_t i) { int n = 0; while (TABLE[i][n]) n++; return n; }
const char *words_pattern(intent_t i, int k) { return TABLE[i][k]; }

static const char *part_of_day(uint8_t h) {
    return h < 5 ? "night" : h < 12 ? "morning" : h < 17 ? "afternoon" : h < 21 ? "evening" : "night";
}

static void append(char *out, size_t *len, const char *s) {
    while (*s && *len < WORDS_MAX - 1) out[(*len)++] = *s++;
    out[*len] = 0;
}

void words_say(brain_t *b, intent_t i, const words_ctx_t *ctx, char *out) {
    if (i >= I__COUNT) { out[0] = 0; return; }
    int n = words_count(i), k = (int)(rng_next(&b->rng) % (uint32_t)n);
    if (n > 1 && k == last_used[i]) k = (k + 1) % n;
    last_used[i] = (uint8_t)k;
    const char *p = TABLE[i][k];
    size_t len = 0; out[0] = 0;
    static const char *const glad[] = {"happy", "glad", "so glad"};
    const day_rec_t *y = b->diary_n ? &b->diary[b->diary_n - 1] : 0;
    char num[24];
    while (*p && len < WORDS_MAX - 1) {
        if (*p != '{') { out[len++] = *p++; out[len] = 0; continue; }
        const char *e = strchr(p, '}');
        if (!e) break;
        size_t sl = (size_t)(e - p - 1);
        if (!strncmp(p + 1, "part", sl)) append(out, &len, part_of_day(ctx->hour));
        else if (!strncmp(p + 1, "glad", sl)) append(out, &len, glad[rng_next(&b->rng) % 3]);
        else if (!strncmp(p + 1, "temp", sl)) { snprintf(num, sizeof num, "%d C", (ctx->temp_c10 + 5) / 10); append(out, &len, num); }
        else if (!strncmp(p + 1, "pick", sl)) append(out, &len, PICKS[b->choice % 4]);
        else if (!strncmp(p + 1, "days", sl)) { snprintf(num, sizeof num, "%u day%s", (unsigned)b->diary_n, b->diary_n == 1 ? "" : "s"); append(out, &len, num); }
        else if (!strncmp(p + 1, "sun", sl)) { snprintf(num, sizeof num, "%u", y ? (unsigned)y->sun_min : 0u); append(out, &len, num); }
        else if (!strncmp(p + 1, "taps", sl)) { snprintf(num, sizeof num, "%u", y ? (unsigned)y->taps : 0u); append(out, &len, num); }
        else if (!strncmp(p + 1, "left", sl)) { snprintf(num, sizeof num, "%lu", (unsigned long)ctx->redraws_left); append(out, &len, num); }
        p = e + 1;
    }
}
