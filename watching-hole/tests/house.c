/* Black-box House Key regression. Take physical paths, carry actual items,
 * use the post and the copper plates independently, then replay the result.
 * No writes to the live world or synthetic inventory grants. */
#include "game.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define R(k) readout((k),0)
#define CHECK(x) do {if(!(x)){fprintf(stderr, \
    "House key L%d, room %d, turn %d, phase %d: %s\n", \
    __LINE__,R(0),R(4),R(341),#x);exit(1);}}while(0)
enum {
    WAX=841,BLANK,FILE_TOOL,GLASS,DOWN_WAX,DOWN_BLANK,DOWN_FILE,DOWN_GLASS,
    WARM,PRESS,SOOT,TRACE,CUT,FIT,UP,DOWN,STREET_PICK=675,PUNCH=676,
    HK_WORD=1980
};
static const int shops[]={0,12,6,15};
static int head[WH_MAX_ROOMS],link[WH_MAX_EDGES];
static int first,open_turn,last_change[4],seen,trips,marked;
static int loc[4],phase;
static uint32_t hashes[TURN_CAP+1];
static unsigned transitions,blocked;
static void step(int cmd){
    int before=R(4);
    if(!allowed(cmd))fprintf(stderr,"Rejected %d\n",cmd);
    CHECK(allowed(cmd)&&play(cmd)==1&&R(4)==before+1&&R(5)==R(4));
    CHECK(readout(20,R(4))==cmd);
    hashes[R(4)]=digest();
    transitions++;
}
static void deny(int cmd){
    int cur=R(4),end=R(5),events=R(6);
    uint32_t hash=digest();
    CHECK(!allowed(cmd)&&play(cmd)==0);
    CHECK(cur==R(4)&&end==R(5)&&events==R(6)&&hash==digest());
    blocked++;
}
static void hidden(void){
    CHECK(!R(340));
    for(int k=341;k<=354;k++)CHECK(R(k)==-1);
    for(int c=HOUSE;c<HOUSE_LIMIT;c++)CHECK(!allowed(c));
}
static void walk(int dest){
    const wh_world *w=current();
    int path[WH_MAX_ROOMS],prev[WH_MAX_ROOMS],count=1,from=R(0);
    for(int r=0;r<(int)WH_MAX_ROOMS;r++)prev[r]=-1;
    CHECK(dest>=0&&dest<(int)WH_MAX_ROOMS);
    path[0]=prev[from]=from;
    for(int i=0;i<count&&prev[dest]<0;i++){
        for(int j=head[path[i]];j>=0;j=link[j]){
            int r=w->edge[j].to;
            if(prev[r]<0){prev[r]=path[i];path[count++]=r;}
        }
    }
    CHECK(prev[dest]>=0);
    count=0;
    for(int r=dest;r!=from;r=prev[r])path[count++]=r;
    while(count){
        int r=path[--count];
        step(WALK_TO(r));
        CHECK(R(0)==r);
    }
}
/* Exercise the lowest postal bits at every slot used by the house.
 * CHALK can coexist even with a fully populated high word. */
