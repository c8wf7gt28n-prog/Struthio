/* One deterministic story shared between the native host and the browser.
 * The live journal is immutable during recall. Saves re-run accepted commands.
 */
#include "game.h"
#include "atlas.h"
#include "echoes.h"
typedef struct {
    uint32_t end;
    const char *line;
    uint16_t cmd,room;
} Turn;
static wh_world live, past;
static void reset_index(void);
static void reset_rounds(void);
static wh_world memory_world;
static int in_memory;
static wh_history logbook;
static Turn turns[TURN_CAP + 1];
static int total, cursor;
static uint8_t bytes[SAVE_CAP], backup[SAVE_CAP];
static int bad;
static int old_prefix,upgraded,prior_rules; /* Set only within a legacy save replay. */
const wh_world *current(void) { return in_memory?&memory_world:cursor==total ? &live : &past; }
const char *line(void) { return turns[cursor].line; }
const char *turn_text(int turn) { return turn>=0 && turn<=total ? turns[turn].line : ""; }
uint32_t digest(void) { return wh_state_hash(current()); }
static int bit(int mask) { return (FLAGS(&live)&mask)!=0; }

/* Keep the v2 room layout intact. Each of these unused room object words
 * belongs to one piece of her project. They are journalled like water. */
#define AWAY_CLOCK 8
#define WIRE_CLOCK 3
#define LATCH_CLOCK 15
#define SURVEY_CLOCK 2
static const int marks[]={0,15,60,180,360,480};
static int stage_of(int work){
    int i=0;
    while(i<5 && work>=marks[i+1]) i++;
    return i;
}
static int work(const wh_world *w){return (int)w->state[WIRE_CLOCK].object_bits;}
const char *bell_note(int stage){
    static const char *const lines[]={
        "A needle, a screw and the turned-up hem of her coat. She rolls the screw under one finger, listening.",
        "I pulled a thread out of my lining. By the time I had enough for the bell my hand went clean through the pocket. I've sewn it shut.",
        "The brass spool sticks halfway round. She feeds it a bead of grease on the point of her needle.",
        "She hangs the screw inside an upturned cup. It swings clear of the rim. Half an inch more thread does it.",
        "She draws the loose end through a crack beside the glass. The cup trembles on your side.",
        "Three rings. She cups the whole thing to her ear, screw and all.",
        "I can call you now. I used to have to stand under that lamp and hope you were looking."
    };
    return stage>=0 && stage<=6 ? lines[stage] : "";
}

static void change(int room, int field, int value, int actor, int type) {
    if (wh_set(&live,&logbook,room,field,value,actor,type)<0) bad=1;
}
static void set(int room,int field,int value) {
    change(room,field,value,WH_ACTOR_KASANDRA,WH_EVENT_SET);
}
static void flags(int mask) { set(0,WH_F_OBJECT_BITS,FLAGS(&live)|mask); }
static void affect(int signal,int amount) {
    if (wh_signal(&live,&logbook,signal,amount)) bad=1;
}
static void network(int system,int field,int delta) {
    if (wh_system_delta(&live,&logbook,system,field,delta,WH_ACTOR_MACHINE)<0) bad=1;
}
static void advance_beds(unsigned from,unsigned to);
static void elapsed(unsigned m) {
    advance_beds(live.minute,live.minute+m);
    change(WH_ROOM_NONE,WH_F_WORLD_MINUTE,live.minute+m,WH_ACTOR_WORLD,WH_EVENT_CLOCK);
}
static void focus(int v) { set(live.kasandra.room,WH_F_VIEW,v); }
static void arrive(int r) {
    change(WH_ROOM_NONE,WH_F_KAS_ROOM,r,WH_ACTOR_KASANDRA,WH_EVENT_MOVE);
    int visits=live.state[r].memory;
    set(r,WH_F_MEMORY,visits<255 ? visits+1 : 255);
    focus(r==0 && live.state[0].water ? 3 : 0);
}
#include "night_shift.h"
#include "compact.inc"
#include "six.inc"
#include "address.inc"
#include "ferry.inc"
#include "table.inc"
#include "captions.h"
#include "sightlines.inc"
#include "layers.inc"
static void note(int cmd,const char *msg) {
    turns[total].cmd=(uint16_t)cmd;
    turns[total].room=live.kasandra.room;
    turns[total].line=msg;
    turns[total].end=logbook.count;
    cursor=total;
}
int new_game(void) {
    if(in_memory)return 0;
    total=cursor=bad=old_prefix=upgraded=prior_rules=0;
    logbook.count=logbook.rejected=0;
    if(wh_layout(&live)) return 0;
    reset_index();reset_rounds();
    elapsed(20*60+12);
    network(0,WH_F_TEMPERATURE,220);
    network(0,WH_F_PRESSURE,100);
    set(0,WH_F_POWER,1);
    set(0,WH_F_SAFETY,190);
    set(WH_ROOM_NONE,WH_F_KAS_TRUST,24);
    arrive(0);
    note(65535,"I leave my blanket open so the pipe can warm the inside. Someone's folded it. They've put the burnt corner up by my mouth.");
    return !bad;
}
/* Each district contains a distant spur, a through route and a cul-de-sac.
 * Plates are discoverable in any order, including on the way back. */
int plate_at(int r) {
    if(r<16 || r>=512) return -1;
    int n=(r-16)%31;
    return n==5?0:n==21?1:n==30?2:-1;
}
int plate_count(const wh_world *w) {
    int k=0;
    for(int i=16;i<512;i++) if(w->state[i].object_bits&FOUND) k++;
    return k;
}
const char *record_text(int r){
    int n=plate_at(r);
    if(n<0 || !(current()->state[r].object_bits&FOUND)) return "";
    return echoes[(r-16)/31][n];
}
static int path(int r,int d) {
    if(d<0 || d>=2048 || (d>=16 && !bit(HOME))) return 0;
    if((r==15&&d==11)||(r==11&&d==15)) return bit(LIFT);
    if((r==6&&d==14)||(r==14&&d==6)) return bit(EYE);
    for(unsigned i=0;i<live.edge_count;i++){
        const wh_edge *e=&live.edge[i];
        if(e->from==r && e->to==d && e->open && e->kind<=WH_EDGE_LIFT) return 1;
    }
    return 0;
}
#include "geography.inc"
#include "climate.inc"
#include "fieldnotes.inc"
#include "visits.inc"
#include "hours.inc"
#define INTERVAL 512
typedef struct {
    wh_room_state state[WH_MAX_ROOMS];
    uint32_t minute,sequence;
    wh_kasandra kas;
    wh_observer obs;
} Checkpoint;
static void store_checkpoint(Checkpoint *c){
    for(int i=0;i<2048;i++) c->state[i]=live.state[i];
    c->minute=live.minute;c->sequence=live.next_sequence;
    c->kas=live.kasandra;c->obs=live.observer;
}

