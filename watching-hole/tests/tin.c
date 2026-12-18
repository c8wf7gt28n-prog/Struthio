/* The Tin Mouse. Reconstruct both walks, the mail bag and the projection
 * independently from a public command tape. No synthetic room states. */
#include "game.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { MONTH=744, FIELDS=104, START=761, AUTO=762, RETRIEVE=763, POLICY=764, REWIND_KEY=765, TIN_SEND=770 };
enum { LAUNCH=1, MOVE=2, ARRIVE=4, WRITE=8, HOME_MAIL=16, STAR=32, SKY=64,
       RETRIEVED=128, WET=256, CROSS=512, TOGETHER=1024 };
static int R(int k){return readout(k,0);}
static int step=-1;
#define CHECK(q) do {if(!(q)){fprintf(stderr,"Tin mouse line %d, turn %d, decision %d: %s\n",__LINE__,R(4),step+1,#q);exit(1);}}while(0)
static void go(int cmd){
    if(!allowed(cmd))fprintf(stderr,"Rejected command %d\n",cmd);
    CHECK(allowed(cmd)&&play(cmd)==1);
}
static void start(void){
    step=-1;
    FILE *f=fopen("extras/panel-bank/Two-Keys.whs","rb");CHECK(f);
    int size=(int)fread(savebuf(),1,SAVE_CAP,f);CHECK(!fclose(f)&&decode(size)==1);
    CHECK(!R(201)&&!allowed(START));go(712);CHECK(!allowed(START));go(752);
    CHECK(!R(201)&&allowed(START)&&!allowed(POLICY)&&!allowed(RETRIEVE));
}
static void wind(void){
    int n=R(181);go(START);
    CHECK(R(201)==1&&!allowed(START)&&R(211)==n);
    CHECK(R(202)==0&&!R(205)&&!R(206)&&!R(207)&&!R(212)&&R(208)==-1);
}
static int edge(int from,int to){
    if(from<0||to<0||from>=512||to>=512)return 0;
    if(from==to)return 1;
    const wh_world *w=current();
    for(unsigned j=0;j<w->edge_count;j++){
        const wh_edge *e=&w->edge[j];
        if(e->from==from&&e->to==to&&e->open&&e->kind<=WH_EDGE_LIFT)return 1;
    }
    return 0;
}
static int trial[MONTH][FIELDS];
static void capture(void){
    CHECK(R(181)==MONTH);
    for(int i=0;i<MONTH;i++)for(int k=0;k<FIELDS;k++)trial[i][k]=episode(i,k);
}
static void same(int first_field){
    CHECK(R(181)==MONTH);
    for(int i=0;i<MONTH;i++)for(int k=first_field;k<FIELDS;k++){
        if(episode(i,k)!=trial[i][k]){
            fprintf(stderr,"Decision %d, field %d: got %d, expected %d\n",
                i+1,k,episode(i,k),trial[i][k]);exit(1);
        }
    }
}
/* Cross-check each stop and each district against the history so far.
 * A hole made by Kas is not yet a star. The answer must reach Eight. */
