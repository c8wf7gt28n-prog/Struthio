#include "input.h"
#include <string.h>

void input_init(input_t *in) { memset(in, 0, sizeof *in); }

const char *gesture_name(gesture_t g) {
    static const char *n[] = {"none", "tap", "double-tap", "shake", "tilt-left", "tilt-right", "face-down", "face-up",
                              "cover-left", "cover-right"};
    return g < G__COUNT ? n[g] : "?";
}

gesture_t input_accel(input_t *in, uint32_t t_ms, acc_event_t ev) {
    switch (ev) {
    case ACC_TAP: return G_TAP;
    case ACC_DOUBLE_TAP: return G_DOUBLE_TAP;
    case ACC_ACTIVITY: {
        if (in->act_n < IN_SHAKE_COUNT) in->act_t[in->act_n++] = t_ms;
        else { memmove(in->act_t, in->act_t + 1, sizeof(uint32_t) * (IN_SHAKE_COUNT - 1)); in->act_t[IN_SHAKE_COUNT - 1] = t_ms; }
        if (in->act_n == IN_SHAKE_COUNT && t_ms - in->act_t[0] <= IN_SHAKE_WINDOW_MS) { in->act_n = 0; return G_SHAKE; }
        return G_NONE;
    }
    case ACC_POS_FACE_DOWN:
        if (!in->face_down) { in->face_down = 1; in->face_down_since = t_ms; in->face_down_sent = 0; }
        return G_NONE;
    case ACC_POS_FLAT: case ACC_POS_UPRIGHT: {
        int was = in->face_down && in->face_down_sent;
        in->face_down = 0;
        return was ? G_FACE_UP : G_NONE;
    }
    case ACC_POS_LEFT: in->face_down = 0; return G_TILT_LEFT;
    case ACC_POS_RIGHT: in->face_down = 0; return G_TILT_RIGHT;
    }
    return G_NONE;
}

gesture_t input_poll(input_t *in, uint32_t t_ms) {
    if (in->face_down && !in->face_down_sent && t_ms - in->face_down_since >= IN_FACE_DOWN_MS) {
        in->face_down_sent = 1; return G_FACE_DOWN;
    }
    return G_NONE;
}

gesture_t input_light(input_t *in, uint32_t t_ms, uint16_t ls1, uint16_t ls2) {
    uint32_t a = (uint32_t)ls1 * 16, b = (uint32_t)ls2 * 16;
    if (!in->base1) { in->base1 = a; in->base2 = b; }
    int side = 0;
    if (in->base1 / 16 >= IN_MIN_BASELINE && in->base2 / 16 >= IN_MIN_BASELINE) {
        int c1 = a * 100 < in->base1 * IN_COVER_PCT, o1 = a * 100 > in->base1 * IN_OPEN_PCT;
        int c2 = b * 100 < in->base2 * IN_COVER_PCT, o2 = b * 100 > in->base2 * IN_OPEN_PCT;
        if (c1 && o2) side = -1; else if (c2 && o1) side = 1;
    }
    if (side == 0) {
        /* uncovered (or both dimmed together, e.g. a cloud or a lamp): follow the room slowly */
        in->base1 += ((int32_t)a - (int32_t)in->base1) / 8;
        in->base2 += ((int32_t)b - (int32_t)in->base2) / 8;
        in->cover_side = 0; in->cover_sent = 0;
        return G_NONE;
    }
    if (side != in->cover_side) { in->cover_side = (int8_t)side; in->cover_since = t_ms; in->cover_sent = 0; }
    if (!in->cover_sent && t_ms - in->cover_since >= IN_COVER_MS) {
        in->cover_sent = 1; return side < 0 ? G_COVER_LEFT : G_COVER_RIGHT;
    }
    return G_NONE;
}
