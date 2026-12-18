/* Night shift playthrough. The solver uses the visible stamps and order
 * slip, never the engine's list of answers. Start with the previous
 * release's shelter save, then walk the actual physical graph. */
#include "game.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define CHECK(x) do { if (!(x)) { \
    fprintf(stderr,"Shift check %d, room %d, turn %d: %s\n", \
            __LINE__,readout(0,0),readout(4,0),#x); exit(1); \
} } while (0)

enum { ROOM, CAMERA, FLAGS_NOW, MINUTE, CURSOR, TOTAL, EVENTS,
       LETTERS=40, HELD, SITE, ORDER, PROGRESS, SOLVED, SIGN, RING, LAST, STAMP, TICKETS };
static int get(int key) { return readout(key,0); }
static uint8_t tape[SAVE_CAP];
static uint32_t hashes[TURN_CAP+1];
static int first_turn, partial_turn, fourth_turn, bell_turn, fourth_district;
static int head[WH_MAX_ROOMS], next[WH_MAX_EDGES];

static void reject(int cmd)
{
    int t=get(TOTAL), pos=get(CURSOR);
    uint32_t hash=digest();
    CHECK(!allowed(cmd) && play(cmd)==0);
    CHECK(get(TOTAL)==t && get(CURSOR)==pos && digest()==hash);
}

static void step(int cmd)
{
    int before=get(MINUTE), t=get(TOTAL)+1;
    CHECK(t<=TURN_CAP && allowed(cmd) && play(cmd)==1);
    CHECK(t==get(CURSOR) && t==get(TOTAL));
    CHECK(readout(20,t)==cmd && readout(21,t)==get(ROOM));
    CHECK(get(MINUTE)>before && readout(22,t)==get(MINUTE));
    if (cmd>=NIGHT_STEP) {
        CHECK(get(ROOM)==512+cmd-NIGHT_STEP && get(MINUTE)-before==7);
        CHECK(away_event(t,0,0)==-1);
    }
    if (cmd>=MAIL_HOME && cmd<LAST_LETTER) CHECK(get(MINUTE)-before==12);
    hashes[t]=digest();
}

static void see(int t)
{
    CHECK(t>=first_turn && recall(t)==1 && get(CURSOR)==t);
    CHECK(digest()==hashes[t] && get(ROOM)==readout(21,t));
    CHECK(get(MINUTE)==readout(22,t) && get(EVENTS)==readout(23,t));
}

/* Ignore non-traversable links such as pipes and sight lines. */
static void index_edges(void)
{
    const wh_world *w=current();
    for (int i=0;i<(int)WH_MAX_ROOMS;++i) head[i]=-1;
    for (int i=0;i<w->edge_count;++i) {
        const wh_edge *e=&w->edge[i];
        if (!e->open || e->kind>WH_EDGE_LIFT) continue;
        next[i]=head[e->from];
        head[e->from]=i;
    }
}

static void walk_to(int target)
{
    int queue[WH_MAX_ROOMS],previous[WH_MAX_ROOMS];
    int source=get(ROOM), length=1;
    CHECK(target>=0 && target<(int)WH_MAX_ROOMS);
    for (int i=0;i<(int)WH_MAX_ROOMS;++i) previous[i]=-1;
    previous[source]=source;
    queue[0]=source;
    for (int i=0;i<length && previous[target]<0;++i) {
        int here=queue[i];
        for (int j=head[here];j!=-1;j=next[j]) {
            int dest=current()->edge[j].to;
            if (previous[dest]!=-1) continue;
            previous[dest]=here;
            queue[length++]=dest;
        }
    }
    CHECK(previous[target]!=-1);
    length=0;
    for (int i=target;i!=source;i=previous[i]) queue[length++]=i;
    while (length) {
        int dest=queue[--length];
        step(WALK_TO(dest));
        CHECK(get(ROOM)==dest);
    }
}

