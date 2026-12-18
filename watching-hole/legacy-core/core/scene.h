/*
 * scene.h — the line between the core's decisions and the drawing.
 *
 * The core decides WHAT is on the glass and fills a kas_scene. The renderer
 * (scene.c, draw.c, font.c) turns it into one-bit pixels. The renderer never
 * reads kas_state and never decides anything.
 *
 * Art in the proof is placeholder line art drawn by code. She is a plain
 * silhouette: no anatomical detail is ever drawn by code. Each frame carries an
 * art_slot string naming the authored plate it stands in for, so pacing can be
 * judged now and the real ink dropped in later (rulings F19, question 21).
 */
#ifndef KAS_SCENE_H
#define KAS_SCENE_H

#include <stdint.h>

/* The sixteen places of the Berths (B2), world design A section k. */
enum kas_place {
    P_WAKE_ROOM = 0,  /* B2-01, camp: bench, locker, floor drain           */
    P_ROUND,          /* ring corridor, nine doors                         */
    P_COLD_LOCK,      /* two thick doors, coats on pegs                    */
    P_BERTH_HALL,     /* fourteen frosted berths in a curve                */
    P_TAG_WALL,       /* HELD / RELEASED board, discs                      */
    P_WATCH_DESK,     /* desk facing the hall through glass, the watch book */
    P_WAKE_WARD,      /* two cots, steriliser, the waking card             */
    P_STORES,         /* racks, ledger, tins                               */
    P_WASH_ROOM,      /* trough and one tap: her private place             */
    P_LOCKERS,        /* six lockers, one welded                           */
    P_LAMP_ROOM,      /* drum of glass rods (behind the first gate)        */
    P_BRINE_GALLERY,  /* fourteen valve stations, valve 09                 */
    P_PARTS_CAGE,     /* salvaged berth parts                              */
    P_STAIR_HEAD,     /* stair down to a plug of ice                       */
    P_TRUNK_DOOR,     /* frost-welded bulkhead, porthole                   */
    P_DUCT_MOUTH,     /* floor grille; blind beyond                        */
    P_COUNT
};

/* What the glass is showing. */
enum kas_view {
    V_STAND = 0,      /* on its stand: the wide view of wherever she is    */
    V_DOOR,           /* lifted at a private place: the door, coat on a peg */
    V_FAR,            /* held: the far glass, high in a corner, small figure */
    V_NEAR,           /* second hold: the near glass, close                 */
    V_DARK,           /* the face is dark: last frame dimmed to night       */
    V_BOOK,           /* a page held up close: the watch book, a card, a tag */
    V_LAST,           /* the white-ground last frame (cell dying)           */
    V_COUNT
};

/* Her figure. Plain silhouettes only. */
enum kas_pose {
    POSE_NONE = 0,    /* she is not in this place                           */
    POSE_STAND,
    POSE_WALK,
    POSE_SIT,
    POSE_CROUCH,      /* at the trough, at a valve, chipping ice            */
    POSE_REACH,
    POSE_LIE,         /* asleep                                             */
    POSE_PAUSE,       /* the warning beat: she has stopped, head lifting    */
    POSE_TURNED,      /* facing the glass                                   */
    POSE_COVERED,     /* turned away, arms or cloth wrapped close           */
    POSE_COUNT
};

/* How she is dressed. The renderer only changes the silhouette's outline
 * (a coat is bulkier). It never draws a body. DRESS_CLOTH: a cloth held or
 * wrapped from chest to thigh (the covered frames: every catch, and her tell
 * once she has been caught). */
enum kas_dress { DRESS_COAT = 0, DRESS_WORK, DRESS_UNDER, DRESS_NONE, DRESS_CLOTH };

/* Marks left in the room. Bit flags. */
#define FX_STEAM       0x0001u  /* steam under / around the wash-room door   */
#define FX_CLOTH       0x0002u  /* cloth hung over this glass: view through weave */
#define FX_SALT        0x0004u  /* a cup of salt by the door                  */
#define FX_LAMP_LIT    0x0008u  /* her carried lamp left burning              */
#define FX_TALLY_HERS  0x0010u  /* her tally marks on the wall                */
#define FX_TALLY_OTHER 0x0020u  /* tally marks that are not hers              */
#define FX_CHALK       0x0040u  /* her chalk on the door                      */
#define FX_WATER       0x0080u  /* the tap is running                         */
#define FX_GLOW        0x0100u  /* the glass in her room is warm/lit (seen from inside on the stand view) */
#define FX_INVERT      0x0200u  /* the look's warning flash: draw inverted    */
#define FX_COAT_PEG    0x0400u  /* her coat on the peg by the door            */

typedef struct kas_scene {
    uint8_t  view;           /* enum kas_view */
    uint8_t  place;          /* enum kas_place */
    uint8_t  pose;           /* enum kas_pose */
    uint8_t  dress;          /* enum kas_dress */
    int16_t  her_x;          /* her feet, in the view's own coordinates, 0–799 */
    int16_t  her_y;          /* 0–479; the renderer scales her by view         */
    uint8_t  facing;         /* 0 away from the glass, 1 left, 2 right, 3 toward */
    uint8_t  frost;          /* 0–24: thaw progress (24 = all wet)            */
    uint16_t fx;             /* FX_* flags                                    */
    uint8_t  night;          /* 1 = room lamp off: draw dark, her lamp only   */
    uint8_t  tally_count;    /* how many of her tallies to draw (0–40)        */
    const char *caption;     /* lower-third subtitle, up to 2 x 42 chars, or 0 */
    const char *page;        /* V_BOOK: up to 6 lines of 30 chars, '\n'-separated */
    const char *stamp;       /* room stamp stencilled on the wall, e.g. "B2-09" */
} kas_scene;

/* Draw the scene into fb (KAS_FB_BYTES, see kas.h). Clears first. */
void kas_scene_render(uint8_t *fb, const kas_scene *sc);

#endif /* KAS_SCENE_H */