#define E(k) episode(i,(k))
static int audit(void){
    int seen[512]={0},post[512]={0},last[512],first[16],letters[16]={0};
    int stars=0,sent=0,delivered=0,moves=0,wet=0,trips=0,launch=-1,answer=-1,arrival=-1;
    int quick[16]={0},slow[16]={0},waited=0,rest=0;
    int initial=R(211),n=R(181),found=0;
    memset(last,-1,sizeof last);memset(first,-1,sizeof first);
    CHECK(initial>=0&&initial<n);
    for(int i=0;i<initial;i++)CHECK(E(74)==-1);
    for(int i=initial;i<n;i++){
        step=i;
        int kas=E(2),dest=E(3),a=E(74),b=E(75),target=E(77),f=E(78),d=E(81);
        CHECK(edge(kas,dest)&&edge(a,b));
        CHECK(a==(i==initial?0:episode(i-1,75)));
        CHECK(target>=0&&target<512&&d==(target<16?target:(target-16)/31));
        CHECK(E(76)>=0&&E(76)<=4&&E(87)>=0&&E(87)<=4);
        CHECK(E(83)>=0&&E(83)<=3&&E(90)>=0&&E(90)<=100);
        CHECK(E(99)==quick[d]&&E(100)==quick[d]+slow[d]);
        CHECK(E(97)==100*(1+quick[d])/(2+quick[d]+slow[d]));
        CHECK(E(94)==0||E(94)==1);
        CHECK(E(93)==last[b]&&E(96)==seen[b]);
        last[b]=i;if(seen[b]<127)++seen[b];
        CHECK(!!(f&MOVE)==(a!=b)&&!!(f&TOGETHER)==(b==dest));
        CHECK(!!(f&CROSS)==(a!=b&&a==dest&&b==kas));
        CHECK(!!(f&WET)==(a!=b&&E(83)>=2));
        CHECK(a!=b?E(88)>0:E(88)==0);
        if(E(94)&&a!=b)CHECK(E(88)==10);
        moves+=a!=b;wet+=!!(f&WET);
        if(f&LAUNCH){
            CHECK(a==0&&sent==delivered);
            ++trips;launch=i;arrival=answer=-1;waited=0;
        }
        CHECK(E(82)==trips&&E(85)==launch&&E(91)==letters[d]);
        if(f&ARRIVE){CHECK(b==target&&arrival<0);arrival=i;}
        if(E(76)==1)CHECK(b==target);
        if(E(76)==1||(f&WRITE))++waited;
        int winding=E(76)==3&&E(87)==3&&!(f&LAUNCH);
        CHECK(winding==(rest>0));
        if(winding){
            CHECK(!a&&!b&&!(f&(MOVE|WRITE|HOME_MAIL|STAR)));
            --rest;
        }
        CHECK(E(101)==waited&&E(92)==i-launch+1);
        CHECK(!!(f&WRITE)==(E(4)==10));
        if(f&WRITE){
            CHECK(dest==target&&b==dest&&answer<0&&arrival>=0&&E(6)==10);
            answer=i;++sent;post[b]=1;
        }
        CHECK(E(84)==sent&&E(86)==answer&&E(102)==arrival);
        int added=0;
        if(f&HOME_MAIL){
            CHECK(!b&&answer>=0&&sent==delivered+1&&E(76)==3);
            if(quick[d]+slow[d]>=240){quick[d]/=2;slow[d]/=2;}
            if(waited<=6)++quick[d];else ++slow[d];
            ++delivered;
            if(!letters[d]++){added=1;first[d]=i;stars|=1<<d;++found;}
            if(stars==65535)rest=24;
        }
        CHECK(E(103)==first[d]&&E(79)==stars&&E(80)==delivered);
        CHECK(!!(f&STAR)==added&&E(95)==added&&!!(f&SKY)==(added&&stars==65535));
        CHECK(sent==delivered+(E(76)==2));
        if(f&RETRIEVED)CHECK(!b&&!(f&HOME_MAIL)&&E(76)==3);
        int u=0,v=0;
        for(int j=0;j<8;j++){u+=E(30+j);v+=E(40+j);}
        CHECK(u==E(9)&&v==E(10)&&u>=v);
    }
    CHECK(R(205)==stars&&R(206)==delivered&&R(207)==sent);
    CHECK(R(216)==moves&&R(217)==wet&&R(218)==trips&&R(219)==rest);
    for(int r=0;r<512;r++)CHECK(readout(209,r)==seen[r]&&readout(215,r)==post[r]);
    step=-1;return found;
}
static void check_memory(int i){
    step=i;
    int cursor=R(4);uint32_t before=digest();
    CHECK(memory_begin(i));
    CHECK(R(181)==i+1&&R(0)==E(3)&&R(202)==E(75)&&R(203)==E(76));
    CHECK(R(204)==E(77)&&R(205)==E(79)&&R(206)==E(80)&&R(207)==E(84));
    CHECK(E(1)==R(3)&&episode(i+1,75)==-1&&readout(209,E(75))==(E(96)<127?E(96)+1:127));
    CHECK(readout(170,R(0))>=0);
    memory_end();CHECK(R(4)==cursor&&digest()==before);step=-1;
}
/* Re-sign two deliberately invalid tapes so decode has to run them and
 * restore its backup, including a cursor inside the original story. */