#include "autonomy.inc"
#include "fabric.inc"
#include "seep.inc"
#include "rounds.inc"
#include "house.inc"
#include "years.inc"
static void advance_beds(unsigned from,unsigned to){
    if(life_on(&live))grow(from,to);
}
/* The clock belongs to the decision instant, before the minute a look takes. */
static int night_question(void){
    return !live.kasandra.room&&!live.state[0].water&&bit(NEVER)&&!bit(SAW|KEPT|HOME)
        &&live.minute%1440>=134&&live.minute%1440<240;
}
int allowed(int cmd) {
    if(in_memory||cursor!=total || cmd<0 || total>=TURN_CAP) return 0;
    const int r=live.kasandra.room;
    if(cmd>AWAY_BASE && cmd<=AWAY_BASE+AWAY_MAX){
        if(bit(CLOSED))return 1;
        if(r==0 && bit(RETURNING) && !bit(HOME))return 0;
        /* Never use elapsed time to skip her question at 02:14. */
        if(night_question())return 0;
        return 1;
    }
    if(drawn_shutter(&live))return cmd==WAIT||visits_allowed(cmd,r);
    if(cmd>=NIGHT_STEP && cmd<NIGHT_STEP+1536)
        return !bit(CLOSED)&&path(r,512+cmd-NIGHT_STEP);
    if(cmd>=YEARS&&cmd<YEARS_LIMIT)return yr_allowed(cmd);
    if(ya(&live,Y_START)){
        if((cmd>=807&&cmd<818)||(cmd>=PIN_SITE&&cmd<PIN_SITE+2048))return yr_allowed(cmd);
        if(cmd==INNER)return 0;
    }
    if(cmd>=INNER&&cmd<INNER_LIMIT)return il_allowed(cmd);
    if(cmd>=HOUSE&&cmd<HOUSE_LIMIT)return hk_allowed(cmd,r);
    if((cmd>=ROUNDS&&cmd<LIMIT)||(cmd>=PIN_SITE&&cmd<PIN_SITE+2048))return round_allowed(cmd);
    if((cmd>=WATERSHED&&cmd<ROUNDS)||(cmd>=TEST_HEAD&&cmd<TEST_HEAD+4096))return hydro_allowed(cmd);
    if(cmd>=LIMIT) return 0;
    if(bit(CLOSED)) return cmd==WAIT;
    if(r==0 && bit(RETURNING) && !bit(HOME)) return cmd==GIVE || cmd==WATCH;
    if(cmd>=OWN_LIFE)return mind_allowed(cmd);
    if(cmd>=HOURS)return hours_allowed(cmd,r);
    if(cmd>=675&&cmd<=695)return compact_allowed(cmd,r);
    if(cmd>=SECTION)return layer_allowed(cmd,r);
    if(cmd>=INVITE)return table_allowed(cmd,r);
    if(cmd>=NIGHT_FERRY)return ferry_allowed(cmd,r);
    if(cmd>=SAUCER)return address_allowed(cmd,r);
    if(cmd>=CHAIR)return six_allowed(cmd,r);
    if(cmd>=TAKE_TICKET)return night_allowed(cmd,r);
    if(cmd<VIEW) return path(r,cmd);
    if(cmd<KNOCK) return cmd-VIEW<live.room[r].view_count && cmd-VIEW!=live.state[r].view;
    if(cmd<VALVE) return 1;
    if(cmd<DRAIN) return r==1 && !bit(FLOOD);
    if(cmd<USE) return r==10 && bit(TAG) && !bit(CLEARED);
    if(cmd==WAIT) return 1;
    if(cmd==REST) return r==0 && !live.state[0].water && !bit(HOME);
    if(cmd==MARK) return r>=16;
    if(cmd==RETURN) return r==7 && bit(MIRROR) && !bit(RETURNING);
    if(cmd>=INSPECT && cmd<RAIN) return r==7 && !bit(RETURNING);
    if(cmd==RAIN) return r==0 && bit(HOME) && plate_count(&live)==48;
    if(cmd!=USE) return 0;
    switch(r){
    case 0: return (bit(FLOOD)&&!bit(TAG)) ||
            night_question();
    case 5: return !bit(RECORD);
    case 6: return !bit(EYE) && bit(LENS)&&bit(RECORD)&&bit(SIGNAL);
    case 9: return !bit(FUSE);
    case 12:return !bit(KITCHEN);
    case 13:return !bit(LENS);
    case 15:return bit(FUSE)&&bit(CLEARED)&&!bit(LIFT);
    default:return plate_at(r)>=0 && !(live.state[r].object_bits&FOUND);
    }
}
static const char *first(int r) {
    static const char *const arrivals[]={
        "There's my coat on its hook. One sleeve up inside the other, the way I left it.",
        "The old plate lies. Follow the single band from B5-02 back to its wheel. I need to shut that line to free the lift.",
        "A second set of rungs. Wet at the bottom, nearly dry at the top. Something's been climbing up.",
        "She puts a tumbler to the door. A little way above her ear, on the other side, glass taps wood.",
        "I put my ear to the water. There's the knock from beside my bed, close enough to make my jaw ache.",
        "The paper moth folds its wings and slips into the crack between two drawers.",
        "Every seat faces my bench. Even the one with my name on it.",
        "For a minute I thought I could smell rain. Then the door swung shut and I knew it was the oil on the hinges.",
        "The left stair sings when I put my weight on it. The right one answers before I move.",
        "A drawer of porcelain fuses. I hold them up to the light one by one. The wire in number nine runs all the way across.",
        "The drains share a wheel. I need the number stamped under my bed.",
        "There's a space on the manifest for the name of the lift operator. Who filled it in? The ink comes off on my finger.",
        "I put my hand straight on the spoons. I've never been in this kitchen in my life.",
        "There's a flash of light on the velvet when I breathe. A crescent of glass, pointing both ends at me.",
        "The second time I count the steps there's one fewer. I'm keeping my mouth shut the rest of the way.",
        "Two empty clips, a porcelain fuse apart. Someone's scratched B5-09 deep enough to raise a curl of paint."
    };
    /* Leave the first camera's own observation visible on ordinary streets. */
    if(r>=16) return plate_at(r)>=0 ? "There's a copper plate under the plaster. The screws are still warm enough to leave a mark." : "";
    return arrivals[r];
}
static const char *walk(int r){
    arrive(r);
    if(r>=512)return night_move(r);
    if(r==0){
        if(bit(RETURNING)&&!bit(HOME)) return "I can fit the shutter myself. There's one thing I want settled first. Will you let me close it from in here?";
        if(live.state[0].water) return "The floor's under water. If I lie flat along the bench I can just get my hand round the collar underneath.";
        if(bit(ROOF)) return "I put the crank where I can reach it from bed. You can stay till it clears.";
        if(bit(HOME) && plate_count(&live)==48) return "She hangs all forty-eight pieces of copper over the bench. Then she takes down a tin of dried peas and reads the instructions.";
        if(bit(HOME)) return "You came back. Give me a minute. I put the kettle on for one.";
        if(bit(CLEARED)) return "Dry again. I stand with my back against the dark line on the wall. That's how much of me was under.";
    }
    if(r==10 && bit(TAG)&&!bit(CLEARED)) return "One of these drains takes the water out of my room. Which line did we see?";
    if(r==15 && bit(LIFT)) return "The cage is still running. The winding handle goes round and round at the height of a man's elbow. Nobody there.";
    if(r==1 && bit(HOME)) return "I've wound black thread round the wheel. Even in the dark my thumb knows when it's been all the way round.";
    if(r==1 && bit(FLOOD)) return "The fourth wheel is shut. I can feel the other three through my boots.";
    if(r==9 && bit(FUSE)) return "There is one clean circle where the fuse used to be.";
    if(r==6 && bit(EYE)) return "The shutter release moves under my thumb. I try it again, just for the pleasure of it.";
    if(r==7 && bit(RETURNING)) return "The buttons are polished by hands just like mine.";
    if(r==5 && bit(RECORD)) return (adr(&live)&15)>=7?
        "Eight's drawer is still open an inch. I kneel on the tiles. I can see daylight through the back.":
        "Eight is still in the drawer. I left it open an inch.";
    if(r==13 && bit(LENS)) return "A crescent of clean velvet in a bed of dust.";
    if(r>=16 && (live.state[r].object_bits&FOUND)) return echoes[(r-16)/31][plate_at(r)];
    if(r>=16 && (live.state[r].object_bits&CHALK)) return "Her sleeve catches the doorpost. Half the cross comes away on the wool. She tries to rub it back.";
    return first(r);
}
static const char *knock(int n,int pending){
    int r=live.kasandra.room;
    affect(WH_SIGNAL_TAP,n);
    if(n==3 && work(&live)>=480 && !bit(BELL_ANSWER)){
        flags(BELL_ANSWER);
        if(r==3){flags(SIGNAL);focus(2);}
        if(bit(SAW) || live.observer.intrusion>=10)
            return "I heard all three. Leave the cloth where it is. I can talk to you through the bell.";
        return bell_note(6);
    }
    if(r==3 && n==3){
        flags(SIGNAL);
        focus(2);
        return "Three means wait. She scratches three dots on her cuff. A fourth knock comes from the empty stair.";
    }
    if(r==0 && live.state[0].view==4 && (prior_rules?!bit(SAW|KEPT|HOME):pending)) {
        flags(SAW);
        affect(WH_SIGNAL_BREACH_PRIVACY,7);
        return "She shades the lamp with her hand. The glint above it stays. 'You were there last night too.'";
    }
    if(n==3 && bit(SIGNAL)) return "She waits. The third knock comes back from much farther away than the first two.";
    if(n==2) return "Two quiet knocks come back, slightly out of time.";
    return n==1 ? "She lifts her head. The second knock would go here." : "Three knocks. She mouths a question at the wall.";
}
static const char *use(int r){
    switch(r){
    case 0:
        if(live.state[0].water){
            flags(TAG); focus(3);
            return "H3. She copies it on the dry inside of her cuff. The same stamp is down at the sluice.";
        }
        flags(KEPT); affect(WH_SIGNAL_RESPECT_PRIVACY,12); focus(1);
        return "You draw the cloth over the glass. You can hear the thread going through the wool. On the third stitch she starts to sing.";
    case 5:
        flags(RECORD); focus(3); set(WH_ROOM_NONE,WH_F_KAS_CONTINUITY,190);
        return "Eight slept beside my pipe. I'm Nine. I pull the next drawer open with one finger. Clean paper for Ten.";
    case 6:
        flags(EYE); focus(1); network(3,WH_F_OBSERVATION,1);
        set(WH_ROOM_NONE,WH_F_KAS_AUTONOMY,80);
        return "It's my bench up there. Three taps and the picture stops. The woman on the bench slips a hand out from under the blanket and taps back. The last stair unlocks.";
    case 9: flags(FUSE); focus(1); return "She wraps fuse 09 in a scrap of pocket lining and holds it against her ribs till she can feel it through the cloth.";
    case 12: flags(KITCHEN); focus(2); return "Half a photograph slips from under the phone. A woman with my voice says, 'Leave a little light in the hall.'";
    case 13: flags(LENS); focus(1); return "A cracked lens. I turn it till the two halves of the scratch on the wall meet. 09-K.";
    case 15:
        flags(LIFT); focus(1); network(2,WH_F_POWER,1);
        return "Fuse 09 clicks home. The chain above her goes taut, one link at a time.";
    default:
        set(r,WH_F_OBJECT_BITS,live.state[r].object_bits|FOUND);
        return echoes[(r-16)/31][plate_at(r)];
    }
}
static const char *latch_hour(void){
    if((live.observer.intrusion>=10 || bit(SAW)) && !bit(SECOND)){
        flags(SECOND); return "An hour later the latch lifts halfway. One leg of a chair drags across the concrete. The latch drops again.";
    }
    set(0,WH_F_OBJECT_BITS,(FLAGS(&live)&~CLOSED)|HOME);
    set(0,WH_F_EPOCH,4); set(WH_ROOM_NONE,WH_F_KAS_AUTONOMY,255);
    network(0,WH_F_TEMPERATURE,90); network(0,WH_F_PRESSURE,80);
    return bit(KITCHEN)?"I left a light in the hall. Come on in. I want to show you what I found behind the old maps.":"While you were out I found a way into the walls. There's room for you if you come sideways.";
}
static void wire_step(int stage){
    /* In the shelter she takes the physical routes herself. Elsewhere
     * she works from her coat so an absence cannot strand the player. */
    int r=live.kasandra.room;
    if(!r && beat(&live))return;
    if(r==0 && stage==1) focus(1);
    int d=-1;
    if(stage==2 && (r==0 || r==3))d=8;
    if(stage==3 && r==8)d=3;
    if(stage==4 && r==3)d=8;
    if(stage==5 && r==8 && (!bit(RETURNING) || bit(HOME)))d=0;
    if(d>=0 && !live.state[d].water && path(r,d))arrive(d);
}
static int survey_neighbor(int from){
    /* Stay clear of the final door, major choices and flooded passages.
     * The survey never collects an object, opens a gate or chalks a door. */
    for(int i=0;i<live.edge_count;i++){
        const wh_edge *e=&live.edge[i];
        int d=e->to;
        if(e->from!=from || e->kind>WH_EDGE_LIFT || !e->open ||
           d==7 || d==0 || (d>=512&&from<512) || live.state[d].memory>1 || live.state[d].water) continue;
        if(path(from,d)&&path(d,from))return d;
    }
    return -1;
}
static const char *away_base(int minutes){
    int left=minutes;
    set(AWAY_CLOCK,WH_F_OBJECT_BITS,(int)live.state[AWAY_CLOCK].object_bits+minutes);
    const char *report=NULL;
    while(bit(CLOSED) && left){
        int held=(int)live.state[LATCH_CLOCK].object_bits;
        int spend=60-held;
        if(left<spend)spend=left;
        elapsed((unsigned)spend);
        left-=spend;held+=spend;
        set(LATCH_CLOCK,WH_F_OBJECT_BITS,held%60);
        if(held==60)report=latch_hour();
    }
    if(bit(CLOSED))return "The shutter is down. A single chair leg scrapes across the floor.";
    if(!left)return report;
    if(live.state[live.kasandra.room].water){
        int r=live.kasandra.room;
        int d=r==0?8:r==2?0:r==4?10:-1;
        if(d>=0 && path(r,d)){
            arrive(d);
            if(d==0 && live.state[0].water && path(0,8))arrive(8);
            report="I left as the water reached the tops of my boots. I kept the blanket dry by carrying it on my head.";
        }
    }
    if(life_on(&live)){
        int spent=do_errand((unsigned)left);
        if(spent){left-=spent;report="The joint's holding. I've got a pan under it anyway. An empty pan makes a good alarm.";}
    }
    int before=work(&live);
    if(before<480){
        int end=before+left<480?before+left:480, at=before;
        for(int s=1;s<=5;s++)if(at<marks[s] && end>=marks[s]){
            elapsed((unsigned)(marks[s]-at));left-=marks[s]-at;at=marks[s];
            wire_step(s);
            set(WIRE_CLOCK,WH_F_OBJECT_BITS,at);
            report=bell_note(s);
        }
        if(end>at){
            elapsed((unsigned)(end-at));left-=end-at;
            set(WIRE_CLOCK,WH_F_OBJECT_BITS,end);
        }
    }
    if(bit(BELL_ANSWER) && !aboard(&live) && (live.kasandra.room||!beat(&live)||beat(&live)==12)){
        int start=live.kasandra.room;
        int saved=(int)live.state[SURVEY_CLOCK].object_bits;
        if(saved+left>=120 && !live.state[start].water){
            int d=survey_neighbor(start);
            if(d>=0){
                int v=live.state[start].view;
                int trip=120-saved,back=trip<7?trip:7;
                elapsed((unsigned)(trip-back));left-=trip;saved=0;
                arrive(d);elapsed((unsigned)back);arrive(start);focus(v);
                report="I tried a door while you were gone. See the new mark on the map? That's as far as I got before I turned back.";
            }
        }
        set(SURVEY_CLOCK,WH_F_OBJECT_BITS,(saved+left)%120);
        if(!report){
            static const char *const returns[]={
                "I put the bell beside my pillow. When it woke me I was laughing. I'd forgotten what it was like to be wanted in the middle of the night.",
                "I left the blanket open and laid the thread across it. When I got back the blanket was folded. The bell never rang.",
                "I tied the thread to the door handle. When I drew it back there was a knot in the other end. Whoever tied it has good nails.",
                "There are two shadows under the cup. I checked. Only one screw.",
                "I tried ringing it underwater. The answer came through my teeth.",
                "Last night I let out enough thread to lie in coils on the floor. Every coil was there this morning. I slept."
            };
            report=returns[(live.state[AWAY_CLOCK].object_bits/120)%6];
        }
    }
    if(left)elapsed((unsigned)left);
    if(report)return report;
    if(before==480)return "Three more rings. This time she holds the thread between finger and thumb and feels for the first tug.";
    return "She leaves the needle in her cuff. The thread still runs to her pocket.";
}
/* A bell stage reached while you were away is the news, as in away_base.
 * Not behind the shutter or her slats, nor at the Warm Wall when she has
 * asked for them and they may come down before you are back. Text only. */
