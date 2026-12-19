/* Word engine: short sentences from templates with slots, chosen by intent and mood.
 * The full dictionary (about 3,000 words, 600 patterns) will live in the 16 MB flash; this is the built-in core set. */
#pragma once
#include <stdint.h>
#include "brain.h"

#define WORDS_MAX 96

typedef struct { uint8_t hour, minute; int16_t temp_c10; uint16_t lux; uint32_t redraws_left; } words_ctx_t;

/* Writes one sentence into out (at most WORDS_MAX-1 chars). Never repeats the previous pattern for an intent. */
void words_say(brain_t *b, intent_t i, const words_ctx_t *ctx, char *out);
/* For tests: how many patterns an intent has. */
int words_count(intent_t i);
const char *words_pattern(intent_t i, int k);