static void old_save(void)
{
    CHECK(new_game());
    reject(WALK_TO(512)); reject(NIGHT_STEP+1536); reject(65535);
    for (int cmd=TAKE_TICKET;cmd< SECTION;++cmd) reject(cmd);
    FILE *fp=fopen("extras/panel-bank/After-the-shutter.whs","rb");
    CHECK(fp);
    size_t size=fread(savebuf(),1,SAVE_CAP,fp);
    CHECK(size>16 && feof(fp) && !ferror(fp) && fclose(fp)==0);
    CHECK(decode((int)size)==1 && (get(FLAGS_NOW)&HOME));
    CHECK(get(ROOM)==0 && get(LETTERS)==0 && get(TICKETS)==0);
    CHECK(get(SIGN)==0 && !get(LAST) && !get(RING) && !get(15));
    CHECK(readout(SITE,-1)==-1 && readout(SITE,48)==-1);
    CHECK(!readout(HELD,48) && !readout(STAMP,2048));
    first_turn=get(TOTAL); hashes[first_turn]=digest();
    index_edges();
}

static void collect(int area)
{
    int site=readout(SITE,area),count=get(TICKETS);
    CHECK(site>=512+32*area && site<512+32*(area+1) && !readout(HELD,area));
    walk_to(site);
    int stamp=readout(STAMP,site);
    CHECK(stamp>=1 && stamp<=3 && !readout(31,site));
    CHECK(plate_at(site)<0);
    reject(USE); reject(MAIL_HOME); reject(SEND); reject(VIEW+3);
    step(VIEW+1); step(VIEW+2); CHECK(get(CAMERA)==2);
    step(MARK);
    CHECK(readout(31,site)==CHALK);
    step(TAKE_TICKET); reject(TAKE_TICKET);
    CHECK(readout(31,site)==(CHALK|TICKET) && readout(HELD,area)==stamp);
    CHECK(get(TICKETS)==count+1);
    step(MARK); CHECK(readout(31,site)==TICKET);
}

static void deliver(int d,int count)
{
    int exchange=512+96*d;
    CHECK(!get(ROOM) && get(LETTERS)==count && !readout(SOLVED,d));
    reject(MAIL_LINE+d); reject(WALK_TO(exchange));
    walk_to(exchange);
    reject(SEND); reject(MAIL_HOME); reject(TAKE_TICKET);
    step(MARK);
    for (int k=0;k<3;++k) {
        collect(3*d+((d+k)%3));
        walk_to(exchange);
        if (k<2) reject(SEND);
    }
    int order=readout(ORDER,d),press[3],seen=0;
    for (int k=2;k>=0;--k,order/=10) {
        int deck=order%10;
        CHECK(deck>=1 && deck<=3);
        seen|=1<<deck;
        press[k]=SEND-1+readout(HELD,d*3+deck-1);
    }
    CHECK(seen==14 && order==0);
    /* Deliberately spoil a different position on each route. */
    int wrong=d%3;
    for (int k=0;k<wrong;++k) step(press[k]);
    CHECK(readout(PROGRESS,d)==wrong);
    step(SEND+(press[wrong]-SEND+1)%3);
    CHECK(readout(PROGRESS,d)==0 && readout(31,exchange)==CHALK);
    CHECK(!readout(SOLVED,d) && get(LETTERS)==count);
    for (int k=0;k<3;++k) {
        CHECK(readout(PROGRESS,d)==k);
        step(press[k]);
        if (k==1 && count==3) {
            /* A half-address must survive a trip away from this dial. */
            partial_turn=get(TOTAL); fourth_district=d;
            walk_to(exchange+32); reject(SEND); walk_to(exchange);
            CHECK(readout(PROGRESS,d)==2);
        }
    }
    CHECK(get(LETTERS)==count+1 && readout(SOLVED,d)==1 && !readout(PROGRESS,d));
    CHECK(readout(31,exchange)==(CHALK|DELIVERED));
    reject(SEND); reject(FIT_LOCK); reject(VISITOR); reject(LAST_LETTER);
    step(MAIL_HOME); CHECK(get(ROOM)==0);
    reject(MAIL_HOME);
    step(MAIL_LINE+d); CHECK(get(ROOM)==exchange);
    step(MARK); CHECK(readout(31,exchange)==DELIVERED);
    reject(SEND);
    step(MAIL_HOME);
    if (count<3) for (int k=0;k<3;++k) reject(FIT_LOCK+k);
    if (count<15) reject(LAST_LETTER);
}