static const char *bell_news(int stage,const char *message){
    int now=stage_of(work(&live));
    if(now<=stage||bit(CLOSED)||drawn_shutter(&live)||
       (!live.kasandra.room&&visits_read(&live,150,0)==CUP_REQUEST))return message;
    return bell_note(now);
}
static const char *absence(int minutes){
    if(!live.kasandra.room && sitting(&live)==9 && table_quiet(&live)<3){
        away_base(minutes);
        return table_wait(minutes);
    }
    if(voyage(&live)==10 && aboard(&live)){
        away_base(minutes);
        return night_watch(minutes);
    }
    int s=beat(&live);
    if(live.kasandra.room || (s!=2 && s!=9))return away_base(minutes);
    int n=6-minutes_alone(&live);
    if(n>minutes)n=minutes;
    away_base(n);
    const char *line6=six_away(n);
    if(n<minutes)away_base(minutes-n);
    return line6;
}
static const char *act(int cmd){
    if(cmd>=YEARS&&cmd<YEARS_LIMIT)return yr_act(cmd);
    if(cmd>=INNER&&cmd<INNER_LIMIT)return il_act(cmd);
    if(cmd>=HOUSE&&cmd<HOUSE_LIMIT)return hk_act(cmd);
    if((cmd>=ROUNDS&&cmd<LIMIT)||cmd>=PIN_SITE)return round_act(cmd);
    if((cmd>=WATERSHED&&cmd<ROUNDS)||cmd>=TEST_HEAD)return hydro_act(cmd);
    if(cmd>=OWN_LIFE&&cmd<LIMIT)return mind_act(cmd);
    if(cmd>=HOURS&&cmd<LIMIT)return hours_act(cmd);
    if(cmd>=SECTION && cmd<LIMIT){
        if(!(gear(&live)&DEEP_MARK))gear_write(gear(&live)|DEEP_MARK);
        if(cmd<675 || cmd>695)return layer_act(cmd);
    }
    if((gear(&live)&15)&&!(cmd<VIEW&&(gear(&live)&15)<=4&&!(cmd==0&&bit(RETURNING)&&!bit(HOME))))look(0);
    if(cmd>=675&&cmd<=695)return compact_act(cmd);
    if(cmd>=NIGHT_STEP){elapsed(7);return walk(512+cmd-NIGHT_STEP);}
    if(cmd>AWAY_BASE){
        int before=live.kasandra.room,stage=stage_of(work(&live));
        const char *message=absence(cmd-AWAY_BASE),*lamp=tend_room(before,cmd-AWAY_BASE,message);
        /* A finished lamp job waits its turn behind the bell. */
        const char *bell=bell_news(stage,NULL);
        return bell&&message==bell?message:lamp;
    }
    if(cmd>=INVITE)return table_act(cmd);
    if(cmd>=NIGHT_FERRY)return ferry_act(cmd);
    if(cmd>=SAUCER){elapsed((cmd>=WING&&cmd<POCKET_ITEM)||cmd==HUB?3:1);return address_act(cmd);}
    if(cmd>=CHAIR){elapsed(1);return six_act(cmd);}
    if(cmd>=TAKE_TICKET){
        elapsed(cmd>=MAIL_HOME&&cmd<LAST_LETTER?12:1);
        return night_act(cmd,live.kasandra.room);
    }
    int r=live.kasandra.room;
    int pending=night_question();
    elapsed(cmd<VIEW?7:cmd==WAIT?60:1);
    if(cmd<VIEW) return walk(cmd);
    if(cmd<KNOCK){
        focus(cmd-VIEW);
        if(r==0 && cmd==VIEW+4 && (prior_rules?(bit(NEVER)&&!bit(SAW|KEPT|HOME)):pending)){
            affect(WH_SIGNAL_BREACH_PRIVACY,7); flags(SAW);
            return "'I heard it open.' She was awake. She makes a short stroke beside the lamp, the length of a match.";
        }
        if(r==0 && cmd==VIEW+4) affect(WH_SIGNAL_LOOK,2);
        return ""; /* the atlas supplies the description for this viewpoint */
    }
    if(cmd==KNOCK+1 && !r && !live.state[0].view && sitting(&live)>=12)return call_home();
    if(cmd<VALVE) return knock(cmd-KNOCK+1,pending);
    if(cmd<DRAIN){
        if(cmd!=VALVE+3){
            affect(WH_SIGNAL_LOOK,1);
            static const char *const misses[]={"The turbine loses a beat. She opens the wheel again and waits for it to catch up.","The steam dies at the vent. She runs a wet finger under the lettering. The enamel plate is wrong.","Spoons rattle in a drawer below her feet. That pipe goes to the mess."};
            return misses[cmd-VALVE];
        }
        network(0,WH_F_TEMPERATURE,-90); network(0,WH_F_PRESSURE,-80);
        network(1,WH_F_WATER,80); flags(FLOOD); set(0,WH_F_EPOCH,1); focus(3);
        return "The pipe cools. A check valve coughs back through the drains. The loose end of the blanket lifts. Water's coming in under the bench.";
    }
    if(cmd<USE){
        if(cmd!=DRAIN+2) return "The wheel kicks back hard enough to sting. She turns her cuff out to check the number.";
        flags(CLEARED); network(1,WH_F_WATER,-80); set(0,WH_F_EPOCH,2); focus(2);
        return "The water falls away from all three gauges. In the sudden quiet she hears the lift brake let go.";
    }
    if(cmd==USE) return use(r);
    if(cmd==RAIN){
        focus(2);
        if(bit(ROOF))return "A little harder this time. I want to hear it on the far side of the wall.";
        flags(ROOF);
        return "She turns the crank. Below her, someone opens a window. 'I know what the rain is made of. I still like the rain.'";
    }
    if(cmd==MARK){
        set(r,WH_F_OBJECT_BITS,live.state[r].object_bits^CHALK);
        return live.state[r].object_bits&CHALK ? "She chalks a white cross on the doorpost and a much smaller one on her map." : "She rubs the cross out with her sleeve. Four white streaks on the wool.";
    }
    if(cmd==REST){
        elapsed((1440+134-live.minute%1440)%1440); focus(1); flags(NEVER);
        set(WH_ROOM_NONE,WH_F_KAS_FATIGUE,0);
        return bit(SAW|KEPT)?"At 02:14 the pipes give their little shiver. She pulls the blanket up without opening her eyes.":
            "02:14. She turns her back to the glass. A corner of the cloth hangs within your reach.";
    }
    if(cmd==GIVE || cmd==WATCH){
        if(cmd==WATCH){ flags(SAW); affect(WH_SIGNAL_BREACH_PRIVACY,15); }
        else affect(WH_SIGNAL_RESPECT_PRIVACY,20);
        flags(CLOSED); set(0,WH_F_EPOCH,3); set(WH_ROOM_NONE,WH_F_KAS_AUTONOMY,220);
        return cmd==WATCH?"'That was the last one.' She looks straight at you till the shutter comes between you.":"The latch slides home. For the first time she can close the glass from inside. You hear her try the handle twice.";
    }
    if(cmd==WAIT){
        if(bit(CLOSED)){
            const char *answer=latch_hour();
            if(!bit(CLOSED))set(LATCH_CLOCK,WH_F_OBJECT_BITS,0);
            return answer;
        }
        if(r==0 && live.state[0].water){
            arrive(8);return "The cold gets up into her knees. She takes the stairs to the Brass Landing without waiting for a signal.";
        }
        if(r==0 && !bit(HOME)){
            focus(1);
            /* The hour ran past four and nobody answered her question. */
            if(pending&&!night_question())
                return "At four she stops glancing up at the glass. 'Not tonight, then.' She unpicks the seam to the last good stitch and starts again.";
            return "She unpicks the seam as far as the last good stitch, turns the cloth inside out and starts again.";
        }
        return "An hour goes by. The ticks in the cooling pipes get farther and farther apart.";
    }
    if(cmd==RETURN){
        flags(RETURNING); set(WH_ROOM_NONE,WH_F_KAS_AUTONOMY,160);
        /* Let the plate she read change what she takes home. No new save bits. */
        const unsigned read_plates=live.state[7].object_bits;
        if(read_plates&2u)return "I drew a line from the woman at this end to the woman at the other. Halfway across I had to lift the pencil. Take me home.";
        if(read_plates&8u)return "Eight had a bed. Now she has a drawer. I'd like to sleep in my bed tonight, with my feet hanging over the end. Take me home.";
        return "All those nights I lay there wishing I was somewhere else. I meant I'd be there too. Take me home.";
    }
    static const char *const legends[]={
        "STOP. The clock would stop with me. How would I know if it started again? How many times have I stood here asking?",
        "EXPORT. A woman steps out into the sun. The one who pressed the switch is still here, holding it down.",
        "RESET. A clean blanket. I look for the burnt corner. There ought to be a row of blue stitches there. I remember biting the thread.",
        "ARCHIVE. This is how Eight got into the drawer.",
        "DELETE. The wire runs under my heel. I lift my foot to let it go. The end of the wire comes up with me."
    };
    flags(MIRROR);
    set(7,WH_F_OBJECT_BITS,live.state[7].object_bits|(1<<(cmd-INSPECT)));
    return legends[cmd-INSPECT];
}

