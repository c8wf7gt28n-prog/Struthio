/* Portable line-oriented host for the same game and raster as the browser.
 * No automatic writes. Script mode stops on the first rejected command. */
#include "game.h"
#include "captions.h"
#include "kas.h"
#include <ctype.h>
#include <errno.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { ROOM, CAMERA, FLAGS_NOW, MINUTE, CURSOR, TOTAL, EVENTS, TARGET,
       TRUST, AUTONOMY, INTRUSION, PLATES, BELL_STAGE = 13, AWAY_TIME, BELL_ANSWERED,
       LETTERS = 40, HOLES, TICKET_ROOM, SORT_ORDER, CATCHES, POST_OPEN,
       DOOR_SIGN, LAST_VISIT, SIGNED, TICKET_STAMP, TICKETS,
       SIX_STAGE = 51, SIX_BEATS, SIX_PATTERN, SIX_ELAPSED, SIX_RESPONSE,
       ADDR_STAGE = 57, ADDR_WING, ADDR_TAKEN, ADDR_FITTED, ADDR_ORDER, ADDR_BELLS,
       ADDR_PICTURE, ADDR_DONE, ADDR_TARGET, ADDR_FOUND,
       SHIP_STAGE = 67, SHIP_PIER, SAILED, HIGH_TIDE, WITNESSES, CLUES,
       MISTAKES, SHIP_PICTURE, PRIVATE_MINUTES, NEXT_TIDE, CHANNEL, MOORING, AT_PIER, SIGNAL_BIT,
       TABLE_STAGE = 81, IN_HAND, PLACED, AT_SEAT, TABLE_PICTURE, HUSH, TABLE_CALL };
enum { PBM_SMALL = 100 };
enum { ERROR = -1, DONE, REDRAW, QUIT, FATAL };
static int unsaved;
static int get(int key) { return readout(key, 0); }
static int reject(const char *message)
{
    fprintf(stderr, "%s\n", message);
    return ERROR;
}

static void help(void)
{
    puts("Enter a listed number to travel, look or act. Each advances time.\n"
         "show          Display the room and available numbers\n"
         "away MINUTES  Simulate 1 to 44640 minutes away in one turn\n"
         "              Try away 480 for eight hours. The terminal clock\n"
         "              only advances when you give a command.\n"
         "522           Knock three times to answer a finished bell\n"
         "six           Check Six Minutes. At the Warm Wall after the\n"
         "              shutter, enter 570 to inspect the chair.\n"
         "away 6        Give Kas six minutes at home when prompted.\n"
         "beat N        On the lit slip, send one group of 1 to 3 taps.\n"
         "address       Review The Second Address. After Six Minutes,\n"
         "              lift the saucer at the Warm Wall with 583.\n"
         "              Visit the four wings with 587 to 590. Take a part\n"
         "              with 591 and try it in another wing with 592 to 595.\n"
         "              Run the machine with 596 and return with 597.\n"
         "ring N        Ring wing bell 1 to 4 after all four machines run\n"
         "ferry         Check the ferry, tide and clues. After opening the\n"
         "              letter at the Warm Wall enter 608 to begin.\n"
         "sail N        Sail to a neighbouring pier. Use 629 to wait\n"
         "              for the tide. At 04, 11 and 15 look closer with\n"
         "              513 and listen with 630. Use 631 at pier 08.\n"
         "cabin N       Pick a cabin from 1 to 8 on the open directory\n"
         "table         Review The Fourth Place. Begin with 645 after\n"
         "              either ferry ending. At the Warm Wall, lay the\n"
         "              plank with 646, then use 647 and 648.\n"
         "pick N        Lift object 1 to 4 from the tray\n"
         "seat N        Offer it to place 1 to 4 in reading order\n"
         "              Use 648 after a memory to return to the table.\n"
         "657           Take a seat. Use 657 again to lean closer.\n"
         "521           After supper, knock twice for another visit\n"
         "              from view 1 (512) at the Warm Wall.\n"
         "table FILE    Write the four places as PBM once set-up begins\n"
         "post          Review the night post after the shutter\n"
         "route CODE    Show the next walking step, e.g. route N01-01\n"
         "              Walk from R01-01 down to Dispatch at N01-01.\n"
         "              Take the ticket on each floor with 544. Back\n"
         "              at Dispatch, send hole counts in slip order\n"
         "              with 545, 546 or 547. The mail lift takes you\n"
         "              home. Four letters let Kas fit her lock.\n"
         "752           Give Kas her own time after starting Hours (712)\n"
         "761           Wind the tin mouse. 762 auto, 763 recall, 764 route,\n"
         "              765 wind early, 770-785 select a district\n"
         "786-801       Cut district teeth. 766 leave the light, 767 ask\n"
         "806           Night Rounds after survey, 807 pause or resume\n"
         "814-817       Simulate quarter, hour, six hours or day on duty\n"
         "802           Start The Watershed after Hours. 803 to 805 wait.\n"
         "gauge CODE    Read conditions, water line and downstream room\n"
         "cut CODE C FILE  Print a survey cutaway (0 NE, 1 SE, 2 SW, 3 NW)\n"
         "fast CODE     Release the tank here. slow CODE for half rate\n"
         "48000 + ID    Fast cistern test. 50048 + ID for the slow valve.\n"
         "footsteps     Recent decisions while away, or footsteps N for one\n"
         "history       List recent turns around your position\n"
         "recall N      Look back at turn N without changing the story\n"
         "live          Resume at the latest turn\n"
         "export FILE   Save the entire live story, even during recall\n"
         "import FILE   Load a save (import! FILE discards unsaved play)\n"
         "frame FILE    Write this view as an 800 x 480 binary PBM\n"
         "small FILE    Write the 416 x 240 handheld preview as PBM\n"
         "map FILE      Write the map as PBM\n"
         "coat FILE     Write the inventory as PBM\n"
         "bell FILE     Write the Night Bell as PBM\n"
         "bridges FILE  Write the bridge map as PBM after crossing over\n"
         "tidechart FILE   Write the ferry chart as PBM at the docks\n"
         "cabins FILE   Write the cabin directory as PBM once under way\n"
         "lock FILE     Write the lock and sign as PBM after the shutter\n"
         "atlas FILE    Write the district survey as PBM after the shutter\n"
         "evidence FILE Write the recovered record as PBM\n"
         "quit          Leave without saving\n"
         "Use a new filename for each write. Spaces in filenames are OK.");
}

