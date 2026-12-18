/*
 * berths.c — the first region, the Berths (B2), as data.
 *
 * Sixteen places (world design A, section k, with the Lamp Room behind the
 * first gate as ruling F23 moves it), the doors between them, her first three
 * weeks of walking, her lines, the pages she leans over, and the art_slot
 * phrases that name the authored plate each placeholder frame stands in for.
 *
 * Every phrase is one plain sentence. Code never draws a body: the renderer
 * draws a plain silhouette, and only the art_slot text says what the plate is.
 *
 * The schedule follows the day-one design round (notes/council/day1_*.md):
 * she wakes on day 1, finds her coat, chalks the doors, finds a lamp, and
 * that first night washes at the trough, which faces the near glass. Day 4
 * the Watch Desk; day 6 the Cold Lock gives; day 16 she closes valve 09 and
 * the Thaw runs six lit days. The text and the order are starting material
 * for the writer, not canon.
 */
#include "state.h"

/* ---- The sixteen places --------------------------------------------------- */
static const kas_place_info k_places[P_COUNT] = {
    /* name             stamp    flags                            page      */
    { "Wake Room",     "B2-01", PL_PRIVATE | PL_NEAR | PL_CAMP, PG_NONE },
    { "The Round",     "B2-02", 0,                              PG_NONE },
    { "Cold Lock",     "B2-03", PL_COLD,                        PG_NONE },
    { "Berth Hall",    "B2-04", PL_COLD,                        PG_NONE },
    { "Tag Wall",      "B2-05", PL_COLD,                        PG_TAGS },
    { "Watch Desk",    "B2-06", PL_COLD,                        PG_BOOK },
    { "Wake Ward",     "B2-07", 0,                              PG_CARD },
    { "Stores",        "B2-08", 0,                              PG_LEDGER },
    { "Wash Room",     "B2-09", PL_PRIVATE | PL_NEAR,           PG_NONE },
    { "Lockers",       "B2-10", 0,                              PG_PHOTO },
    { "Lamp Room",     "B2-11", PL_COLD,                        PG_NONE },
    { "Brine Gallery", "B2-12", PL_COLD,                        PG_NONE },
    { "Parts Cage",    "B2-13", PL_COLD,                        PG_NONE },
    { "Stair Head",    "B2-14", PL_COLD,                        PG_NONE },
    { "Trunk Door",    "B2-15", PL_COLD,                        PG_NONE },
    { "Duct Mouth",    "B2-16", 0,                              PG_NONE },
};

/* ---- Doors. The Round is the ring corridor with nine doors. ---------------- */
typedef struct kas_edge {
    uint8_t  a, b;
    uint16_t gate;      /* EV_* that must be done before this door opens, or 0 */
} kas_edge;

static const kas_edge k_edges[] = {
    { P_WAKE_ROOM,     P_ROUND,         0 },
    { P_ROUND,         P_COLD_LOCK,     0 },
    { P_ROUND,         P_BERTH_HALL,    0 },
    { P_ROUND,         P_WAKE_WARD,     0 },
    { P_ROUND,         P_STORES,        0 },
    { P_ROUND,         P_WASH_ROOM,     0 },
    { P_ROUND,         P_LOCKERS,       0 },
    { P_ROUND,         P_TRUNK_DOOR,    0 },
    { P_ROUND,         P_DUCT_MOUTH,    0 },
    { P_BERTH_HALL,    P_TAG_WALL,      0 },
    { P_BERTH_HALL,    P_WATCH_DESK,    0 },
    { P_COLD_LOCK,     P_BRINE_GALLERY, EV_GATE1 },   /* the first gate: nerve */
    { P_BRINE_GALLERY, P_LAMP_ROOM,     0 },
    { P_BRINE_GALLERY, P_PARTS_CAGE,    0 },
    { P_BRINE_GALLERY, P_STAIR_HEAD,    0 },
};
#define K_EDGES (sizeof k_edges / sizeof k_edges[0])

/* ---- Her first three weeks, one row per lit day; the last row repeats ------ */
#define STOP(pl, po, ln, ev, art) { pl, po, ln, 0, ev, art }