static void lock_choices(void)
{
    CHECK(get(LETTERS)==4 && get(TICKETS)==12);
    fourth_turn=get(TOTAL);
    reject(VISITOR);
    step(FIT_LOCK); reject(FIT_LOCK);
    CHECK(get(SIGN)==1 && !get(RING));
    step(VISITOR); CHECK(get(RING)==2);
    step(VISITOR); CHECK(get(RING)==1);
    step(FIT_LOCK+1); CHECK(get(SIGN)==2 && !get(RING));
    step(VISITOR); CHECK(get(RING)==1);
    step(VISITOR); CHECK(get(RING)==2);
    step(FIT_LOCK+2); CHECK(get(SIGN)==3 && !get(RING));
    step(VISITOR); CHECK(get(RING)==2);
    step(VISITOR); CHECK(get(RING)==2);
    step(AWAY_BASE+480); CHECK(get(13)==5 && get(ROOM)==0);
    step(KNOCK+2); CHECK(get(15));
    step(FIT_LOCK); CHECK(get(SIGN)==1 && !get(RING));
    step(VISITOR); CHECK(get(RING)==1);
    bell_turn=get(TOTAL);
}

/* Force an illegal final command through the checksum so rejection has
 * to reconstruct the live run before restoring the historical cursor. */
static void semantic_damage(int n)
{
    uint8_t *p=savebuf();
    p[n-6]=p[n-5]=255;
    uint32_t crc=UINT32_MAX;
    for (int i=0;i<n-4;++i) {
        crc^=p[i];
        for (int bit=0;bit<8;++bit)
            crc=(crc&1)?(crc>>1)^UINT32_C(0xedb88320):crc>>1;
    }
    crc=~crc;
    for (int i=0;i<4;++i) p[n-4+i]=(uint8_t)(crc>>(8*i));
}

static void replay(void)
{
    int n=encode(),end=get(TOTAL);
    CHECK(end>1024 && n==16+2*end && n<=SAVE_CAP);
    memcpy(tape,savebuf(),(size_t)n);
    see(partial_turn);
    CHECK(readout(PROGRESS,fourth_district)==2 && get(LETTERS)==3 && !get(SIGN));
    reject(SEND); reject(WAIT);
    CHECK(encode()==n && !memcmp(savebuf(),tape,(size_t)n));
    semantic_damage(n); CHECK(!decode(n));
    CHECK(get(CURSOR)==partial_turn && digest()==hashes[partial_turn]);
    CHECK(encode()==n && !memcmp(savebuf(),tape,(size_t)n));
    see(end);
    CHECK(new_game());
    memcpy(savebuf(),tape,(size_t)n);
    CHECK(decode(n)==1 && get(TOTAL)==end);
    for (int t=end;t>=first_turn;--t) see(t);
    CHECK(!get(LETTERS) && !get(TICKETS) && !get(SIGN) && !get(LAST));
    see(fourth_turn); CHECK(get(LETTERS)==4 && !get(SIGN) && !get(15));
    see(bell_turn); CHECK(get(SIGN)==1 && get(15) && get(RING)==1);
    see(end);
    CHECK(get(LAST) && get(TICKETS)==48 && get(LETTERS)==16);
    CHECK(encode()==n && !memcmp(tape,savebuf(),(size_t)n));
}

int main(void)
{
    old_save();
    /* The order deliberately differs from the district numbers. */
    for (int i=0;i<16;++i) {
        deliver((5*i+11)%16,i);
        if (i==3) lock_choices();
    }
    CHECK(!get(LAST)); step(LAST_LETTER);
    CHECK(get(LAST)); reject(LAST_LETTER);
    step(FIT_LOCK+2); CHECK(get(LAST) && get(SIGN)==3 && !get(RING));
    step(VISITOR); CHECK(get(RING)==2);
    CHECK(!get(11) && !(get(FLAGS_NOW)&ROOF));
    replay();
    printf("Shift passed. 48 tickets, 16 letters, wrong counts, mail lifts, "
           "three signs, visitors, bell, epilogue, replay and imports. "
           "%d turns, %d events, digest %08lx.\n",get(TOTAL),get(EVENTS),(unsigned long)digest());
    return 0;
}