/* Checkpoints cache the mutable portion only. A historical view cannot
 * issue commands, and encoding always targets the present. */
static Checkpoint checkpoints[TURN_CAP/INTERVAL];
int play(int cmd){
    if(!allowed(cmd)) return 0;

    uint32_t start=logbook.count;
    bad=0;
    int source=live.kasandra.room;
    int wet=(gear(&live)&DEEP_MARK)&&source<512&&floor_water(&live,source);
    unsigned old_minute=live.minute;
    /* A wire-format change is only needed once a turn can replay differently. */
    int changed=!prior_rules&&((cmd>=HOUSE&&cmd<HOUSE_LIMIT)||(cmd==725&&old_minute%30==29)||
        (!source&&!night_question()&&!bit(SAW|KEPT|HOME)&&
          ((cmd==VIEW+4&&bit(NEVER))||(cmd>=KNOCK&&cmd<VALVE&&live.state[0].view==4))));

    int previous=self(&live,NDEC),prior_rounds=self(&live,NR_COUNT);
    int away=cmd>AWAY_BASE&&cmd<=AWAY_BASE+AWAY_MAX;
    if(mind_on()&&!away)come_back();
    int longrun=ya(&live,Y_START)&&((away&&round_free())||(cmd>=814&&cmd<=817)||(cmd>=892&&cmd<YMARK));
    int patrol=longrun||(away&&round_free())||(cmd>=814&&cmd<=817);
    int own=!patrol&&away&&mind_on()==1&&free_hours();
    const char *message;
    if(longrun){
        int minutes=away?cmd-AWAY_BASE:cmd==814?15:cmd==815?60:cmd==816||cmd==892?360:cmd==817||cmd==893?1440:cmd==894?10080:43200;
        message=yr_time(minutes);
    }else if(patrol){
        message=round_time(away?cmd-AWAY_BASE:cmd==814?15:cmd==815?60:cmd==816?360:1440);
    }else if(own){
        int rung=stage_of(work(&live));
        message=own_time(cmd-AWAY_BASE);
        (void)tend_room(source,cmd-AWAY_BASE,message);
        message=bell_news(rung,message);
    }else{
        message=act(cmd);
        hours_tick(old_minute,cmd);
    }
    int dest=live.kasandra.room;
    if(!patrol&&source!=dest&&self(&live,NR_START)){
        wheel(NR_GOAL,0);wheel(NR_PROGRESS,0);wheel(NR_LAST,0);
    }
    if(!patrol&&!own&&wet&&dest!=source&&dest<512&&!bit(CLOSED))
        set(dest,WH_F_DAMAGE,live.state[dest].damage|32);
    if(bad){
        discard_rounds(prior_rounds);
        for(int i=indexed-1;i>=previous;i--){
            last_here[diary[i].v[3]]=diary[i].v[16];
            if(tin_on()&&i>=self(&live,TIN)-1)last_mouse[diary[i].v[75]]=diary[i].v[93];
        }
        indexed=previous;
        (void)wh_cancel_turn(&live,&logbook,start);
        return -1;
    }
    if(changed)upgraded=1;
    total++;
    note(cmd,message);
    if(!(total%INTERVAL)) store_checkpoint(&checkpoints[total/INTERVAL-1]);
    return 1;
}
int recall(int turn){
    if(in_memory)return 0;
    if(turn<0 || turn>total) return 0;
    if(turn==total){cursor=turn;return 1;}
    int base=turn/INTERVAL;
    unsigned i=0;
    /* Forward scans use the last reconstructed turn, restoring a checkpoint
       for non-adjacent seeks. The present is always held separately. */
    if(cursor<total&&turn==cursor+1)i=turns[cursor].end;
    else if(base){
        Checkpoint *c=&checkpoints[base-1];
        past=live;
        for(int j=0;j<2048;j++) past.state[j]=c->state[j];
        past.minute=c->minute;past.next_sequence=c->sequence;
        past.kasandra=c->kas;past.observer=c->obs;
        i=turns[base*INTERVAL].end;
    }else wh_clone_layout(&past,&live);
    for(;i<turns[turn].end;i++)
        if(wh_apply(&past,&logbook.event[i])) {cursor=total;return 0;}
    cursor=turn;return 1;
}
static int target(const wh_world *w){
    unsigned f=FLAGS(w);
    if(f&HOME) return -1;
    if(f&(RETURNING|CLOSED)) return 0;
    if(!(f&FLOOD)) return 1;
    if(!(f&TAG)) return 0;
    if(!(f&CLEARED)) return 10;
    if(!(f&FUSE)) return 9;
    if(!(f&SIGNAL)) return 3;
    if(!(f&LIFT)) return 15;
    if(!(f&RECORD)) return 5;
    if(!(f&LENS)) return 13;
    if(!(f&EYE)) return 6;
    return 7;
}
const char *goal(void){
    const wh_world *w=current();
    unsigned f=FLAGS(w);
    if(f&CLOSED) return "Let an hour pass.";
    if(w->kasandra.room>=512){
        int d=(w->kasandra.room-512)/96;
        if(night_solved(w,d))return "The letter is in the book. The mail lift goes straight home.";
        if(held(w,3*d)&&held(w,3*d+1)&&held(w,3*d+2))return "Return to Dispatch. Dial the hole counts in the order on the slip.";
        return "There is one punched ticket on each of the three floors.";
    }
    switch(target(w)){
    case 0: return (f&RETURNING)?"Bring the shutter release home.":"Read the collar under the flooded bench.";
    case 1:return "Follow the single band. Shut the line heating her bed.";
    case 3:return "Listen at the door. Knock the signal for wait.";
    case 5:return "Open the drawer with her serial number.";
    case 6:return "Fit the lens into the projector.";
    case 7:return (f&MIRROR)?"Let Kas decide what to do with the exit.":"Read a switch on the final door.";
    case 9:return "Find a porcelain fuse for the lift.";
    case 10:return "Open the drain that matches the pipe tag.";
    case 13:return "Find the cracked inspection lens.";
    case 15:return "Put the fuse in the empty socket.";
    default:
        if(f&ROOF)return w->kasandra.room==0?"The roof is finished. Stay for the rain or keep walking.":"The rain machine is back at her bench.";
        if(plate_count(w)==48)return w->kasandra.room==0?"Turn the crank above the bench.":"All 48 plates are yours. Take the rain home.";
        return "Find three copper plates in each of the 16 districts.";
    }
}
int readout(int what,int id){
    const wh_world *w=current();
    const wh_room_state *s=&w->state[w->kasandra.room];
    switch(what){
    case 0:return w->kasandra.room;
    case 1:return s->view;
    case 2:return FLAGS(w);
    case 3:return w->minute;
    case 4:return cursor;
    case 5:return total;
    case 6:return turns[cursor].end;
    case 7:return target(w);
    case 8:return w->kasandra.trust;
    case 9:return w->kasandra.autonomy;
    case 10:return w->observer.intrusion;
    case 11:return plate_count(w);
    case 12:return w->state[7].object_bits;
    case 13:return stage_of(work(w));
    case 14:return w->state[AWAY_CLOCK].object_bits;
    case 15:return !!(FLAGS(w)&BELL_ANSWER);
    case 16:return work(w);
    case 17:return w->state[SURVEY_CLOCK].object_bits;
    /* Journal room left and capacity refusals, so the page can name a full journal. */
    case 18:return (int)(WH_HISTORY_CAP-logbook.count);
    case 19:return logbook.rejected>0x7fffffffu?0x7fffffff:(int)logbook.rejected;
    }
    switch(what){
    case 51:return beat(w);
    case 52:return (sheet(w)>>4)&3u;
    case 53:return rhythm(w);
    case 54:return minutes_alone(w);
    case 55:return (sheet(w)>>9)&3u;
    case 56:return bench_scene(w);
    }
    if(what>=430&&what<470)return yr_read(w,what,id);
    if(what>=360&&what<=429)return il_read(w,what,id);
    if(what>=340&&what<=354)return hk_read(w,what,id);
    if(what>=280&&what<=335)return round_read(w,what,id);
    if(what>=244&&what<=247&&round_visible(w))
        return (unsigned)id<2048?fabric(w,what==244?310:what==245?312:what==246?311:316,id):-1;
    if(what>=230&&what<=272)return hydro_read(w,what,id);
    if(what>=201&&what<=227)return tin_read(w,what,id);
    if(what>=180&&what<=200)return mind_read(w,what,id);
    if(what==170&&id==w->kasandra.room&&self(w,NDEC)&&
       (in_memory||(self(w,HOURS_SCENE)&&self(w,HOURS_SCENE)==diary[self(w,NDEC)-1].v[29]))){
        static const int pose[]={1,2,5,3,5,4,2,5,5,3,2};
        return pose[diary[self(w,NDEC)-1].v[4]];
    }
    if(what>=120&&what<=175)return hours_read(w,what,id);
    if(what>=112&&what<=114)return compact_read(w,what,id);
    if(what>=90&&what<=111){
        int out=layer_read(w,what,id);
        if(life_on(w)&&id>=0&&id<512){
            if(what==90&&hours_read(w,175,id)&&lamp_at(w)!=id&&(w->state[id].damage&3)!=2)return 0;
            if(what==92&&!out&&damp(w,id)>=2&&shift_at(w,id)==2)return 1;
        }
        return out;
    }
    if(what>=81 && what<=87)return table_read(w,what,id);
    if(what>=67 && what<=80)return ferry_read(w,what,id);
    if(what>=57 && what<=66)return address_read(w,what);
    if(what>=40)return night_read(w,what,id);
    if(what>=20 && what<30 && id>=0 && id<=total){
        const Turn *t=turns+id;
        switch(what){
        case 20:return t->cmd;
        case 21:return t->room;
        case 25:return id?turns[id-1].room:t->room;
        case 26:return (int)(t->end-(id?turns[id-1].end:0));
        case 27:
            for(unsigned j=id?turns[id-1].end:0;j<t->end;j++){
                int a=logbook.event[j].room;
                if(a>=0&&a<512&&a!=t->room&&logbook.event[j].field!=WH_F_OBJECT_BITS)return a;
            }
            return -1;
        case 22:return logbook.event[t->end-1].minute;
        case 23:return t->end;
        /* The history reader needs to know what happened, independently of
         * the words used to describe it. Newly set bits in the current room. */
        case 24:{
            unsigned added=0;
            for(unsigned j=id?turns[id-1].end:0;j<t->end;j++){
                const wh_event *e=logbook.event+j;
                if(e->field==WH_F_OBJECT_BITS && (e->room==t->room || (t->cmd>=675&&t->cmd<=678&&e->room>=512)))
                    added|=(unsigned)e->after&~(unsigned)e->before;
            }
            return (int)added;
        }
        }
    }
    if(id>=0 && id<2048){
        s=&w->state[id];
        switch(what){
        case 30:return s->memory-1;
        case 31:return s->object_bits;
        case 32:return s->water;
        case 33:return s->temperature;
        case 34:return s->power;
        case 35:return s->epoch;
        case 36:return plate_at(id);
        }
    }
    return -1;
}
/* Derived timeline. Index positions are local to a single absence.
 * Kinds 1..5 are construction milestones, 6 a walk, 7 a shutter opening,
 * 8 the strip under the door and 9 the quiet answer. */
