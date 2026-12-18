/* Two edge cases in the orchard tested through actual commands and portable
 * saves. Each pre-upgrade regression extends a real prefix with the last
 * command and final state hash observed in the original 0.16 player.
 * chapters() checks every row of the Chapter gates table in
 * docs/MASTER-ARCHITECTURE.md against allowed() and the export header. */
#include "game.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define R(k) readout((k),0)
#define HERE(k) readout((k),R(0))
#define CHECK(test) do { if(!(test)){fprintf(stderr,"Late gate %d (turn %d, room %d, minute %d) failed: %s\n",__LINE__,R(4),R(0),R(3),#test);exit(1);} } while(0)
static uint8_t source[SAVE_CAP];
static void go(int cmd){
    if(!allowed(cmd))fprintf(stderr,"Rejected %d\n",cmd);
    CHECK(allowed(cmd)&&play(cmd)==1);
}
static void denied(int cmd){
    uint32_t hash=digest();int turn=R(4),last=R(5);
    CHECK(!allowed(cmd)&&!play(cmd)&&digest()==hash&&R(4)==turn&&R(5)==last);
}
static void replay(void){
    int size=encode(),turn=R(4);uint32_t hash=digest();
    CHECK(size==16+2*turn);
    memcpy(source,savebuf(),size);
    CHECK(decode(size)==1&&digest()==hash&&R(4)==turn);
    CHECK(encode()==size&&!memcmp(source,savebuf(),size));
}
static void put32(uint8_t *p,uint32_t x){
    for(int j=0;j<4;j++)p[j]=(uint8_t)(x>>(8*j));
}
static void legacy(int cmd,uint32_t expected){
    int n=encode()+2;
    uint8_t *p=savebuf();p[3]=10;
    put32(p+4,R(4)+1);put32(p+8,expected);
    p[n-6]=(uint8_t)cmd;p[n-5]=(uint8_t)(cmd>>8);
    uint32_t crc=UINT32_MAX;
    for(int i=0;i<n-4;i++){
        crc^=p[i];
        for(int j=0;j<8;j++)crc=(crc>>1)^(0xedb88320u&(0u-(crc&1)));
    }
    put32(p+n-4,~crc);
    CHECK(decode(n)==1&&digest()==expected);
    replay();
}
static void load_home(void){
    FILE *f=fopen("extras/panel-bank/Two-Keys.whs","rb");CHECK(f);
    int n=(int)fread(savebuf(),1,SAVE_CAP,f);CHECK(!fclose(f)&&decode(n)==1);
    denied(722);denied(727);denied(752);denied(761);denied(WATERSHED);denied(ROUNDS);
}
static void start(void){
    load_home();go(712);denied(723);denied(726);denied(727);denied(761);denied(ROUNDS);
    go(2);go(4);go(140);denied(723);go(722);denied(722);go(723);denied(723);
    denied(724);denied(725);go(717);denied(717);denied(724);
    go(715);go(724);denied(724);go(734);
}
static void boundary(void){
    start();
    for(int i=0;i<7;i++)go(714);
    while(R(3)%30!=29)go(721);
    CHECK(R(3)==4379&&HERE(134)==11&&allowed(725));
}
static void harvest(void){
    for(int i=0;i<24&&!allowed(726);i++)go(allowed(725)?725:715);
    go(726);denied(726);denied(727);CHECK(HERE(137));
}
static void fruit(void){
    start();harvest();go(728);denied(728);harvest();
    CHECK(R(149)==2&&R(142)==2);
    go(4);go(2);go(0);
    if(R(150)==2)go(742);
    if(R(150)==3)go(AWAY_BASE+R(159));
    if(!R(150))go(740);
    CHECK(R(150)==1&&R(152));go(727);
    CHECK(R(150)==2&&R(142)==1&&R(149)==2);
}
static void phase_change(void){
    boundary();go(721);int expected=HERE(134);CHECK(expected==12);
    boundary();int before=R(4);go(725);
    CHECK(HERE(134)==expected&&HERE(136));denied(725);
    replay();CHECK(savebuf()[3]==15);
    CHECK(recall(before)&&HERE(134)==11);denied(725);
    CHECK(recall(R(5))&&HERE(134)==expected);
    boundary();legacy(725,0xb5f7ef91u);CHECK(HERE(134)==11&&HERE(136));
}
static void one_per_visit(void){
    fruit();denied(727);replay();denied(727);
    go(742);CHECK(R(160)==4);denied(727);
    go(AWAY_BASE+R(159));go(740);CHECK(R(150)==1);go(741);
    go(727);CHECK(!R(142)&&R(149)==2);denied(727);go(742);CHECK(R(160)==4);
    replay();
}
static void old_then_new(void){
    fruit();legacy(727,0x11e32fc2u);CHECK(!R(142)&&R(149)==2);
    int old=R(4);uint32_t past=digest();
    go(2);go(4);go(140);go(728);
    CHECK(R(3)==7919&&HERE(134)==10);go(725);
    CHECK(HERE(134)==11&&HERE(136));replay();CHECK(savebuf()[3]==15);
    CHECK(recall(old)&&digest()==past);denied(727);
    CHECK(recall(R(5))&&HERE(134)==11);
}
/* Reconstruct both inventories from the action log of a simultaneous
 * orchard, correspondence and visit run. Verify every historical frame. */