static const char *interaction(int room)
{
    switch (room) {
    case 0: return current()->state[0].water ? "read pipe tag" : "cover glass";
    case 5: return "open drawer";
    case 6: return "fit lens";
    case 9: return "take fuse";
    case 12: return "answer phone";
    case 13: return "take lens";
    case 15: return "fit fuse";
    default: return "read plate";
    }
}

/* All physical gates have opened by the time she claims the room.
 * Mail lifts are shortcuts, separate from the walking graph. */
static void walking_hint(const wh_world *w, int from, int dest)
{
    if (from == dest) {
        printf("Already at %s.\n", w->room[dest].code);
        return;
    }
    uint16_t queue[WH_MAX_ROOMS], parent[WH_MAX_ROOMS];
    int head = 0, tail = 0;
    for (int i = 0; i < w->room_count; i++) parent[i] = WH_ROOM_NONE;
    queue[tail++] = parent[from] = (uint16_t)from;
    while (head < tail && parent[dest] == WH_ROOM_NONE) {
        int here = queue[head++];
        for (int i = 0; i < w->edge_count; i++) {
            const wh_edge *e = &w->edge[i];
            if (e->from != here || !e->open || e->kind > WH_EDGE_LIFT ||
                parent[e->to] != WH_ROOM_NONE) continue;
            parent[e->to] = (uint16_t)here;
            queue[tail++] = e->to;
        }
    }
    if (parent[dest] == WH_ROOM_NONE) {
        puts("No walking route.");
        return;
    }
    int first = dest, steps = 1;
    while (parent[first] != from) { first = parent[first]; steps++; }
    printf("Walk to %s in %d passage%s. Next %s", w->room[dest].code,
           steps, steps == 1 ? "" : "s", w->room[first].code);
    if (allowed(WALK_TO(first))) printf("  [%d]", WALK_TO(first));
    putchar('\n');
}

static void post(const wh_world *w, int r, int full)
{
    static const char *const decks[] = {"Dispatch", "Pumpworks", "Lodgings"};
    static const char *const signs[] = {"unfitted", "KNOCK FIRST", "COME IN", "NO CALLERS"};
    static const char *const visits[] = {"", "   Last call admitted", "   Last call stayed outside"};
    if (!(get(FLAGS_NOW) & HOME) || (get(FLAGS_NOW) & CLOSED)) {
        puts("Night post opens after the shutter.");
        return;
    }
    printf("Night post   Tickets %d/48   Letters %d/16   Lock %s%s\n",
           get(TICKETS), get(LETTERS), signs[get(DOOR_SIGN)], visits[get(LAST_VISIT)]);
    if (get(SIGNED)) puts("Seventeenth envelope opened. Tomorrow's time sheet signed.");
    else if (get(LETTERS) == 16 && get(DOOR_SIGN)) puts("Open the last envelope at the Warm Wall.");
    else if (get(LETTERS) >= 4 && !get(DOOR_SIGN)) puts("Four brass corners. Fit a lock at the Warm Wall.");
    if (full) {
        puts("Line      Tickets by floor     Recovered letter / mail lift");
        for (int i = 0; i < 16; i++) {
            printf("N%02d-01          ", i + 1);
            for (int a = 0; a < 3; a++) {
                int n = readout(HOLES, i * 3 + a);
                printf("%c ", n ? '0' + n : '-');
            }
            if (readout(POST_OPEN, i)) printf("      l%02d    Open", i + 1);
            putchar('\n');
        }
        puts("Digits give holes in Dispatch, Pumpworks and Lodgings. A dash means missing.\n"
             "Read letters in Kasandras-Word-Book.html under Found papers, Night post.");
    }
    if (r < 16) {
        if (r == 0) puts("Take the ladder from an R district entrance to its night post.");
        return;
    }
    int d = r < 512 ? (r - 16) / 31 : (r - 512) / 96;
    int exchange = 512 + 96 * d;
    if (r < 512) {
        if (r == 16 + d * 31) printf("Night post   Ladder down to %s\n", w->room[exchange].code);
        return;
    }
    int deck = (r - exchange) / 32;
    printf("N%02d  /  %s  |", d + 1, decks[deck]);
    if (readout(POST_OPEN, d)) {
        printf("  Letter l%02d in the Word Book under Found papers, Night post.\n", d + 1);
        printf("Mail lift to the Warm Wall at %s.\n", w->room[exchange].code);
        if (r != exchange) walking_hint(w, r, exchange);
        return;
    }
    int next = -1;
    for (int a = 0; a < 3; a++) {
        int n = readout(HOLES, d * 3 + a);
        printf("   %s %c", decks[a], n ? '0' + n : '-');
        if (!n && (next < 0 || a == deck)) next = a;
    }
    putchar('\n');
    if (next >= 0) {
        int target = readout(TICKET_ROOM, 3 * d + next);
        printf("Next ticket   %s   %s\n", decks[next], w->room[target].code);
        if (r != target) walking_hint(w, r, target);
        return;
    }
    int order = readout(SORT_ORDER, d);
    printf("Send hole counts at %s   %s > %s > %s   Catches %d/3\n",
           w->room[exchange].code, decks[order / 100 - 1], decks[order / 10 % 10 - 1],
           decks[order % 10 - 1], readout(CATCHES, d));
    if (r != exchange) walking_hint(w, r, exchange);
}