static const kas_day k_days[] = {
    /* day 1 */ { 5, {
        STOP(P_WAKE_ROOM,  POSE_SIT,   LN_NONE, 0,        "she makes camp on the bench; a wrist tag reads K-09"),
        STOP(P_COLD_LOCK,  POSE_REACH, LN_NONE, EV_COAT,  "she takes a quilted coat from a peg: fourteen pegs, six coats"),
        STOP(P_ROUND,      POSE_REACH, LN_NONE, EV_CHALK, "she chalks a mark on each of the nine doors"),
        STOP(P_LOCKERS,    POSE_REACH, LN_NONE, EV_LAMP,  "she opens a locker and finds a lamp she can carry"),
        STOP(P_WAKE_WARD,  POSE_STAND, LN_NONE, 0,        "she reads the waking card on the wall") } },
    /* day 2 */ { 3, {
        STOP(P_BERTH_HALL, POSE_STAND, LN_NONE, 0,        "she finds her own berth among thirteen gutted ones, lid ajar"),
        STOP(P_TAG_WALL,   POSE_STAND, LN_NONE, 0,        "she reads the board: fourteen berths, fifteen hooks"),
        STOP(P_STORES,     POSE_CROUCH,LN_NONE, 0,        "she counts tins on bare racks: thirteen") } },
    /* day 3 */ { 3, {
        STOP(P_TRUNK_DOOR, POSE_REACH, LN_NOT_MINE, 0,    "she runs a finger down old tallies cut in the paint"),
        STOP(P_ROUND,      POSE_STAND, LN_NONE, 0,        "she checks her chalk marks door by door"),
        STOP(P_WAKE_WARD,  POSE_SIT,   LN_NONE, 0,        "she sits on a cot by the steriliser") } },
    /* day 4 */ { 2, {
        STOP(P_WATCH_DESK, POSE_SIT,   LN_GOING_DOWN, EV_DESK, "she sits in the watcher's chair and reads the day-book"),
        STOP(P_BERTH_HALL, POSE_STAND, LN_NONE, 0,        "she reads the brass discs: a date and two initials on each") } },
    /* day 5 */ { 2, {
        STOP(P_TAG_WALL,   POSE_REACH, LN_NONE, EV_DISC,  "she takes the nameless disc from the fifteenth hook"),
        STOP(P_LOCKERS,    POSE_REACH, LN_NONE, 0,        "she opens five lockers: a mug, a photograph of wet streets") } },
    /* day 6 */ { 2, {
        STOP(P_COLD_LOCK,  POSE_STAND, LN_NONE, EV_GATE1, "she stands between the two shut doors in the dark, palm on the outer one"),
        STOP(P_BRINE_GALLERY, POSE_STAND, LN_NONE, 0,     "she steps out into a long gallery of valve stations") } },
    /* day 7 */ { 2, {
        STOP(P_BRINE_GALLERY, POSE_CROUCH, LN_NONE, 0,    "she listens along the pipe, station by station"),
        STOP(P_PARTS_CAGE, POSE_REACH, LN_NONE, 0,        "she reads the numbers on salvaged berth parts") } },
    /* day 8 */ { 2, {
        STOP(P_PARTS_CAGE, POSE_REACH, LN_NONE, 0,        "she matches part labels against her notes"),
        STOP(P_TAG_WALL,   POSE_STAND, LN_NONE, 0,        "she matches the labels to the discs on the wall") } },
    /* day 9 */ { 2, {
        STOP(P_LAMP_ROOM,  POSE_STAND, LN_NONE, 0,        "she steps over the sill and back; a different rod lights each time"),
        STOP(P_STORES,     POSE_CROUCH,LN_NONE, 0,        "she counts the tins again") } },
    /* day 10 */ { 2, {
        STOP(P_TRUNK_DOOR, POSE_REACH, LN_NONE, EV_TALLY, "she starts her own tally beside the old one"),
        STOP(P_WAKE_WARD,  POSE_STAND, LN_NONE, 0,        "she rereads the waking card") } },
    /* day 11 */ { 2, {
        STOP(P_BRINE_GALLERY, POSE_CROUCH, LN_NONE, 0,    "of fourteen valves, one is still frosted and humming: hers"),
        STOP(P_STAIR_HEAD, POSE_STAND, LN_NONE, 0,        "she looks down ten steps to a plug of ice") } },
    /* day 12 */ { 2, {
        STOP(P_STAIR_HEAD, POSE_CROUCH,LN_NONE, 0,        "she chips at the ice plug"),
        STOP(P_STORES,     POSE_CROUCH,LN_NONE, 0,        "she counts what is left") } },
    /* day 13 */ { 2, {
        STOP(P_DUCT_MOUTH, POSE_CROUCH,LN_NONE, 0,        "she lifts the floor grille aside and looks in"),
        STOP(P_TRUNK_DOOR, POSE_STAND, LN_NONE, 0,        "she looks through the porthole at a stair going up and down") } },
    /* day 14 */ { 2, {
        STOP(P_WATCH_DESK, POSE_SIT,   LN_NONE, 0,        "she reads back through the day-book"),
        STOP(P_STAIR_HEAD, POSE_CROUCH,LN_NONE, 0,        "she chips at the ice plug") } },
    /* day 15 */ { 2, {
        STOP(P_DUCT_MOUTH, POSE_NONE,  LN_NONE, EV_DUCT,  "the grille lifted aside; she has crawled in out of sight"),
        STOP(P_WAKE_WARD,  POSE_SIT,   LN_NONE, 0,        "she sits on a cot, dust on her coat") } },
    /* day 16 */ { 1, {
        STOP(P_BRINE_GALLERY, POSE_REACH, LN_NONE, EV_VALVE, "she closes valve 09; the hum stops") } },
    /* day 17 */ { 2, {
        STOP(P_STAIR_HEAD, POSE_STAND, LN_NONE, 0,        "the ice plug weeps; water runs down the steps"),
        STOP(P_WATCH_DESK, POSE_SIT,   LN_NONE, 0,        "she writes in the day-book under his last line") } },
    /* day 18 */ { 2, {
        STOP(P_BERTH_HALL, POSE_STAND, LN_NONE, 0,        "frost turns to water on her berth"),
        STOP(P_PARTS_CAGE, POSE_REACH, LN_NONE, 0,        "she sorts parts into a crate") } },
    /* day 19 */ { 2, {
        STOP(P_STAIR_HEAD, POSE_CROUCH,LN_NONE, 0,        "she chips at the soft ice"),
        STOP(P_STORES,     POSE_CROUCH,LN_NONE, 0,        "she counts tins") } },
    /* day 20 */ { 2, {
        STOP(P_TAG_WALL,   POSE_STAND, LN_NONE, 0,        "she hangs the fifteenth disc back on its hook"),
        STOP(P_LAMP_ROOM,  POSE_STAND, LN_NONE, 0,        "she watches the rods light one by one") } },
    /* day 21 */ { 2, {
        STOP(P_STAIR_HEAD, POSE_CROUCH,LN_NONE, 0,        "the plug half gone, a tool bag frozen in it"),
        STOP(P_WATCH_DESK, POSE_SIT,   LN_NONE, 0,        "she reads the day-book by lamplight") } },
    /* camp, from day 22 until the next region is loaded */ { 3, {
        STOP(P_STORES,     POSE_CROUCH,LN_NONE, 0,        "she counts tins"),
        STOP(P_STAIR_HEAD, POSE_STAND, LN_NONE, 0,        "she watches the melt"),
        STOP(P_WATCH_DESK, POSE_SIT,   LN_NONE, 0,        "she reads the day-book by lamplight") } },
};
#define K_DAYS (sizeof k_days / sizeof k_days[0])