int away_event(int turn,int index,int what){
    if(turn<1 || turn>cursor || index<0 || turns[turn].cmd<=AWAY_BASE||turns[turn].cmd>AWAY_BASE+AWAY_MAX)return -1;
    int room=turns[turn-1].room;
    for(unsigned i=turns[turn-1].end;i<turns[turn].end;i++){
        const wh_event *e=logbook.event+i;
        int kind=0;
        if(e->field==WH_F_KAS_ROOM){room=e->after;kind=6;}
        else if(e->field==WH_F_OBJECT_BITS && e->room==WIRE_CLOCK &&
                stage_of(e->after)>stage_of(e->before))kind=stage_of(e->after);
        else if(e->field==WH_F_OBJECT_BITS && e->room==SIX_STORE &&
                (e->before&15)!=(e->after&15))kind=(e->after&15)==3?8:9;
        else if(e->field==WH_F_OBJECT_BITS && e->room==0 &&
                (e->before&CLOSED) && (e->after&HOME))kind=7;
        if(kind && index--==0)return what==0?kind:what==1?(int)e->minute:room;
    }
    return -1;
}
/* Fixed little-endian command tape. v7 adds The Night Ferry. v6 adds the Second Address. v5 adds commands for the chair. v4 adds the night commands and hashes
 * the expanded world. v2 and v3 replays are checked against the old 512 rooms. docs/MASTER-ARCHITECTURE.md lists v8 through v17. */