static void six_minutes(int r)
{
    if (!(get(FLAGS_NOW) & HOME) || (get(FLAGS_NOW) & CLOSED)) {
        puts("Six Minutes begins when Kas opens the shutter at the Warm Wall.");
        return;
    }
    int stage = get(SIX_STAGE);
    if (r != 0) {
        puts("Six Minutes   The chair is at the Warm Wall.");
        walking_hint(current(), r, 0);
        return;
    }
    const char *note = six_note();
    if (*note && strcmp(note, line())) puts(note);
    if (get(CURSOR) != get(TOTAL) || get(TOTAL) >= TURN_CAP) {
        printf("Six Minutes   Memory %d/12\n", stage);
        return;
    }
    printf("Six Minutes   %d/12   ", stage);
    switch (stage) {
    case 0: puts("Inspect the chair with 570."); break;
    case 2:
    case 9:
        printf("%d/6 minutes alone. Use away %d to wait%s.\n",
               get(SIX_ELAPSED), 6 - get(SIX_ELAPSED),
               stage == 9 ? ", or 580 for a soft knock" : "");
        break;
    case 4: {
        int n = get(SIX_PATTERN);
        printf("Slip  %d   %d   %d    Groups matched %d/3\n",
               n / 100, n / 10 % 10, n % 10, get(SIX_BEATS));
        puts("Send each group from left to right with beat N. A mistake restarts the sequence.");
        break;
    }
    case 10:
    case 11:
    case 12:
        printf("%s%s\n", get(SIX_RESPONSE) == 1 ? "A soft knock" : "Six minutes of silence",
               stage == 12 ? ". Two cups on the table." : ".");
        break;
    default: puts("The next step is in the action list."); break;
    }
}

/* Wing numbers follow the bridge map. An installed part belongs to the
 * receiving machine, so the pocket also checks that wing's fitted bit. */
static void address(const wh_world *w, int r, int full)
{
    static const char *const names[] = {"Hub", "Laundry", "Cinema", "Glasshouse", "Terminus"};
    static const char *const tools[] = {"rope", "lens", "film", "crank"};
    static const int destination[] = {3, 4, 2, 1};
    static const char *const needs[] = {"", "a crank", "film", "a rope", "a lens"};
    if (get(SIX_STAGE) != 12 || (get(FLAGS_NOW) & CLOSED)) {
        puts("The Second Address begins after Kas sets out two cups in Six Minutes.");
        return;
    }
    int stage = get(ADDR_STAGE), wing = get(ADDR_WING);
    int here = (stage == 10 || stage == 11) && !get(ADDR_FOUND) ? get(ADDR_TARGET) : 0;
    printf("The Second Address   ");
    if (!stage) puts("Lift the saucer at the Warm Wall with 583.");
    else {
        const char *note = address_note();
        if (stage == 4) printf("%s\n", names[wing]);
        else if (stage >= 12) puts("Letter opened.");
        else printf("Scene %d\n", stage);
        if ((full || r == here) && *note && (full || strcmp(line(), note))) puts(note);
    }
    if (stage >= 4 && (full || stage == 4 || stage == 5)) {
        int taken = get(ADDR_TAKEN), fitted = get(ADDR_FITTED), done = get(ADDR_DONE);
        for (int i=0; i<4; ++i) {
            int mask = 1 << i;
            const char *state = done & mask ? "running" : fitted & mask ? "fitted" : "idle";
            printf("  %d  %-11s %-9s   %-5s ", i+1, names[i+1], state, tools[i]);
            if (!(taken & mask)) puts("still here");
            else if (fitted & (1 << (destination[i]-1)))
                printf("installed in %s\n", names[destination[i]]);
            else puts("in pocket");
        }
        int order = get(ADDR_ORDER);
        if (order) printf("First visits   %d\n", order);
        if (full && stage == 4 && wing && !(fitted & (1 << (wing-1))))
            printf("The machine here needs %s.\n", needs[wing]);
        if (stage == 5)
            printf("Ring the first visits in reverse with ring N. Matched %d/4.\n", get(ADDR_BELLS));
    }
    if (stage >= 12) return;
    if (r != here) walking_hint(w, r, here);
    else if (stage == 10 || stage == 11)
        puts(get(ADDR_FOUND) ? "Open the letter with 607." : "Take the letter with 606.");
}

/* Only reveal directions that Kas heard by the selected turn.
 * The cabin numbers are ordered bow to stern, first port, then starboard. */
static void ferry(const wh_world *w, int r, int full)
{
    if (get(ADDR_STAGE)<12 || (get(FLAGS_NOW)&CLOSED)) {
        puts("The Night Ferry begins after the letter in The Second Address.");
        return;
    }
    int scene=get(SHIP_STAGE), pier=get(SHIP_PIER);
    int target=scene<3 || scene==11 ? 0 : get(MOORING);
    int sailing=scene==5 || scene>=13;
    int heard=get(WITNESSES), clues=get(CLUES);
    if (!scene) {
        puts("The Night Ferry   Begin at the Warm Wall with 608.");
        if (r) walking_hint(w,r,0);
        return;
    }
    const char *note=ferry_note();
    if (r==target && *note && (full || strcmp(note,line()))) puts(note);
    if (scene>=3) {
        int count=0;
        for (int i=0;i<16;i++) if (get(SAILED)&(1<<i)) count++;
        printf("The Night Ferry   Pier %02d  %s   %s tide   Change in %d min   %d/16 piers\n",
               pier,w->room[get(MOORING)].code,get(HIGH_TIDE)?"High":"Low",get(NEXT_TIDE),count);
    }
    if (scene>=5 && (full || scene==5 || scene==6)) {
        printf("  04 Horn  %-8s  11 Weir  %-10s  15 Bell  %s\n",
               heard&1?(clues&4?"Upper":"Lower"):"?",
               heard&2?(clues&2?"Starboard":"Port"):"?",
               heard&4?(clues&1?"Stern":"Bow"):"?");
        if (full || scene==6) {
            puts("  Cabins       Port          Starboard\n"
                 "             Bow  Stern     Bow  Stern\n"
                 "  Upper       5     6        7     8\n"
                 "  Lower       1     2        3     4");
            if (get(MISTAKES)) {
                printf("  Crossed off");
                for (int i=0;i<8;i++) if (get(MISTAKES)&(1<<i)) printf("  %d",i+1);
                putchar('\n');
            }
        }
    }
    if (scene==10 && get(PRIVATE_MINUTES)<10)
        printf("At the ferry, use away %d to complete Ten's time alone.\n",10-get(PRIVATE_MINUTES));
    if (r!=target) {
        if (scene>=3 && get(AT_PIER) && get(AT_PIER)!=pier)
            printf("Kas is at pier %02d. The boat is tied at %02d.\n",get(AT_PIER),pier);
        walking_hint(w,r,target);
        return;
    }
    if (sailing) {
        if (full) {
            puts("Four piers in each row, 01 to 04 across the top. A crossing takes 15 minutes.");
            for (int to=1;to<=16;to++) {
                int open=readout(CHANNEL,100*pier+to);
                if (open<0) continue;
                int dest=16+(to-1)*31+23;
                printf("  %02d  %-23s   %s\n",to,w->room[dest].name,open?"Open":"Wait for tide");
            }
        }
        if (scene==5) {
            int bit=get(SIGNAL_BIT);
            if (bit && !(heard&bit))
                puts(get(CAMERA)?"Listen with 630.":"Look closer with 513, then listen with 630.");
            else if (heard==7)
                puts(pier==8?"Open the cabin directory with 631.":"Take the three clues to pier 08.");
            else if (!full) puts("Use ferry to see available channels and cabin clues.");
        }
    }
}

