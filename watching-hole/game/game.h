#ifndef WH_GAME_H
#define WH_GAME_H
#include "wh_world.h"
#ifdef __wasm__
#define API(name) __attribute__((export_name(#name)))
#else
#define API(name)
#endif
/* A command is a single number. A trip to room N is command N. */
enum {
    VIEW=512, KNOCK=520, VALVE=523, DRAIN=527, USE=531, GIVE=532, WATCH=533,
    WAIT=534, REST=535, INSPECT=536, RAIN=541, RETURN=542, MARK=543,
    TAKE_TICKET=544, SEND=545, FIT_LOCK=548, VISITOR=551, MAIL_HOME=552,
    MAIL_LINE=553, LAST_LETTER=569,
    CHAIR=570, CHALK_LINE=571, LAMP_SLIP=572, GROUP_ONE=573, GROUP_TWO=574,
    GROUP_THREE=575, SPOON=576, STITCH=577, TURN_LIGHT=578, EAR=579,
    SOFT_KNOCK=580, PASS_SPOON=581, TWO_CUPS=582, SAUCER=583, PAPER_EDGE, LOW_DOOR, CROSS_BRIDGE,
    WING=587, POCKET_ITEM=591, TRY_ITEM=592, RUN_MACHINE=596, HUB=597, CHIME=598,
    WINDOW=602, GIVE_KEY=603, COPY_KEY=604, GOODNIGHT=605, FIND_NOTE=606, OPEN_NOTE=607, NIGHT_FERRY=608, FARE, PIER, WHEEL, CAST_OFF,
    SAIL=613, TURN_TIDE=629, LISTEN_PIER=630, REGISTER=631, CABIN=632, BOARD_TEN=640,
    PUNCH_FARE=641, PRIVACY=642, FINISH_FERRY=643, SAIL_AGAIN=644, INVITE=645, PLANK=646, LOOK_GLASS=647, SET_TABLE=648,
    PICK=649, SEAT=653, SIT=657, TAP_GLASS=658, LEAVE_DARK=659, ANSWER=660, RETURN_TABLE=661, SECTION=662, WINDOW_LENS=696, HOURS=712, OWN_LIFE=752, WATERSHED=802, ROUNDS=806, LIMIT=818, HOUSE=840, HOUSE_LIMIT=872, INNER=880, INNER_LIMIT=885, YEARS=890, YMARK=896, YEARS_LIMIT=912, PIN_SITE=52096, TEST_HEAD=48000, NIGHT_STEP=46080
};
enum {
    FLOOD=1, TAG=2, CLEARED=4, FUSE=8, LIFT=16, SIGNAL=32, LENS=64,
    RECORD=128, EYE=256, MIRROR=512, RETURNING=1024, CLOSED=2048, HOME=4096,
    SAW=8192, KEPT=16384, KITCHEN=32768, SECOND=65536, NEVER=131072, ROOF=262144
};
enum { FOUND=1, CHALK=2 };
#define BELL_ANSWER 524288
#define AWAY_BASE 1024
#define AWAY_MAX 44640
#define FLAGS(w) ((w)->state[0].object_bits)
#define TURN_CAP 20000
#define WALK_TO(r) ((r)<512?(r):NIGHT_STEP+((r)-512))
#define TICKET 4
#define DELIVERED 8
#define LOCK_BITS 6
int night_site(int area);
int night_stamp(int r);
int night_solved(const wh_world *w,int d);
int letter_count(const wh_world *w);
#define SAVE_CAP (16 + 2 * TURN_CAP)
API(key_try) int key_try(int v,int s,int cmd);
API(year_step) int year_step(int i,int k);
API(year_path) int year_path(int i,int who,int k);
int year_begin(int i);
API(year_frame) uint8_t *year_frame(int i,int who,int camera);
API(small_year_frame) uint8_t *small_year_frame(int i,int who,int camera);
API(inner_frame) uint8_t *inner_frame(int i,int mode);
API(round_step) int round_step(int i,int k);
API(small_round_frame) uint8_t *small_round_frame(int i,int who,int camera);
API(round_frame) uint8_t *round_frame(int i,int who,int camera);
int round_begin(int i);
API(forecast) int forecast(int room,int ticks);
API(street) int street(int a,int b,int k);
API(view_place) uint8_t *view_place(int room,int camera);
API(new_game) int new_game(void);
API(allowed) int allowed(int cmd);
API(play) int play(int cmd);
API(readout) int readout(int what, int id);
API(recall) int recall(int turn);
API(line) const char *line(void);
API(turn_text) const char *turn_text(int turn);
API(bell_note) const char *bell_note(int stage);
API(away_event) int away_event(int turn, int index, int what);
API(goal) const char *goal(void);
API(digest) uint32_t digest(void);
API(savebuf) uint8_t *savebuf(void);
API(encode) int encode(void);
API(decode) int decode(int len);
void draw_table(uint8_t *fb);
API(table_note) const char *table_note(void);
API(ferry_note) const char *ferry_note(void);
API(address_note) const char *address_note(void);
API(six_note) const char *six_note(void);
API(bench_note) const char *bench_note(void);
API(small_section_frame) uint8_t *small_section_frame(int r,int camera);
API(section_frame) uint8_t *section_frame(int r,int camera);
API(window_frame) uint8_t *window_frame(int r,int camera);
API(frame) uint8_t *frame(int mode);
#define SMALL_BYTES (416*240/8)
API(small_place) uint8_t *small_place(int r,int camera);
API(small_frame) uint8_t *small_frame(int mode);
API(plates_buf) uint8_t *plates_buf(void);
API(episode) int episode(int i,int k);
int memory_begin(int i);
void memory_end(void);
API(mouse_frame) uint8_t *mouse_frame(int i,int camera);
API(life_frame) uint8_t *life_frame(int i,int camera);
#define INK_SIZE (345*48000)
API(note_at) const char *note_at(int room,int cause);
API(record_text) const char *record_text(int room);
const wh_world *current(void);
int plate_at(int r);
int plate_count(const wh_world *w);
#endif