static void month(void){
    load_home();go(712);go(752);go(761);denied(766);denied(767);denied(786);
    go(AWAY_BASE+AWAY_MAX);int count=R(181);
    CHECK(count==744);
    int trees=0,picked=0,given=0,sent=0,delivered=0,last_visit=-1;
    uint32_t final=digest();
    for(int j=0;j<count;j++){
        CHECK(memory_begin(j));
        int job=episode(j,4),result=episode(j,17);
        if(job==5&&result==5)++trees;
        if(job==5&&result==3)++picked;
        if(job==4&&result==1){
            CHECK(R(152)&&!R(0)&&R(156)>last_visit&&picked>given);
            ++given;last_visit=R(156);
        }
        sent+=job==10;delivered+=!!(episode(j,78)&16);
        CHECK(R(143)==trees&&R(149)==picked&&R(194)==given&&R(142)==picked-given);
        CHECK(R(207)==sent&&R(206)==delivered&&sent-delivered==(R(203)==2));
        CHECK(!allowed(727)&&!allowed(725)&&!allowed(761));
        memory_end();
    }
    CHECK(digest()==final&&trees>0&&given>0&&delivered>=16);
    CHECK(R(205)==65535&&allowed(786));denied(766);denied(767);
    replay();
    printf("744 hours with the mouse. %d trees, %d harvested, %d shared, %d in reserve, %d replies delivered.\n",
        trees,picked,given,picked-given,delivered);
}
/* The Chapter gates table in docs/MASTER-ARCHITECTURE.md, one row at a time.
 * Each check plays real commands from a new game or a sample save. A row
 * fails if its gate moves or if the table stops naming the gate, the
 * opening command and the header that command selects. */