static uint32_t crc(const uint8_t *p,int n){
    uint32_t v=UINT32_MAX;
    while(n--){ v^=*p++; for(int j=0;j<8;j++) v=(v>>1)^(0xedb88320u & (0u-(v&1))); }
    return ~v;
}
static void put(uint8_t *p,uint32_t v){for(int i=0;i<4;i++)p[i]=(uint8_t)(v>>(i*8));}
static uint32_t get(const uint8_t *p){uint32_t v=0;for(int i=0;i<4;i++)v|=(uint32_t)p[i]<<(8*i);return v;}
uint8_t *savebuf(void){return bytes;}
static int pack(uint8_t *p){
    put(p,ya(&live,Y_START)?0x11394857:self(&live,IL_START)?0x10394857:upgraded?0x0f394857:self(&live,NR_START)?0x0e394857:hydro_on(&live)?0x0d394857:tin_on()?0x0c394857:mind_on()?0x0b394857:life_on(&live)?0x0a394857:(gear(&live)&DEEP_MARK)?0x09394857:sitting(&live)?0x08394857:voyage(&live)?0x07394857:adr(&live)?0x06394857:beat(&live)?0x05394857:0x04394857);put(p+4,(unsigned)total|((upgraded||self(&live,IL_START)||ya(&live,Y_START))?(unsigned)old_prefix<<16:0u));put(p+8,wh_state_hash(&live));
    for(int i=1;i<=total;i++){int k=10+2*i;p[k]=turns[i].cmd&255;p[k+1]=turns[i].cmd>>8;}
    int n=12+total*2;put(p+n,crc(p,n));return n+4;
}
int encode(void){return pack(bytes);}
static int run(const uint8_t *p){
    if(!new_game()) return 0;
    unsigned count=get(p+4)&65535u;
    old_prefix=(int)(get(p)>=0x0f394857?get(p+4)>>16:count);
    for(unsigned i=0;i<count;i++){
        prior_rules=(int)i<old_prefix;
        int cmd=p[12+2*i]+256*p[13+2*i];
        if(cmd>=YEARS&&cmd<YEARS_LIMIT&&(get(p)!=0x11394857||prior_rules))return 0;
        if(cmd>=INNER&&cmd<INNER_LIMIT&&(get(p)<0x10394857||prior_rules))return 0;
        if(prior_rules&&cmd>=HOUSE&&cmd<HOUSE_LIMIT)return 0;
        if(get(p)<0x0e394857&&((cmd>=ROUNDS&&cmd<LIMIT)||cmd>=PIN_SITE))return 0;
        if(get(p)<0x0d394857&&((cmd>=WATERSHED&&cmd<LIMIT)||cmd>=TEST_HEAD))return 0;
        if(get(p)<0x0c394857 && cmd>=761 && cmd<LIMIT)return 0;
        if(get(p)<0x0b394857 && cmd>=OWN_LIFE && cmd<LIMIT)return 0;
        if(get(p)<0x0a394857 && cmd>=HOURS && cmd<LIMIT)return 0;
        if(get(p)<0x09394857 && cmd>=SECTION && cmd<LIMIT)return 0;
        if(get(p)<0x08394857 && cmd>=INVITE && cmd<LIMIT)return 0;
        if(get(p)<0x07394857 && cmd>=NIGHT_FERRY && cmd<LIMIT)return 0;
        if(get(p)<0x06394857 && cmd>=SAUCER && cmd<LIMIT)return 0;
        if(get(p)<0x05394857 && cmd>=CHAIR && cmd<LIMIT)return 0;
        if(get(p)<0x04394857 && cmd>=544 &&
           !(get(p)==0x03394857&&cmd>AWAY_BASE&&cmd<=AWAY_BASE+AWAY_MAX))return 0;
        if(play(cmd)!=1)return 0;
    }
    prior_rules=0;
    if(get(p)==0x11394857&&!ya(&live,Y_START))return 0;
    if(get(p)==0x10394857&&!self(&live,IL_START))return 0;
    if(get(p)==0x0f394857&&!upgraded)return 0;
    return (get(p)>=0x04394857?digest():wh_legacy_hash(&live))==get(p+8);
}
int decode(int n){
    if(in_memory)return 0;
    if(n<16||n>SAVE_CAP||(get(bytes)!=0x02394857&&get(bytes)!=0x03394857&&get(bytes)!=0x04394857&&get(bytes)!=0x05394857&&get(bytes)!=0x06394857&&get(bytes)!=0x07394857&&get(bytes)!=0x08394857&&get(bytes)!=0x09394857&&get(bytes)!=0x0a394857&&get(bytes)!=0x0b394857&&get(bytes)!=0x0c394857&&get(bytes)!=0x0d394857&&get(bytes)!=0x0e394857&&get(bytes)!=0x0f394857&&get(bytes)!=0x10394857&&get(bytes)!=0x11394857)||
       (get(bytes+4)&65535u)>TURN_CAP||
       (get(bytes+4)>>16)>(get(bytes)>=0x0f394857?(get(bytes+4)&65535u):0u)||
       (get(bytes+4)&65535u)*2+16!=(unsigned)n || crc(bytes,n-4)!=get(bytes+n-4))return 0;
    int pos=cursor;pack(backup);
    if(run(bytes))return 1;
    if(!run(backup)||!recall(pos))return -1;
    return 0;
}