/* Keep the terminal's numbering in lockstep with the four seats in
 * frame 17, regardless of which bridge Kas crossed first. */
static const char *const guests[] = {"Kas", "Eight", "Ten", "Glass"};
static const char *const objects[] = {"wool", "teaspoon", "paper ferry", "tin phone"};
static void table(int r, int full)
{
    int stage = get(TABLE_STAGE);
    if (get(SHIP_STAGE) < 11 || (get(FLAGS_NOW) & CLOSED)) {
        puts("The Fourth Place begins after either ending of The Night Ferry.");
        return;
    }
    if (!stage) {
        puts("The Fourth Place   Begin with 645.");
        return;
    }
    if (r) {
        puts("The Fourth Place   The table is at the Warm Wall.");
        walking_hint(current(), r, 0);
        return;
    }
    const char *note = table_note();
    if (*note && (full || strcmp(line(), note))) puts(note);
    if (stage < 4) return;
    if (stage == 4 || full) {
        int mask = get(PLACED), held = get(IN_HAND);
        puts("The Fourth Place   Seats, left to right across each row");
        for (int j = 0; j < 4; j++) {
            int who = readout(AT_SEAT, j);
            printf("  %d  %-6s %-12s%s", j + 1, guests[who],
                   mask & (1 << who) ? objects[who] : "-", j % 2 ? "\n" : "   ");
        }
        if (stage == 4 && mask != 15) {
            printf("  Tray ");
            for (int i = 0; i < 4; i++) if (!(mask & (1 << i)))
                printf("   %d %s%s", i + 1, objects[i], held == i + 1 ? " (in hand)" : "");
            putchar('\n');
        }
    }
    if (get(CURSOR) != get(TOTAL) || get(TOTAL) >= TURN_CAP) return;
    switch (stage) {
    case 4:
        if (get(PLACED) == 15) puts("Four places set. Sit down with 657.");
        else if (get(IN_HAND)) puts("Use seat N for the place you choose.");
        else puts("Use pick N to lift an object.");
        break;
    case 5: puts("Come back to the table with 648."); break;
    case 6: puts("Lean closer with 657."); break;
    case 7: puts("Knock once with 658 or leave the glass dark with 659."); break;
    case 9:
        if (get(HUSH) < 3)
            printf("Give them three minutes alone. Use away %d at the Warm Wall.\n", 3 - get(HUSH));
        break;
    case 12:
    case 13:
        if (get(CAMERA)) puts("Return to the table with 512.");
        else if (!get(TABLE_CALL)) puts("Knock twice with 521 when you come back.");
        else printf("Visit %d/7   Knock twice with 521 for another visit.\n", get(TABLE_CALL));
        break;
    }
}

