/* End-to-end street rounds. Navigate open, walkable edges, then read every
 * combination from the slip. Never insert a state, teleport or guess a code. */
#include "game.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define CHECK(p) do {if(!(p)){fprintf(stderr,"Street post L%d, room %d, turn %d: %s\n",\
    __LINE__,readout(0,0),readout(4,0),#p);exit(1);}}while(0)
enum { PICKUP=675, PUNCH=676, HOME_LIFT=679, STREET=680, SITE=112, AREA=113, DESK=114 };
static int get(int k){return readout(k,0);}
static int head[WH_MAX_ROOMS],next[WH_MAX_EDGES];
static void begin(void){
    CHECK(new_game());
    FILE *fp=fopen("extras/panel-bank/After-the-shutter.whs","rb");
    CHECK(fp);
    int n=(int)fread(savebuf(),1,SAVE_CAP,fp);
    CHECK(n>16&&feof(fp)&&!ferror(fp)&&!fclose(fp));
    CHECK(decode(n)==1&&get(0)==0&&(get(2)&HOME));
    const wh_world *w=current();
    for(int i=0;i<(int)WH_MAX_ROOMS;i++)head[i]=-1;
    for(int i=0;i<w->edge_count;i++){
        const wh_edge *e=&w->edge[i];
        if(!e->open||e->kind>WH_EDGE_LIFT)continue;
        next[i]=head[e->from];head[e->from]=i;
    }
}
static void reject(int cmd){
    int t=get(5);
    uint32_t h=digest();
    CHECK(!allowed(cmd)&&!play(cmd)&&t==get(5)&&h==digest());
}
static void step(int cmd){
    int before=get(3),t=get(5);
    CHECK(allowed(cmd)&&play(cmd)==1&&get(4)==t+1&&readout(20,t+1)==cmd);
    int cost=cmd<512||cmd>=NIGHT_STEP?7:cmd>=HOME_LIFT&&cmd<STREET+16?12:1;
    CHECK(get(3)-before==cost);
}
static void walk(int dest,int bound){
    int q[WH_MAX_ROOMS],prev[WH_MAX_ROOMS],r=get(0),length=1;
    CHECK(dest>=0&&dest<bound&&r<bound);
    for(int i=0;i<bound;i++)prev[i]=-1;
    prev[r]=r;q[0]=r;
    for(int i=0;i<length&&prev[dest]<0;i++){
        for(int j=head[q[i]];j>=0;j=next[j]){
            int to=current()->edge[j].to;
            if(to>=bound||prev[to]>=0)continue;
            prev[to]=q[i];q[length++]=to;
        }
    }
    CHECK(prev[dest]>=0);
    length=0;
    for(int k=dest;k!=r;k=prev[k])q[length++]=k;
    while(length){int to=q[--length];step(WALK_TO(to));}
    CHECK(get(0)==dest);
}
static void replay(void){
    int n=encode(),turn=get(5);
    uint32_t h=digest();
    CHECK(n==16+2*turn&&savebuf()[3]==9);
    CHECK(new_game()&&decode(n)==1&&digest()==h&&get(5)==turn);
}
static void rounds(void){
    begin();
    CHECK(readout(SITE,-1)==-1&&readout(SITE,48)==-1);
    CHECK(readout(AREA,-1)==-1&&readout(AREA,512)==-1);
    CHECK(readout(DESK,-1)==-1&&readout(DESK,16)==-1);
    for(int d=0;d<16;d++){
        int desk=readout(DESK,d);
        CHECK(desk==16+31*d&&readout(AREA,desk)==-1);
        reject(STREET+d);
        walk(desk,512);
        reject(PICKUP);reject(PUNCH);reject(HOME_LIFT);
        for(int i=0;i<3;i++){
            int k=(i+d+1)%3,a=3*d+k,site=readout(SITE,a);
            CHECK(site==desk+(k==0?5:k==1?21:30)&&readout(AREA,site)==a&&plate_at(site)==k);
            walk(site,512);
            CHECK(!readout(41,a)&&get(50)==3*d+i&&allowed(USE));
            reject(PUNCH);reject(TAKE_TICKET);
            if(i%2)step(USE);
            step(PICKUP);
            CHECK((readout(24,get(4))&TICKET)&&readout(41,a)==night_stamp(night_site(a)));
            CHECK(readout(30,night_site(a))==0&&get(50)==3*d+i+1);
            const char *count[]={"","One hole.","Two holes.","Three holes."};
            const char *spoken=count[readout(41,a)];
            CHECK(line()&&strncmp(line(),spoken,strlen(spoken))==0);
            if(!(i%2))step(USE);
            reject(PICKUP);reject(PUNCH);
            walk(desk,512);
            if(i<2)reject(PUNCH);
        }
        int digits=readout(43,d),press[3];
        for(int k=2;k>=0;k--,digits/=10)
            press[k]=PUNCH-1+readout(41,d*3+digits%10-1);
        step(press[0]);step(PUNCH+(press[1]-PUNCH+1)%3);
        CHECK(readout(44,d)==0&&!readout(45,d)&&get(40)==d);
        step(press[0]);step(press[1]);
        CHECK(readout(44,d)==2);
        if(!d)replay();
        int prior=get(5);
        step(press[2]);
        CHECK(get(40)==d+1&&readout(45,d)&&(readout(24,get(4))&DELIVERED));
        CHECK(recall(prior)&&get(40)==d&&readout(44,d)==2&&!allowed(HOME_LIFT));
        CHECK(recall(prior+1)&&get(40)==d+1);
        reject(PUNCH);reject(MAIL_HOME);
        step(HOME_LIFT);CHECK(get(0)==0);
        step(STREET+d);CHECK(get(0)==desk);step(HOME_LIFT);
        if(d<3)reject(FIT_LOCK);
        if(d==3){step(FIT_LOCK);step(VISITOR);}
    }
    CHECK(get(50)==48&&get(40)==16&&get(11)==48);
    for(int r=512;r<2048;r++)CHECK(readout(30,r)==0);
    step(LAST_LETTER);step(RAIN);replay();
    CHECK(get(48)&&(get(2)&ROOF));
    printf("District post passed. 48 tickets and copper plates, 16 letters and return lifts, lock, rain, no deep visits. %d turns.\n",get(5));
}
static void shared(void){
    begin();
    /* These two impressions share storage with the first dispatch desk
     * and ticket. Progress writes on either side must preserve the other. */
    int proofRoom=readout(42,0)-512;
    step(670);walk(proofRoom,512);step(670);
    walk(readout(SITE,0),512);step(PICKUP);
    CHECK(readout(105,proofRoom)==1);
    walk(readout(42,0),2048);reject(TAKE_TICKET);reject(PICKUP);
    walk(readout(42,1),2048);step(TAKE_TICKET);
    walk(readout(SITE,1),2048);reject(PICKUP);
    walk(readout(SITE,2),512);step(PICKUP);
    walk(readout(DESK,0),512);step(PUNCH+readout(41,0)-1);
    walk(512,2048);reject(PUNCH);CHECK(readout(44,0)==1);
    step(SEND+readout(41,1)-1);step(SEND+readout(41,2)-1);
    CHECK(get(40)==1&&get(50)==3);
    walk(readout(DESK,0),2048);reject(PUNCH);step(HOME_LIFT);replay();
    CHECK(readout(105,0)==1&&readout(105,proofRoom)==1);
    step(666);step(670);
    CHECK(allowed(STREET)&&allowed(MAIL_LINE)&&get(40)==1&&get(50)==3);
    puts("Mixed post passed. Both chutes and both dials share a single delivery.");
}
int main(void){
    CHECK(new_game());
    for(int n=PICKUP;n<STREET+16;n++)reject(n);
    rounds();shared();return 0;
}