_Static_assert(TURN_CAP==20000&&SAVE_CAP==40016,"Chapter gates: 20,000 turns");
_Static_assert(WH_HISTORY_CAP==1048576u,"Chapter gates: 1,048,576 events");
static void load(const char *name){
    FILE *f=fopen(name,"rb");CHECK(f);
    int n=(int)fread(savebuf(),1,SAVE_CAP,f);CHECK(!fclose(f)&&decode(n)==1);
}
static int header(void){CHECK(encode()==16+2*R(4));return savebuf()[3];}
static int open_door(int a,int b,int mask){
    if(a>b){int t=a;a=b;b=t;}
    if(b>=16&&!(mask&HOME))return 0;
    if(a==11&&b==15)return !!(mask&LIFT);
    if(a==6&&b==14)return !!(mask&EYE);
    return 1;
}
/* The shortest walk on open doors. Every step is an ordinary command. */
static void walk(int dest){
    static int queue[WH_MAX_ROOMS],prev[WH_MAX_ROOMS];
    const wh_world *w=current();
    int start=R(0),mask=R(2),count=1;
    for(int i=0;i<w->room_count;i++)prev[i]=-1;
    queue[0]=start;prev[start]=start;
    for(int j=0;j<count&&prev[dest]<0;j++)for(int i=0;i<w->edge_count;i++){
        const wh_edge *e=w->edge+i;
        int a=e->from,b=e->to;
        if(a!=queue[j]||prev[b]!=-1||!e->open||e->kind>WH_EDGE_LIFT||!open_door(a,b,mask))continue;
        if(b==0&&dest!=0&&(mask&RETURNING)&&!(mask&HOME))continue;
        prev[b]=a;queue[count++]=b;
    }
    CHECK(prev[dest]>=0);count=0;
    for(int j=dest;j!=start;j=prev[j])queue[count++]=j;
    while(count){int d=queue[--count];go(WALK_TO(d));CHECK(R(0)==d);}
}
/* Play a sample's own commands from a new game, up to its first cmd. */
static void before(const char *name,int cmd){
    static int tape[TURN_CAP];
    load(name);
    int n=R(5),k=0;
    for(int t=1;t<=n;t++)tape[t-1]=readout(20,t);
    CHECK(new_game());
    while(k<n&&tape[k]!=cmd)go(tape[k++]);
    CHECK(k<n);
}
/* The table row must name the gate, the opening command and the header. */
static void row(const char *name,const char *gate,int cmd,int version){
    static char doc[1<<18];
    static const char *section,*next;
    if(!section){
        FILE *f=fopen("docs/MASTER-ARCHITECTURE.md","rb");CHECK(f);
        size_t size=fread(doc,1,sizeof doc-1,f);CHECK(!fclose(f)&&size>0&&size<sizeof doc-1);
        section=strstr(doc,"\n## Chapter gates\n");CHECK(section);
        next=strstr(section+1,"\n## ");CHECK(next);
    }
    char key[64],line[2048],text[3][64];
    snprintf(key,sizeof key,"\n| %s |",name);
    const char *at=strstr(section,key);
    if(!at||at>next)fprintf(stderr,"No Chapter gates row for %s\n",name);
    CHECK(at&&at<next);
    const char *end=strchr(at+1,'\n');
    CHECK(end&&end-at<(long)sizeof line);
    memcpy(line,at+1,(size_t)(end-at-1));line[end-at-1]=0;
    snprintf(text[0],sizeof text[0],"%s",gate);
    snprintf(text[1],sizeof text[1],"%d",cmd);
    snprintf(text[2],sizeof text[2],"v%d",version);
    for(int i=0;i<3;i++){
        if(!strstr(line,text[i]))fprintf(stderr,"Chapter gates row %s should name %s\n",name,text[i]);
        CHECK(strstr(line,text[i]));
    }
}
static void chapters(void){
    /* The Deep End. Its cameras and windows need no HOME. The bath does. */
    row("The Deep End","layer_allowed()",SECTION,9);
    CHECK(new_game()&&!(R(2)&HOME)&&allowed(WINDOW_LENS)&&allowed(666)&&header()==4);
    go(SECTION);CHECK(header()==9);
    walk(4);go(699);denied(700);denied(707);go(669);walk(2);denied(709);denied(WINDOW_LENS);
    /* 20,000 turns. Then nothing is accepted, not even time away. */
    while(R(5)<TURN_CAP)go(SECTION+R(5)%4);
    CHECK(!allowed(SECTION+R(5)%4)&&!allowed(AWAY_BASE+1)&&!allowed(WAIT));
    /* Night Bell. Time away from the first turn, except at her 02:14 question. */
    row("Night Bell","night_question()",AWAY_BASE+1,4);
    CHECK(new_game()&&R(18)+R(6)==(int)WH_HISTORY_CAP&&R(198)==32768);denied(16);
    CHECK(allowed(AWAY_BASE+1)&&allowed(AWAY_BASE+AWAY_MAX)&&!allowed(AWAY_BASE+AWAY_MAX+1));
    go(REST);denied(AWAY_BASE+1);go(WAIT);go(WAIT);
    go(AWAY_BASE+479);go(KNOCK+2);CHECK(R(16)==479&&!R(15));
    go(AWAY_BASE+1);go(KNOCK+2);CHECK(R(16)==480&&R(15)&&header()==4);
    CHECK(recall(R(4)-1)&&!allowed(AWAY_BASE+1)&&!allowed(WAIT)&&recall(R(5)));
    /* The first shutter. Everything waits on GIVE or WATCH, then on HOME. */
    walk(1);go(VALVE+3);walk(0);go(USE);walk(10);go(DRAIN+2);
    walk(9);go(USE);walk(3);go(KNOCK+2);walk(15);go(USE);
    walk(13);go(USE);walk(5);go(USE);walk(6);go(USE);
    walk(7);go(INSPECT);go(RETURN);walk(0);
    static const int later[]={AWAY_BASE+1,16,TAKE_TICKET,CHAIR,SAUCER,NIGHT_FERRY,INVITE,SECTION,
        HOURS,OWN_LIFE,761,WATERSHED,ROUNDS,HOUSE,INNER,YEARS};
    const int n=(int)(sizeof later/sizeof *later);
    for(int i=0;i<n;i++)denied(later[i]);
    go(GIVE);CHECK(allowed(AWAY_BASE+1)&&allowed(WAIT));
    for(int i=1;i<n;i++)denied(later[i]);
    while(!(R(2)&HOME))go(WAIT);
    CHECK(!R(0)&&!(R(2)&CLOSED)&&header()==4);
    static const int unready[]={SAUCER,NIGHT_FERRY,INVITE,OWN_LIFE,761,WATERSHED,ROUNDS,INNER,YEARS};
    for(unsigned i=0;i<sizeof unready/sizeof *unready;i++)denied(unready[i]);
    CHECK(allowed(16)&&allowed(CHAIR)&&allowed(SECTION)&&allowed(HOURS)&&allowed(HOUSE));
    /* Night Post. HOME opens the streets. An underground ticket keeps v4. */
    row("Night Post","night_allowed()",TAKE_TICKET,4);
    walk(readout(42,0));go(TAKE_TICKET);denied(TAKE_TICKET);CHECK(header()==4);
    denied(HOURS);denied(SECTION);
    /* A ticket from the street desk is a Deep End action. */
    walk(readout(112,1));go(675);CHECK(header()==9);
    /* Six Minutes. HOME at the Warm Wall. */
    row("Six Minutes","six_allowed()",CHAIR,5);
    load("extras/panel-bank/After-the-shutter.whs");CHECK((R(2)&HOME)&&header()==4&&allowed(CHAIR));
    walk(8);denied(CHAIR);walk(0);go(CHAIR);CHECK(header()==5);denied(SAUCER);
    /* The Second Address. Six Minutes finished, beat 12. */
    row("The Second Address","address_allowed()",SAUCER,6);
    before("extras/panel-bank/Second-Address.whs",TWO_CUPS);
    CHECK(R(51)==11&&header()==5);denied(SAUCER);go(TWO_CUPS);
    CHECK(R(51)==12&&allowed(SAUCER));walk(8);denied(SAUCER);walk(0);
    go(SAUCER);CHECK(header()==6);
    /* The Night Ferry. The letter read, address stage 12 or more. */
    row("The Night Ferry","ferry_allowed()",NIGHT_FERRY,7);
    before("extras/panel-bank/Two-Keys.whs",OPEN_NOTE);
    CHECK(R(57)==11&&header()==6);denied(NIGHT_FERRY);
    before("extras/panel-bank/One-Key.whs",OPEN_NOTE);
    CHECK(R(57)==10&&header()==6);denied(NIGHT_FERRY);go(OPEN_NOTE);
    CHECK(R(57)==12&&allowed(NIGHT_FERRY));walk(8);denied(NIGHT_FERRY);walk(0);
    go(NIGHT_FERRY);CHECK(header()==7);
    /* The Fourth Place. Voyage 11 or more at the Warm Wall, or aboard from voyage 12. */
    row("The Fourth Place","table_allowed()",INVITE,8);
    before("extras/panel-bank/Supper.whs",FINISH_FERRY);
    CHECK(R(67)<11&&header()==7);denied(INVITE);go(FINISH_FERRY);
    CHECK(R(67)==11&&!R(0)&&allowed(INVITE));walk(8);denied(INVITE);walk(0);
    go(INVITE);CHECK(header()==8);
    load("extras/panel-bank/Pilot.whs");CHECK(R(67)==12&&R(0)&&R(0)==R(78)&&allowed(INVITE));
    /* With HOME the fourth window opens the bath. */
    load("extras/panel-bank/The-Deep-End.whs");CHECK(R(0)==4&&(R(2)&HOME)&&header()==9);
    denied(700);go(699);go(700);
    /* The Hours Between. HOME, off the night decks. */
    row("The Hours Between","hours_allowed()",HOURS,10);
    load("extras/panel-bank/Night-Shift.whs");CHECK(R(0)>=512&&(R(2)&HOME));denied(HOURS);
    load("extras/panel-bank/After-the-shutter.whs");denied(OWN_LIFE);denied(WATERSHED);
    go(HOURS);CHECK(header()==10);
    /* A Life of Her Own. Hours, and free hours: no repair job waiting. */
    row("A Life of Her Own","mind_allowed()",OWN_LIFE,11);
    load("extras/panel-bank/Salt-Orchard.whs");CHECK(R(0)==140&&header()==10);
    denied(761);walk(896);denied(OWN_LIFE);walk(140);
    go(730);denied(OWN_LIFE);go(731);go(OWN_LIFE);CHECK(header()==11);
    /* The Tin Mouse. Her own time running, not paused. */
    row("The Tin Mouse","tin_allowed()",761,12);
    go(753);denied(761);go(753);go(761);CHECK(header()==12);
    /* The Watershed. Hours alone, in any room. */
    row("The Watershed","hydro_allowed()",WATERSHED,13);
    load("extras/panel-bank/Salt-Orchard.whs");denied(ROUNDS);
    walk(896);CHECK(R(0)>=512);go(WATERSHED);CHECK(header()==13);
    /* The Night Rounds. The Watershed, not aboard, no repair job. */
    row("The Night Rounds","round_allowed()",ROUNDS,14);
    load("extras/panel-bank/The-Watershed.whs");CHECK(!R(0)&&header()==13);denied(INNER);denied(YEARS);
    go(730);denied(ROUNDS);go(731);go(ROUNDS);CHECK(header()==14&&R(334)==24576);
    load("extras/panel-bank/Pilot.whs");go(HOURS);go(WATERSHED);
    CHECK(R(0)==R(78));denied(ROUNDS);walk(16+31*7);go(ROUNDS);CHECK(header()==14);
    /* The House Key. HOME at the Warm Wall. Hours are not needed. */
    row("The House Key","hk_allowed()",HOUSE,15);
    load("extras/panel-bank/After-the-shutter.whs");walk(8);denied(HOUSE);
    walk(0);go(HOUSE);CHECK(header()==15);
    /* The Inner Life. Rounds on duty and free. */
    row("The Inner Life","il_allowed()",INNER,16);
    load("extras/panel-bank/The-Night-Rounds.whs");CHECK(header()==14&&R(282));
    go(807);CHECK(!R(282));denied(INNER);go(807);go(730);denied(INNER);go(731);
    denied(YEARS);go(INNER);CHECK(header()==16);
    /* The Long Years. Her decision, or a full first book. Rounds may be off duty. */
    row("The Long Years","yr_allowed()",YEARS,17);
    load("extras/panel-bank/The-Inner-Life.whs");CHECK(!R(372));denied(YEARS);
    load("extras/panel-bank/The-Other-Chair.whs");CHECK(R(372)&&R(282));
    go(807);CHECK(!R(282));go(YEARS);CHECK(header()==17);denied(INNER);
    /* 5,844 watches. The walks stop. Earned cards can still be marked. */
    load("extras/panel-bank/Four-Years.whs");CHECK(R(431)==5844&&R(433)==16&&header()==17);
    for(int c=892;c<YMARK;c++)denied(c);
    denied(807);denied(814);denied(PIN_SITE);denied(PIN_SITE+R(0));
    int mask=R(434),q=0;
    while(q<16&&(mask>>q&1))q++;
    CHECK(q<16);go(YMARK+q);CHECK(R(434)==(mask|1<<q));
}
int main(void){
    CHECK(new_game());phase_change();one_per_visit();old_then_new();month();chapters();
    puts("Late gates passed. One pear per visit, pollination on a growth tick, two legacy v10 endings, a mixed v10/v15 journal and all 15 chapter gates.");
    return 0;
}