static void menu(const wh_world *w, int r)
{
    static const char *const actions[] = {
        "view 1", "view 2", "view 3", "view 4", "view 5", "view 6", "view 7", "view 8",
        "knock once", "knock twice", "knock thrice",
        "wheel 1", "wheel 2", "wheel 3", "wheel 4",
        "drain H1", "drain H2", "drain H3", "drain H4",
        NULL, "give her the shutter", "keep watching", "wait an hour", "rest until 02:14",
        "read STOP", "read EXPORT", "read RESET", "read ARCHIVE", "read DELETE",
        "make rain", "return home", "toggle chalk", "take ticket",
        "send one hole", "send two holes", "send three holes",
        "sign KNOCK FIRST", "sign COME IN", "sign NO CALLERS", "hear a visitor",
        "mail lift home", [LAST_LETTER - VIEW] = "open last envelope",
        "inspect the chair", "mark the floor", "hold slip to lamp",
        "chair beat 1", "chair beat 2", "chair beat 3",
        "tuck in warm spoon", "stitch a cross", "turn the lamp", "listen at the door",
        "a soft knock", "pass the spoon", "set out two cups",
        "lift the saucer", "peel wallpaper", "open the door", "cross the bridge",
        "visit Laundry", "visit Cinema", "visit Glasshouse", "visit Terminus",
        "take loose part", "try the rope", "try the lens", "try the film", "try the crank",
        "run the machine", "return to hub", "ring Laundry", "ring Cinema",
        "ring Glasshouse", "ring Terminus", "meet the visitor", "surrender the key",
        "make a copy", "go home", "take the letter", "open the letter",
        "begin Night Ferry", "inspect the ticket", "go to the docks",
        "take the wheel", "cast off",
        "sail to 01", "sail to 02", "sail to 03", "sail to 04",
        "sail to 05", "sail to 06", "sail to 07", "sail to 08",
        "sail to 09", "sail to 10", "sail to 11", "sail to 12",
        "sail to 13", "sail to 14", "sail to 15", "sail to 16",
        "wait for tide", "listen for a clue", "open cabin directory",
        "cabin 1", "cabin 2", "cabin 3", "cabin 4",
        "cabin 5", "cabin 6", "cabin 7", "cabin 8",
        "help Ten aboard", "punch the ticket", "give Ten privacy",
        "finish the crossing", "resume sailing",
        "accept invitation", "lay the plank", "look at the glass", "set the table",
        "pick 1 wool", "pick 2 teaspoon", "pick 3 paper ferry", "pick 4 tin phone",
        "seat 1", "seat 2", "seat 3", "seat 4",
        "sit down", "knock on the glass", "leave it dark", "hear the answer", "clear the table",
        "cut NE", "cut SE", "cut SW", "cut NW", "shade", "move stool", "chalk",
        "tin lamp", "take impression", "swap impression", "pressure", "relay", "steam",
        "street ticket", "send one", "send two", "send three", "street lift home",
        "district 1", "district 2", "district 3", "district 4", "district 5", "district 6", "district 7", "district 8", "district 9", "district 10", "district 11", "district 12", "district 13", "district 14", "district 15", "district 16",
        "window 1", "window 2", "window 3", "window 4", "left shoe", "empty bath",
        "outline", "inside the glass", "refill", "leave dry", "look again", "passage",
        "lamp job", "reel in lamp", "story", "reserved",
        "Start Hours", "15 minutes", "one hour", "six hours", "to dawn", "place pan", "fill pan", "loosen drain", "mend drain", "take note", "take pips", "plant", "wick", "moth", "pick pear", "share pear", "prune", "Hours view", "ask Kas", "cancel work", "own rounds", "next weather", "garden light", "cool pipes", "reserved", "reserved", "reserved", "reserved", "wait for Eight", "open door", "drink tea", "check trace", "give privacy", "interrupt", "wait at shutter", "one knock", "two knocks", "three knocks", "palm", "return cup", "A Life of Her Own", "pause/resume", "let Kas decide", "prefer repairs", "prefer discovery", "prefer garden", "ask home", "encourage", "discourage",
        "wind the tin mouse","let Eight choose","recall mouse","switch route","wind early",
        "leave the light","ask for a window","reserved","reserved",
        "address 1", "address 2", "address 3", "address 4", "address 5", "address 6", "address 7", "address 8", "address 9", "address 10", "address 11", "address 12", "address 13", "address 14", "address 15", "address 16",
        "cut 1", "cut 2", "cut 3", "cut 4", "cut 5", "cut 6", "cut 7", "cut 8", "cut 9", "cut 10", "cut 11", "cut 12", "cut 13", "cut 14", "cut 15", "cut 16","The Watershed","read 15 min","read 1 hour","read 6 hours",
        "Night Rounds","pause or resume rounds","own judgement","survey","mend","look for cat","head home",
        "remove pin","rounds 15 min","rounds 1 hour","rounds 6 hours","rounds 1 day"
    };
    _Static_assert(sizeof actions / sizeof *actions == LIMIT - VIEW, "Update command labels");
    if (get(CURSOR) != get(TOTAL)) {
        puts("Memory only. Type live to continue.");
        return;
    }
    if (get(TOTAL) >= TURN_CAP) {
        puts("Turn limit reached. You can still recall or export this story.");
        return;
    }
    unsigned char shown[WH_MAX_ROOMS] = {0};
    for (unsigned i = 0; i < w->edge_count; i++) {
        const wh_edge *e = &w->edge[i];
        if (e->from != r || e->kind > WH_EDGE_LIFT || shown[e->to]) continue;
        int cmd = WALK_TO(e->to);
        if (!allowed(cmd)) continue;
        const wh_room_def *d = wh_room(w, e->to);
        printf("  %5d  Go to %s  %s\n", cmd, d->code, d->name);
        shown[e->to] = 1;
    }
    int count = 0;
    for (int i = VIEW; i < LIMIT; i++) if (allowed(i)) {
        if (i >= MAIL_LINE && i < LAST_LETTER) {
            if (count % 3) putchar('\n');
            count = 0;
            const wh_room_def *to = &w->room[512 + 96 * (i - MAIL_LINE)];
            printf("  %3d  Mail lift to %s  %s\n", i, to->code, to->name);
            continue;
        }
        const char *name = i == USE ? interaction(r) : actions[i - VIEW];
        if (i == SIT && get(TABLE_STAGE) == 6) name = "lean closer";
        if (i == KNOCK+1 && !r && !get(CAMERA) && get(TABLE_STAGE) >= 12)
            name = "knock for a visit";
        printf("  %3d  %-20s", i, name);
        if (++count % 3 == 0) putchar('\n');
    }
    if (count % 3 != 0) putchar('\n');
    static const char *const key_cmds[]={
        "The House Key","Pack wax","Pack brass","Pack ward file","Pack blue glass",
        "Set down wax","Set down brass","Set down ward file","Set down blue glass",
        "Soften wax","Press the lock","Smoke brass","Trace the wards","File the teeth","Fit the key","Pull the cord home"};
    static const char *const inner_cmd[]={"The Inner Life","One tap","Two taps","Three taps","Leave the wire still"};
    static const char *const yc[]={"The Long Years","spare","six hours","one day","seven days","thirty days"};
    for(int c=YEARS;c<YEARS_LIMIT;c++)if(allowed(c)){
        if(c<YMARK)printf("  %3d  %s\n",c,yc[c-YEARS]);
        else printf("  %3d  Mark glass card %d\n",c,c-YMARK+1);
    }
    if(get(430)>0)printf("  Long Years   Day %d / 1461   %d cards   %d places\n",get(432),get(433),get(439));
    for(int c=INNER;c<INNER_LIMIT;c++)if(allowed(c))printf("  %3d  %s\n",c,inner_cmd[c-INNER]);
    if(get(366)>0){
        if(get(366)==1)printf("Repeat the %d knocks.\n",get(376));
        else {
            printf("Which room held %s?\n",((const char*[]){"the spool","the silver paper","the map","the chalk","the lens","the matchbox"})[get(375)]);
            for(int k=0;k<3;k++)printf("  %d. %s\n",k+1,w->room[readout(374,k)].name);
        }
    }
    for(int c=HOUSE;c<HOUSE_LIMIT;c++)if(allowed(c)){
        if(c<856)printf("  %3d  %s\n",c,key_cmds[c-HOUSE]);
        else printf("  %3d  Parcel lift to %s\n",c,w->room[576+96*(c-856)].code);
    }
    if (allowed(AWAY_BASE + 1)) puts("  away MINUTES  Leave Kas alone for a while");
}

