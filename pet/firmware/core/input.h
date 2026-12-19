/* Input: turns accelerometer interrupts and light readings into gestures.
 * No buttons and no touch: tap, double-tap, shake, tilt, face-down, and covering one of the two front light sensors.
 * Both sensors sit at the end of the screen away from the ribbon (board v1.4): LS1 upper, LS2 lower when she lies in
 * landscape; stood in portrait they sit side by side under the screen. G_COVER_LEFT is LS1, G_COVER_RIGHT is LS2;
 * the firmware maps them to back / next using the motion sensor's idea of which way up she is. */
#pragma once
#include <stdint.h>

typedef enum {
    G_NONE = 0, G_TAP, G_DOUBLE_TAP, G_SHAKE, G_TILT_LEFT, G_TILT_RIGHT, G_FACE_DOWN, G_FACE_UP,
    G_COVER_LEFT, G_COVER_RIGHT, G__COUNT
} gesture_t;

/* What the LIS2DH12 interrupt logic reports (click, 6D and activity engines). */
typedef enum { ACC_TAP, ACC_DOUBLE_TAP, ACC_ACTIVITY, ACC_POS_FLAT, ACC_POS_FACE_DOWN, ACC_POS_LEFT, ACC_POS_RIGHT, ACC_POS_UPRIGHT } acc_event_t;

#define IN_SHAKE_COUNT     3     /* activity bursts ... */
#define IN_SHAKE_WINDOW_MS 1500  /* ... within this window = shake */
#define IN_FACE_DOWN_MS    2000  /* face-down must be held this long */
#define IN_COVER_PCT       35    /* covered sensor reads below 35 % of its baseline ... */
#define IN_OPEN_PCT        70    /* ... while the other stays above 70 % of its own */
#define IN_COVER_MS        800   /* held this long: a slow button */
#define IN_MIN_BASELINE    40    /* too dark to tell a hand from the night: covers are ignored */

typedef struct {
    uint32_t act_t[IN_SHAKE_COUNT]; uint8_t act_n;
    uint32_t face_down_since; uint8_t face_down, face_down_sent;
    uint32_t base1, base2;        /* light baselines x16 (slow average while uncovered) */
    uint32_t cover_since; int8_t cover_side; uint8_t cover_sent;
} input_t;

void input_init(input_t *in);
gesture_t input_accel(input_t *in, uint32_t t_ms, acc_event_t ev);
/* Feed the two front sensors (ADC counts). Call every 100-200 ms while awake and lit. */
gesture_t input_light(input_t *in, uint32_t t_ms, uint16_t ls1, uint16_t ls2);
/* Call regularly while face-down so the hold time can complete. */
gesture_t input_poll(input_t *in, uint32_t t_ms);
const char *gesture_name(gesture_t g);