static void toggle_marks(void){
    for(int i=0;i<8;i++){
        int r=HK_WORD+i;
        walk(r);
        int before=readout(31,r);
        step(MARK);
        CHECK(readout(31,r)==(before^CHALK));
    }
    marked^=CHALK;
    walk(0);
}
static void check_key(void){
    CHECK(R(340)==1&&R(341)==phase&&R(347)==open_turn);
    CHECK(R(350)==seen&&R(351)==trips);
    int packed=phase*625,scale=1,count=0,site=-1;
    for(int i=0;i<4;i++){
        CHECK(readout(352,i)==shops[i]&&readout(342,i)==loc[i]);
        CHECK(readout(348,i)==last_change[i]);
        if(shops[i]==R(0))site=i;
        count+=loc[i]==4;
        packed+=scale*loc[i];scale*=5;
    }
    CHECK(R(343)==site&&R(344)==packed&&R(354)==count&&count<=2);
    int field[]={packed,open_turn,last_change[0],last_change[1],last_change[2],last_change[3],seen,trips};
    for(int i=0;i<8;i++)CHECK(readout(31,HK_WORD+i)==((field[i]<<7)|marked));
    for(int c=WAX;c<=FIT;c++)CHECK(allowed(c)==(key_try(packed,site,c)>=0));
    CHECK(!allowed(HOUSE));
}
static void do_job(int cmd,int after){
    int clock=R(3),at=R(343);
    CHECK(cmd>=WAX&&cmd<=FIT&&at>=0);
    int part=cmd<=DOWN_GLASS?(cmd-WAX)%4:cmd<=PRESS?0:1;
    if(cmd<=GLASS){
        CHECK(loc[part]==at);
        loc[part]=4;
    }else if(cmd<=DOWN_GLASS){
        CHECK(loc[part]==4);
        loc[part]=at;
    }else if(cmd==FIT)loc[1]=0;
    step(cmd);phase=after;last_change[part]=R(4);
    CHECK(R(3)==clock+(cmd<=DOWN_GLASS?1:cmd==CUT?12:4));
    check_key();
    deny(cmd);
}
static void take(int piece){do_job(piece,phase);}
static void drop(int piece){do_job(piece+4,phase);}
static void ride(int d){
    const int dest=576+96*d,cost=9+2*(d/4+d%4);
    int before=R(3);
    CHECK(!R(0)&&R(349)==-1&&readout(353,d)==dest);
    deny(UP);step(DOWN+d);trips++;seen|=1<<d;
    CHECK(R(0)==dest&&R(349)==d&&R(3)==before+cost);
    check_key();deny(DOWN+d);deny(MAIL_HOME);
    step(UP);trips++;CHECK(!R(0)&&R(3)==before+2*cost);
    check_key();
}
static void begin(int fresh){
    CHECK(new_game());
    hidden();deny(HOUSE);
    if(fresh){
        const int path[]={8,3,522,8,1,526,8,0,531,2,4,10,529,9,531,15,531,11,
            5,531,12,13,531,6,531,14,7,536,542,14,6,5,11,15,0};
        for(unsigned i=0;i<sizeof path/sizeof path[0];i++)step(path[i]);
        deny(HOUSE);step(GIVE);hidden();deny(HOUSE);step(WAIT);
    }else{
        FILE *f=fopen("extras/panel-bank/After-the-shutter.whs","rb");CHECK(f);
        int n=(int)fread(savebuf(),1,SAVE_CAP,f);
        CHECK(!fclose(f)&&decode(n)==1);
    }
    const wh_world *w=current();
    for(int i=0;i<(int)WH_MAX_ROOMS;i++)head[i]=-1;
    for(int i=0;i<w->edge_count;i++)if(w->edge[i].open&&w->edge[i].kind<=WH_EDGE_LIFT){
        int r=w->edge[i].from;link[i]=head[r];head[r]=i;
    }
    first=R(4);hashes[first]=digest();seen=trips=phase=marked=0;
    CHECK(!R(0)&&(R(2)&HOME)&&!R(11)&&!R(40)&&!R(50));
    CHECK(!R(340)&&R(342)==-1);
    for(int c=WAX;c<=HOUSE_LIMIT;c++)deny(c);
    walk(15);deny(HOUSE);walk(0);
    if(!fresh)toggle_marks();
    step(HOUSE);open_turn=R(4);
    loc[0]=1;loc[1]=3;loc[2]=2;loc[3]=0;
    for(int i=0;i<4;i++)last_change[i]=open_turn;
    check_key();deny(HOUSE);deny(HOUSE_LIMIT);
    CHECK(readout(342,-1)==-1&&readout(348,4)==-1&&readout(345,16)==-1);
    CHECK(readout(346,-1)==-1&&readout(353,16)==-1&&readout(352,4)==-1);
    for(int d=0;d<16;d++){CHECK(readout(346,d)==(d==0));deny(DOWN+d);}
    walk(8);CHECK(R(343)==-1);
    for(int c=WAX;c<=FIT;c++)deny(c);
    walk(0);
}
static void make_key(int order){
    /* Vary the order of the wax and soot, and the location of each tool
     * when a job is attempted. The benches can hold more than the roll. */
    deny(PRESS);deny(FIT);
    if(order){
        take(GLASS);walk(6);drop(GLASS);
    }else walk(6);
    deny(TRACE);
    if(order!=1){take(FILE_TOOL);walk(15);drop(FILE_TOOL);}else walk(15);
    deny(CUT);take(BLANK);walk(12);
    if(order==1)do_job(SOOT,3);
    do_job(WARM,order==1?4:1);
    take(WAX);deny(PRESS);
    if(order==2)do_job(SOOT,4);
    walk(0);deny(GLASS);deny(FIT);
    do_job(PRESS,order?5:2);
    if(!order){walk(12);do_job(SOOT,5);}
    walk(6);deny(CUT);
    if(!order){
        deny(TRACE);drop(WAX);walk(0);take(GLASS);walk(6);
    }else{
        CHECK(R(354)==2&&readout(342,3)==2);
        deny(GLASS);
    }
    if(order==1){deny(FILE_TOOL);drop(WAX);}
    do_job(TRACE,6);
    walk(15);
    if(order==1){
        deny(CUT);walk(6);take(FILE_TOOL);walk(15);
    }
    if(order==2){drop(BLANK);take(BLANK);}
    do_job(CUT,7);deny(FIT);
    walk(0);deny(DOWN);
    if(order==1)drop(BLANK);
    do_job(FIT,8);
    deny(BLANK);deny(DOWN_BLANK);
    CHECK(readout(342,1)==0);
    for(int d=1;d<16;d++)deny(DOWN+d);
    ride(0);
    /* Walking to an unearned landing and using its emergency return
     * must not grant the corresponding outbound destination. */
    walk(576+96*15);step(UP);trips++;seen|=1<<15;
    CHECK(!R(0)&&!readout(346,15));deny(DOWN+15);
    check_key();
}
static void plate(int d,int j){
    int room=readout(112,3*d+j);
    walk(room);step(USE);deny(USE);
    CHECK(readout(345,d)==j+1);
    check_key();
}
static void letter(int d){
    int desk=readout(114,d),order=readout(43,d);
    for(int j=0;j<3;j++){
        int t=3*d+j;
        walk(readout(112,t));step(STREET_PICK);deny(STREET_PICK);
        CHECK(readout(41,t));
    }
    walk(desk);
    for(int place=100;place;place/=10){
        int a=3*d+(order/place)%10-1;
        step(PUNCH+readout(41,a)-1);
    }
    CHECK(readout(45,d)&&!readout(44,d));
    check_key();
}
static void visit_all(int first_letters){
    for(int d=0;d<16;d++){
        int start=d==0;
        CHECK(!readout(345,d)&&readout(346,d)==start);
        if(first_letters){
            letter(d);
            CHECK(!readout(345,d));
        }else{
            plate(d,0);walk(0);
            CHECK(readout(346,d)==start);
            if(d)deny(DOWN+d);
            plate(d,1);
            CHECK(!readout(45,d));
        }
        walk(0);
        CHECK(readout(346,d)==(start|(first_letters?2:4)));
        ride(d);
        if(first_letters){plate(d,0);plate(d,1);}else letter(d);
        CHECK(readout(346,d)==(start|6));
        plate(d,2);walk(0);ride(d);
        CHECK(R(40)==d+1&&R(11)==3*(d+1)&&R(50)==R(11));
    }
    CHECK(seen==65535&&trips==67);
    step(FIT_LOCK);step(LAST_LETTER);step(RAIN);
    CHECK(R(48)&&(R(2)&ROOF));
    toggle_marks();check_key();toggle_marks();check_key();
}
static void sign_tape(int size){
    uint8_t *p=savebuf();
    uint32_t crc=UINT32_MAX;
    for(int i=0;i<size-4;i++){
        crc^=p[i];
        for(int j=0;j<8;j++)crc=(crc>>1)^(0xedb88320u&(0u-(crc&1)));
    }
    crc=~crc;
    for(int i=0;i<4;i++)p[size-4+i]=(uint8_t)(crc>>(8*i));
}
static void replay(void){
    int end=R(4),size=encode();
    CHECK(size==16+end*2&&savebuf()[3]==15);
    /* Re-sign two malformed saves and check transactional rollback, even
     * from a read-only point before the tool roll was discovered. */
    CHECK(recall(open_turn-1));hidden();deny(HOUSE);
    for(int n=0;n<2;n++){
        CHECK(encode()==size);
        if(n){savebuf()[6]=(uint8_t)open_turn;savebuf()[7]=(uint8_t)(open_turn>>8);}
        else{savebuf()[3]=14;savebuf()[6]=savebuf()[7]=0;}
        sign_tape(size);
        CHECK(decode(size)==0&&R(4)==open_turn-1&&digest()==hashes[open_turn-1]);
        hidden();
    }
    CHECK(encode()==size&&decode(size)==1&&R(4)==end);
    check_key();
    for(int t=first;t<=end;t++){
        CHECK(recall(t)&&digest()==hashes[t]);
        if(t<open_turn)hidden();
        if(t<end)CHECK(!allowed(DOWN)&&!allowed(UP)&&!allowed(GLASS));
    }
    for(int t=end;t>=first;t-=173)CHECK(recall(t)&&digest()==hashes[t]);
    CHECK(recall(end));check_key();
}
int main(void){
    CHECK(key_try(-1,0,WAX)<0&&key_try(5625,0,WAX)<0);
    CHECK(key_try(0,-1,WAX)<0&&key_try(0,4,WAX)<0&&key_try(0,0,HOUSE)<0);
    CHECK(key_try(624,0,WAX)<0&&key_try(5005,0,WAX)<0);
    for(int order=0;order<3;order++){
        begin(!order);make_key(order);
        if(order<2)visit_all(order);
        else{
            /* During privacy not even a key in the lock opens a route. */
            step(HOURS);
            for(int c=740;c<=744;c++)step(c);
            CHECK(R(154));hidden();deny(DOWN);step(746);
            check_key();ride(0);
        }
        replay();
    }
    printf("House key passed. All three workshop orders, two slots, 16 destinations by both evidence paths, privacy, rollback and v15 recall. %u actions, %u rejections.\n",transitions,blocked);
    return 0;
}