static void show(int full)
{
    const wh_world *w = current();
    int r = get(ROOM), t = get(MINUTE);
    const wh_room_def *d = wh_room(w, (uint16_t)r);
    if (!full) {
        printf("turn=%d/%d room=%d view=%d minute=%d events=%d hash=%08" PRIx32 "\n",
               get(CURSOR), get(TOTAL), r, get(CAMERA), t, get(EVENTS), digest());
        return;
    }
    printf("\n%s  %s  |  Day %d  %02d:%02d  |  view %d/%d  |  turn %d/%d\n",
           d->code, d->name, 1 + t / 1440, t / 60 % 24, t % 60, get(CAMERA) + 1, d->view_count,
           get(CURSOR), get(TOTAL));
    int at_table = get(TABLE_STAGE) && !r;
    if (!(get(FLAGS_NOW) & CLOSED) && (!at_table || get(CAMERA))) {
        printf("Trust %d   Autonomy %d   Intrusion %d   Plates %d/48\n",
               get(TRUST), get(AUTONOMY), get(INTRUSION), get(PLATES));
        int stage = get(BELL_STAGE);
        const char *state = get(BELL_ANSWERED) ? "answered" :
                            stage < 5 ? (stage ? "in progress" : "unstarted") :
                            allowed(KNOCK + 2) ? "waiting for three knocks (522)" : "unanswered";
        printf("Time away %d min   Night Bell %d/5   %s\n", get(AWAY_TIME), stage, state);
        if (get(FLAGS_NOW) & HOME) post(w, r, 0);
    }
    if (get(99)) printf("Lens %d   Water %d   Light %d   Steam %d   Stool %d   Chalk %d   Lamp %d   Print %d   Bath %d\n",
        get(99),readout(91,r),readout(90,r),readout(92,r),readout(93,r),readout(94,r),readout(97,r),readout(105,r),get(104));
    if (get(120)&&!get(154)&&r<512)
        printf("Hours   Weather %d   Wet %d   Pan %d   Bed %d   Growth %d/36   Visitor %d   Pears %d\n",
           readout(130,r),readout(122,r),readout(127,r),readout(129,r),readout(134,r),get(150),get(142));
    if (*line()) puts(line());
    else if (!(get(FLAGS_NOW)&CLOSED) && (r>=16 || !get(SIX_STAGE) || get(CAMERA)>1)
             && !(get(SHIP_STAGE)==6 && r==get(MOORING) && !get(CAMERA)))
        puts(captions[r][get(CAMERA)]);
    const char *record = record_text(r);
    if (*record && strcmp(record, line())) puts(record);
    int active = r == 0 && get(SIX_STAGE) > 0 && get(SIX_STAGE) < 12;
    int second = get(SIX_STAGE) == 12 && (r == 0 || get(ADDR_STAGE) == 10 || get(ADDR_STAGE) == 11);
    int voyage = get(SHIP_STAGE);
    if (!active && !at_table && !(second && get(ADDR_STAGE) > 0 && get(ADDR_STAGE) < 12)
        && (!voyage || voyage>=13))
        printf("Goal  %s\n", goal());
    if (r == 0 && (get(FLAGS_NOW) & (CLOSED | HOME)) == HOME) {
        if (get(CAMERA) == 1 && *bench_note()) puts(bench_note());
        if (active || (get(CAMERA) == 0 && !get(ADDR_STAGE))) six_minutes(r);
    }
    if (at_table) {
        if (!get(CAMERA)) table(r, 0);
        else puts("The Fourth Place   View the table with 512.");
    } else if (get(TABLE_STAGE) && get(TABLE_STAGE) < 12) table(r, 0);
    else if (voyage || (second && get(ADDR_STAGE)>=12)) ferry(w,r,0);
    else if (second) address(w,r,0);
    if (allowed(INVITE) && voyage <= 12) table(r, 0);
    menu(w, r);
}

static void history(void)
{
    const int last = get(CURSOR) + 3 < get(TOTAL) ? get(CURSOR) + 3 : get(TOTAL);
    puts("   Turn     ID     Day   Time   Destination");
    for (int i = last > 11 ? last - 11 : 0; i <= last; i++) {
        int t = readout(22, i);
        const wh_room_def *d = wh_room(current(), (uint16_t)readout(21, i));
        printf("%c %5d  ", i == get(CURSOR) ? '>' : ' ', i);
        int id = readout(20, i);
        if (i) printf("%5d", id);
        else printf("    -");
        printf("  %6d  %02d:%02d   %s  %s", 1 + t / 1440, t / 60 % 24, t % 60, d->code, d->name);
        if (i && id > AWAY_BASE && id <= AWAY_BASE + AWAY_MAX)
            printf("  (away %d min)", id - AWAY_BASE);
        putchar('\n');
    }
}

static int read_file(const char *path, uint8_t *data, size_t cap)
{
    FILE *f = fopen(path, "rb");
    if (!f) { perror(path); return ERROR; }
    size_t n = fread(data, 1, cap, f);
    int ok = fgetc(f) == EOF && !ferror(f);
    if (fclose(f) || !ok) return reject("File is too large or unreadable.");
    return (int)n;
}