static void sign_tape(int n){
    uint32_t sum=UINT32_MAX;uint8_t *p=savebuf();
    for(int i=0;i<n-4;i++){
        sum^=p[i];
        for(int j=0;j<8;j++)sum=(sum>>1)^(0xedb88320u&(0u-(sum&1)));
    }
    sum=~sum;
    for(int j=0;j<4;j++)p[n-4+j]=(uint8_t)(sum>>(j*8));
}
static void replay(int before){
    int n=encode(),end=R(4);uint32_t h=digest();
    CHECK(savebuf()[3]==12&&n==16+end*2);
    savebuf()[n-1]^=1;CHECK(!decode(n)&&digest()==h);
    CHECK(recall(before)&&!R(181)&&episode(0,75)==-1&&!memory_begin(0));
    CHECK(!allowed(POLICY)&&!allowed(AWAY_BASE+60));
    uint32_t earlier=digest();
    for(int damaged=0;damaged<2;damaged++){
        CHECK(encode()==n);
        if(damaged)savebuf()[8]^=1;else savebuf()[3]=11;
        sign_tape(n);CHECK(!decode(n)&&R(4)==before&&digest()==earlier);
        CHECK(!memory_begin(0)&&recall(end)&&digest()==h);same(0);
        CHECK(recall(before));
    }
    CHECK(encode()==n&&decode(n)==1&&R(4)==end&&digest()==h);same(0);
    check_memory(743);check_memory(0);check_memory(511);check_memory(512);check_memory(1);
}
static int final_light(void){
    int sky=-1;
    for(int i=0;i<MONTH;i++)if(E(78)&SKY){CHECK(sky<0);sky=i;}
    CHECK(sky>0&&episode(sky,29)==344);
    int pin=episode(sky,86),d=episode(sky,81);
    CHECK(pin>=0&&pin<sky&&episode(pin,4)==10);
    CHECK(memory_begin(pin)&&R(205)==(65535^(1<<d))&&R(207)==R(206)+1);
    CHECK(episode(sky,79)==-1&&episode(pin,103)==-1);
    memory_end();
    CHECK(memory_begin(sky)&&R(205)==65535&&R(207)==R(206));
    CHECK(episode(sky,103)==sky&&R(219)==24);memory_end();
    check_memory(sky-1);check_memory(sky);return sky;
}
static void wind_early(int sky){
    start();wind();CHECK(!allowed(REWIND_KEY));
    go(AWAY_BASE+60*(sky+1));
    CHECK(R(205)==65535&&R(219)==24&&!R(202));
    int trips=R(218);
    go(AWAY_BASE+23*60);CHECK(R(219)==1&&R(218)==trips&&allowed(REWIND_KEY));
    int n=encode();CHECK(decode(n)&&R(219)==1&&allowed(REWIND_KEY));
    go(REWIND_KEY);CHECK(!R(219)&&!allowed(REWIND_KEY)&&R(218)==trips);
    go(AWAY_BASE+60);CHECK(R(218)==trips+1&&(episode(R(181)-1,78)&LAUNCH));
}
static void controls(void){
    start();go(AWAY_BASE+1440);CHECK(R(181)==24&&episode(23,74)==-1);wind();
    go(POLICY);CHECK(R(212)==1);
    int district=0;
    while(district<16&&!allowed(TIN_SEND+district))++district;
    CHECK(district<16);go(TIN_SEND+district);CHECK(R(208)==district);
    go(AWAY_BASE+60);CHECK(episode(24,94)==1&&episode(24,81)==district);
    go(AUTO);CHECK(R(208)==-1);go(POLICY);CHECK(!R(212));
    for(int j=0;j<48&&!allowed(RETRIEVE);j++)go(AWAY_BASE+60);
    int stars=R(205),letters=R(206),mouse=R(202);
    go(RETRIEVE);CHECK(!allowed(RETRIEVE)&&R(202)==mouse&&R(213)==1);
    for(int j=0;j<64&&R(203)!=3;j++)go(AWAY_BASE+60);
    CHECK(R(203)==3&&!R(202)&&R(205)==stars&&R(206)==letters);
    CHECK(episode(R(181)-1,78)&RETRIEVED);
    int n=R(181);go(753);go(AWAY_BASE+480);CHECK(R(181)==n&&!R(202));
    go(753);go(AWAY_BASE+480);CHECK(R(181)==n+8);audit();
}
static void privacy(void){
    start();wind();go(758);go(AWAY_BASE+60);CHECK(!R(0)&&R(181)==1);
    int at=episode(0,75);CHECK(at>=0);
    if(allowed(740))go(740);
    if(allowed(741))go(741);
    if(allowed(742))go(742);
    go(743);go(744);int closed=R(4);
    CHECK(R(154)&&!R(201)&&R(202)==-1&&!allowed(POLICY)&&episode(0,75)==-1&&!memory_begin(0));
    go(AWAY_BASE+5);CHECK(R(154)&&R(181)==1);
    go(746);CHECK(!R(154)&&episode(0,75)==at);
    CHECK(recall(closed)&&R(154)&&!memory_begin(0)&&episode(0,79)==-1);
    CHECK(recall(closed+2)&&episode(0,75)==at);
}
int main(void){
    CHECK(new_game()&&!allowed(START));
    start();wind();int before=R(4);go(AWAY_BASE+AWAY_MAX);capture();
    int stars=audit(),letters=R(206),moves=R(216);CHECK(stars==16&&letters>stars);
    int sky=final_light();
    replay(before);
    start();wind();go(AWAY_BASE+17);go(AWAY_BASE+42);CHECK(!R(181));go(AWAY_BASE+1);
    for(int i=1;i<MONTH;i++)go(AWAY_BASE+60);
    same(1);CHECK(audit()==stars);
    int end=R(4);
    CHECK(recall(end-2)&&R(181)==MONTH-2&&!memory_begin(MONTH-2));
    check_memory(500);CHECK(recall(end));same(1);
    start();wind();go(POLICY);go(756);go(AWAY_BASE+AWAY_MAX);
    CHECK(R(181)==MONTH&&audit()>0);
    /* The high bit alone must survive the signed 16-bit diary representation.
     * More replies to the same district never duplicate its star. */
    start();wind();go(TIN_SEND+15);go(AWAY_BASE+7*1440);
    CHECK(R(205)==32768&&R(206)>1&&audit()==1);
    check_memory(R(181)-1);
    wind_early(sky);controls();privacy();
    printf("Tin Mouse: %d movements, %d returned letters, %d districts. Two walks, split clock, recall, damaged saves, policy and retrieval passed.\n",moves,letters,stars);
    return 0;
}