/* ---- Her lines. %N / %n: a number in words; %h: an hour in words. --------- */
static const char *const k_lines[LN_COUNT] = {
    "",
    "Hot water. One hour a night.",
    "One hour of hot. Then nothing.",
    "Something ticked at the trough.",
    "Who's there?",
    "Ghosts are cold. This glass is warm.",
    "Salt by the door. Gran swore by it.",
    "Lamp stays lit tonight. And every night.",
    "The glass went dark at %h.",
    "He wrote 'going down'. Nothing since.",
    "Who cut these? They're not mine.",
    "%N nights it's ticked while I wash.",
    "Every tick is in my water hour.",
    "Are you one of the thirteen? Knock twice for yes.",
    "Are you alive? Knock twice.",
    "%N dark. I washed when I liked.",
    "Two.",
    "Three.",
    "Then the fifteenth?",
    "The glass was lit. %N nights at my water.",
    "Two knocks. You're alive, then.",
    "It ticks when the glass is warm. Every night.",
    "Somebody taught it manners.",
    "You looked away. Why?",
    "Is that you, the one who went down?",
};

/* ---- Pages: at most 6 lines of 30 characters ------------------------------ */
static const char *const k_pages[PG_COUNT] = {
    "",
    "DAY 1  WATER\nDAY 2  BROTH\nNEVER ALONE",
    ("HELD          RELEASED\n09            01 02 03 04 05\n              06 07 08 10 11\n"
     "              12 13 14\n15  (no name)"),
    "TINS              13\nDRAWN FOR SIX\nTHEN FOR FOUR\nTHEN FOR ONE",
    "09 holding. Going down\nto the Well.",
    "(a photograph: streetlights\non wet pavement)",
};