/* Negative mode selects the command tape. Pixels are already PBM bit order. */
static int write_file(const char *path, int mode)
{
    FILE *f = fopen(path, "wbx");
    if (!f) { perror(path); return ERROR; }
    int ok;
    if (mode < 0) {
        size_t n = (size_t)encode();
        ok = fwrite(savebuf(), 1, n, f) == n;
    } else if (mode >= 1000) {
        int n=mode-1000;
        const uint8_t *p=view_place(n/4,n%4);
        ok=p && fprintf(f, "P4\n%d %d\n", KAS_W, KAS_H)>0 &&
           fwrite(p,1,KAS_FB_BYTES,f)==KAS_FB_BYTES;
    } else if (mode == PBM_SMALL) {
        ok = fprintf(f, "P4\n416 240\n") > 0 &&
             fwrite(small_frame(0), 1, SMALL_BYTES, f) == SMALL_BYTES;
    } else {
        ok = fprintf(f, "P4\n%d %d\n", KAS_W, KAS_H) > 0 &&
             fwrite(frame(mode), 1, KAS_FB_BYTES, f) == KAS_FB_BYTES;
    }
    if (fclose(f) || !ok) return reject("Incomplete write. Select a new filename and retry.");
    if (mode < 0) unsaved = 0;
    printf("Wrote %s\n", path);
    return DONE;
}

static int number(const char *s, int maximum)
{
    if (!isdigit((unsigned char)*s)) return -1;
    char *end;
    errno = 0;
    long n = strtol(s, &end, 10);
    return errno || *end || n > maximum ? -1 : (int)n;
}

static int take_turn(int id)
{
    if (!allowed(id)) return reject("Unavailable command. Type show for choices.");
    if (play(id) != 1) return reject("The game could not record that turn.");
    unsaved = 1;
    return REDRAW;
}

static int footsteps(int at){
    static const char *const kind[]={"sleep","mend","explore","study","tea","garden","chime","walk","shelter","listen","tin mouse"};
    int n=get(181);
    if(!n||get(154)||(get(2)&CLOSED))return reject("No open pages here.");
    if(at<0||at>n)return reject("Choose an existing step, starting at one.");
    int start=at?at-1:(n>16?n-16:0);
    for(int i=start;i<(at?at:n);i++){
        int t=episode(i,1);
        printf("%5d  Day %d  %02d.%02d  %-7s  %-9s  %d  /  %-7s  %-9s  %d\n",
            i+1,t/1440+1,t/60%24,t%60,current()->room[episode(i,3)].code,kind[episode(i,4)],episode(i,9),
            current()->room[episode(i,7)].code,kind[episode(i,8)],episode(i,10));
        if(at&&episode(i,74)>=0)printf("       Mouse %s to %s  Trip %d  Letters %d  Lamp %04x\n",
          current()->room[episode(i,74)].code,current()->room[episode(i,75)].code,
          episode(i,82),episode(i,80),episode(i,79));
        if(at)printf("       Stamina %d  Solitude %d  Curiosity %d  Wet risk %d%%  Place %d to %d\n",
            episode(i,11),episode(i,12),episode(i,13),episode(i,15),episode(i,65),episode(i,69));
    }
    return DONE;
}
static int execute(char *s)
{
    const char *space = " \t\r\n";
    s += strspn(s, space);
    size_t len = strlen(s);
    while (len && isspace((unsigned char)s[len - 1])) s[--len] = 0;
    if (!*s || *s == '#') return DONE;
    char *arg = s + strcspn(s, space);
    if (*arg) *arg++ = 0;
    arg += strspn(arg, space);
    if (!strcmp(s,"footsteps"))return footsteps(*arg?number(arg,get(181)):0);
    if (!*arg) {
        if (!strcmp(s, "quit")) return QUIT;
        if (!strcmp(s, "show")) { show(1); return DONE; }
        if (!strcmp(s, "help")) { help(); return DONE; }
        if (!strcmp(s, "post")) { post(current(), get(ROOM), 1); return DONE; }
        if (!strcmp(s, "six")) { six_minutes(get(ROOM)); return DONE; }
        if (!strcmp(s, "address")) { address(current(), get(ROOM), 1); return DONE; }
        if (!strcmp(s, "ferry")) { ferry(current(), get(ROOM), 1); return DONE; }
        if (!strcmp(s, "table")) { table(get(ROOM), 1); return DONE; }
        if (!strcmp(s, "history")) { history(); return DONE; }
        if (!strcmp(s, "live")) return recall(get(TOTAL)) ? REDRAW : ERROR;
        int id = number(s, PIN_SITE+2047);
        if (id < 0) return reject("Unknown command or missing argument. Type help.");
        return take_turn(id);
    }
    if (!strcmp(s, "beat")) {
        int taps = number(arg, 3);
        if (taps < 1) return reject("Use beat 1, beat 2 or beat 3 to send one group.");
        return take_turn(GROUP_ONE + taps - 1);
    }
    if (!strcmp(s, "ring")) {
        int n = number(arg, 4);
        if (n < 1) return reject("Use ring followed by a wing number from 1 to 4.");
        return take_turn(CHIME + n - 1);
    }
    if (!strcmp(s, "sail")) {
        int n=number(arg,16);
        if (n<1) return reject("Use sail followed by a pier number from 1 to 16.");
        return take_turn(SAIL+n-1);
    }
    if (!strcmp(s, "cabin")) {
        int n=number(arg,8);
        if (n<1) return reject("Use cabin followed by a number from 1 to 8.");
        return take_turn(CABIN+n-1);
    }
    if (!strcmp(s, "pick") || !strcmp(s, "seat")) {
        int n = number(arg, 4);
        if (n < 1) return reject("Use pick or seat followed by a number from 1 to 4.");
        return take_turn((!strcmp(s, "pick") ? PICK : SEAT) + n - 1);
    }
    if (!strcmp(s,"gauge")||!strcmp(s,"cut")||!strcmp(s,"fast")||!strcmp(s,"slow")){
        if(!get(230))return reject("Open The Watershed first.");
        const wh_world *w=current();
        char *more=arg+strcspn(arg,space);
        if(*more)*more++=0;
        more+=strspn(more,space);
        int r=0;
        while(r<w->room_count&&strcmp(w->room[r].code,arg))r++;
        if(r>=w->room_count)return reject("Use a room code such as N01-33.");
        if(!strcmp(s,"cut")){
            if(more[0]<'0'||more[0]>'3'||!isspace((unsigned char)more[1]))
                return reject("Use cut CODE 0 filename.pbm with a bearing from 0 to 3.");
            int angle=more[0]-'0';
            more+=strspn(more+1,space)+1;
            if(!*more||!view_place(r,angle))return reject("A filename and open shutter are required.");
            return write_file(more,1000+4*r+angle);
        }
        if(*more)return reject("Use a single room code.");
        if(!strcmp(s,"fast")||!strcmp(s,"slow"))return take_turn(TEST_HEAD+r+(!strcmp(s,"slow")?2048:0));
        int next=readout(236,r);
        printf("%s  ID %d  East %d m  South %d m  Height %d cm  Floor %d m2\n"
               "Depth %d mm  High %d mm  Flow %d L/min  In 60 min %d mm  Downstream %s\n",
               arg,r,readout(233,r),readout(234,r),readout(235,r),readout(261,r),
               readout(241,r),readout(242,r),readout(249,r),forecast(r,4),next<0?"outfall":w->room[next].code);
        return DONE;
    }
    if (!strcmp(s, "route")) {
        if (!(get(FLAGS_NOW) & HOME) || (get(FLAGS_NOW) & CLOSED))
            return reject("Night routes open after the shutter.");
        const wh_world *w = current();
        for (int i = 0; i < w->room_count; i++) if (!strcmp(w->room[i].code, arg)) {
            walking_hint(w, get(ROOM), i);
            return DONE;
        }
        return reject("Unknown room. Use an uppercase code, e.g. route N01-01.");
    }
    if (!strcmp(s, "away")) {
        int minutes = number(arg, AWAY_MAX);
        if (minutes < 1) return reject("Use away followed by 1 to 44640 minutes.");
        return take_turn(AWAY_BASE + minutes);
    }
    if (!strcmp(s, "recall"))
        return recall(number(arg, TURN_CAP)) ? REDRAW : reject("That turn does not exist.");
    if (!strcmp(s, "import") || !strcmp(s, "import!")) {
        if (unsaved && !strcmp(s, "import"))
            return reject("Unsaved turns. Use export FILE first or import! FILE to discard.");
        int n = read_file(arg, savebuf(), SAVE_CAP);
        if (n < 0) return ERROR;
        int result = decode(n);
        if (result < 0) return FATAL;
        if (!result) return reject("Invalid save. The current story is unchanged.");
        unsaved = 0;
        return REDRAW;
    }
    if (!strcmp(s, "export")) return write_file(arg, -1);
    if (!strcmp(s, "frame")) return write_file(arg, 0);
    if (!strcmp(s, "small")) return write_file(arg, PBM_SMALL);
    if (!strcmp(s, "map")) return write_file(arg, 1);
    if (!strcmp(s, "coat")) return write_file(arg, 2);
    if (!strcmp(s, "bell")) return write_file(arg, 5);
    if (!strcmp(s, "bridges")) {
        if (get(ADDR_STAGE) < 4 || (get(FLAGS_NOW) & CLOSED))
            return reject("Cross the bridge in The Second Address to see this map.");
        return write_file(arg, 8);
    }
    if (!strcmp(s, "tidechart")) {
        if (get(SHIP_STAGE)<3 || (get(FLAGS_NOW)&CLOSED))
            return reject("Go to the ferry docks to see the tide chart.");
        return write_file(arg,9);
    }
    if (!strcmp(s, "cabins")) {
        if (get(SHIP_STAGE)<5 || (get(FLAGS_NOW)&CLOSED))
            return reject("Cast off to see the cabin directory.");
        return write_file(arg,16);
    }
    if (!strcmp(s, "table")) {
        if (get(TABLE_STAGE) < 4 || (get(FLAGS_NOW) & CLOSED))
            return reject("Begin setting the table to see the four places.");
        return write_file(arg, 17);
    }
    if (!strcmp(s, "lock")) {
        if (!(get(FLAGS_NOW) & HOME) || (get(FLAGS_NOW) & CLOSED))
            return reject("The lock appears after the shutter.");
        return write_file(arg, 6);
    }
    if (!strcmp(s, "atlas") && (get(FLAGS_NOW) & HOME)) return write_file(arg, 4);
    if (!strcmp(s, "evidence")) {
        if (!(get(FLAGS_NOW) & RECORD)) return reject("The record has not been recovered.");
        return write_file(arg, 3);
    }
    return reject("Unknown command or extra argument. Type help.");
}