/* What a lean over each page is, for the art_slot. */
static const char *const k_page_art[PG_COUNT] = {
    "",
    "the waking card on the wall",
    "the tag board, HELD and RELEASED",
    "the stores ledger",
    "the watch book: his last line, stamped lines below",
    "a photograph taped inside a locker",
};

/* ---- Art phrases for frames that are not a day's stop ---------------------- */
static const char *const k_art[ART_COUNT] = {
    "",
    "her camp, empty, steam at the wash-room door",
    "her camp at night, her bed in shadow",
    "she sits on the cot in her coat, lamp lit, facing the door",
    "the wash-room door ajar, steam, her coat and boots on the peg",
    "the wash-room door ajar, steam, the peg empty",
    "the wake-room door, her lamp low inside",
    "a small figure by the steaming trough, pulling off her undershirt",
    "she pulls her undershirt over her head by the trough",
    "a small figure at the trough, unclothed, back to the glass",
    "a small figure at the trough, unclothed, side-on to the glass",
    "she washes at the trough, unclothed, facing the glass",
    "she washes fast at the trough, unclothed, back half-turned",
    "dressed again, she wrings out her wet hair by the trough",
    "cloth hung over the glass, her shadow behind it",
    "dressed, she stands by the trough, watching the near glass",
    "dressed by the trough, she was already watching this glass",
    "she has gone still at the trough, head lifting",
    "she has gone still, the cloth held from chest to thigh, head lifting",
    "she turns, the cloth pressed to her front from chest to thigh",
    "she stands turned away, wrapped in a cloth",
    "the trough, empty, the tap dripping",
    "she sleeps on the bench under two coats",
    "she sleeps on her side under the coats, one shoulder out",
    "the bench, the coats folded",
    "berth 09's lid lifted; she sits up in a thin gown, breath smoking",
    "she dresses for the cold by the bench",
    "she eats from a tin on the bench",
    "she sits on the bench with her lamp",
    "she draws her map by lamplight",
    "she maps at the watcher's desk by lamplight",
    "she passes through",
    "she waits at a shut way",
    "the place, empty",
    "the glass dark",
};

static const char *const k_views[V_COUNT] = {
    "stand", "door", "far glass", "near glass", "dark", "book", "last frame"
};

/* ---- Accessors -------------------------------------------------------------- */
const kas_place_info *kas_place(uint8_t p)
{
    return &k_places[p < P_COUNT ? p : P_WAKE_ROOM];
}

const kas_day *kas_day_plan(uint32_t lit_day)
{
    if (lit_day < 1u)
        lit_day = 1u;
    if (lit_day > K_DAYS)
        lit_day = K_DAYS;
    return &k_days[lit_day - 1u];
}

const char *kas_line_text(uint8_t line)
{
    return k_lines[line < LN_COUNT ? line : 0];
}

const char *kas_page_text(uint8_t page)
{
    return k_pages[page < PG_COUNT ? page : 0];
}

const char *kas_art_text(uint8_t art)
{
    return k_art[art < ART_COUNT ? art : 0];
}

const char *kas_page_art(uint8_t page)
{
    return k_page_art[page < PG_COUNT ? page : 0];
}

const char *kas_view_name(uint8_t view)
{
    return k_views[view < V_COUNT ? view : 0];
}

/* The next place on her shortest way from 'from' to 'to' through open doors,
 * or -1 if no way is open. Breadth-first from the target, so each place's
 * parent is its next step toward it. */
int kas_next_hop(uint32_t events, uint8_t from, uint8_t to)
{
    uint8_t parent[P_COUNT];
    uint8_t queue[P_COUNT];
    unsigned head = 0, tail = 0;

    if (from >= P_COUNT || to >= P_COUNT)
        return -1;
    if (from == to)
        return to;
    for (unsigned i = 0; i < P_COUNT; i++)
        parent[i] = KAS_PLACE_NONE;
    parent[to] = to;
    queue[tail++] = to;
    while (head < tail) {
        uint8_t u = queue[head++];
        for (unsigned e = 0; e < K_EDGES; e++) {
            uint8_t v;
            if (k_edges[e].gate && !(events & k_edges[e].gate))
                continue;
            if (k_edges[e].a == u)
                v = k_edges[e].b;
            else if (k_edges[e].b == u)
                v = k_edges[e].a;
            else
                continue;
            if (parent[v] != KAS_PLACE_NONE)
                continue;
            parent[v] = u;
            if (v == from)
                return u;
            queue[tail++] = v;
        }
    }
    return -1;
}