int main(int argc, char **argv)
{
    int script = 0;
    const char *pack = "assets/ink.pak";
    for (int i = 1; i < argc; i++) {
        if (!strcmp(argv[i], "--script")) script = 1;
        else if (!strcmp(argv[i], "--ink") && i + 1 < argc) pack = argv[++i];
        else {
            int usage = !strcmp(argv[i], "--help");
            fprintf(usage ? stdout : stderr, "Usage  %s [--script] [--ink PATH]\n", argv[0]);
            if (usage) help();
            return usage ? 0 : 2;
        }
    }
    if (read_file(pack, plates_buf(), INK_SIZE) != INK_SIZE || !new_game()) {
        fprintf(stderr, "Startup failed. Check the ink pack (%d bytes) and game layout.\n", INK_SIZE);
        return 1;
    }
    if (!script) puts("WATCHING HOLE  |  Enter a number or type help. Use export FILE to save.");
    show(!script);
    for (;;) {
        if (!script) fputs(unsaved ? "* > " : "> ", stdout);
        if (fflush(stdout)) return 1;
        char buf[4096];
        size_t len = 0;
        int c, malformed = 0;
        while ((c = getchar()) != '\n' && c != EOF) {
            if (!c || len == sizeof buf - 1) malformed = 1;
            else buf[len++] = (char)c;
        }
        if (c == EOF && (ferror(stdin) || (!len && !malformed))) break;
        buf[len] = 0;
        int status = malformed ? reject("Invalid or excessively long line.") : execute(buf);
        if (status == QUIT) break;
        if (status == FATAL) {
            fputs("Cannot restore the session after a failed import.\n", stderr);
            return 1;
        }
        if (status == ERROR && script) return 1;
        if (status == REDRAW) show(!script);
    }
    return ferror(stdin) || fflush(stdout) ? 1 : 0;
}
