/* Exercise the public game and save interfaces. Rain, flow, elapsed time,
 * forecasts and replay all come from real turns on the Two Keys tape. */
#include "game.h"
#include <stdio.h>
#include <stdlib.h>

enum { N=2048, DAY3=288, FAST=48000, SLOW=50048 };
static int R(int k){return readout(k,0);}
#define CHECK(q) do{if(!(q)){fprintf(stderr,"Watershed line %d at turn %d minute %d failed: %s\n",__LINE__,R(4),R(3),#q);exit(1);}}while(0)
static void go(int c){
    int t=R(4),minute=R(3);
    if(!allowed(c))fprintf(stderr,"Rejected %d\n",c);
    CHECK(allowed(c)&&play(c)==1);
    CHECK(R(4)==t+1&&R(5)==R(4)&&readout(20,t+1)==c);
    CHECK(readout(21,t+1)==R(0)&&readout(22,t+1)==R(3)&&readout(23,t+1)==R(6));
    if(c>=803&&c<=805)CHECK(R(3)-minute==(c==803?15:c==804?60:360));
    if(c>=FAST)CHECK(R(3)==15*((minute+14)/15));
}
static void hidden(void){
    CHECK(!R(230)&&!allowed(803)&&!allowed(FAST)&&!allowed(SLOW+2047));
    CHECK(street(0,8,0)==-1&&forecast(0,0)==-1);
    for(int k=231;k<=272;k++)CHECK(readout(k,0)==-1&&readout(k,N-1)==-1);
}
static int line_pressure(int r){return (current()->room[r].systems&1)?100:0;}
static int depth(int q,int area){
    CHECK(area>0);
    int mm=(15*q+area/2)/area;
    return mm>800?800:mm;
}
static void two_keys(void){
    FILE *f=fopen("extras/panel-bank/Two-Keys.whs","rb");CHECK(f);
    int n=(int)fread(savebuf(),1,SAVE_CAP,f);CHECK(!fclose(f)&&decode(n)==1);
    hidden();CHECK(!allowed(802));go(712);
}
static void start(int tin){
    two_keys();
    if(tin){go(752);go(761);}
    hidden();CHECK(allowed(802));go(802);
    CHECK(R(230)&&!allowed(802)&&R(269)==R(4)&&R(272)==R(3)/15);
    CHECK(allowed(806)&&!allowed(807)&&!allowed(FAST-1)&&!allowed(SLOW+N));
    CHECK(forecast(-1,0)==-1&&forecast(N,0)==-1&&forecast(0,-1)==-1&&forecast(0,289)==-1);
    CHECK(readout(249,-1)==-1&&readout(249,N)==-1);
    for(int r=0;r<N;r++){
        CHECK(current()->state[r].pressure==line_pressure(r));
        CHECK(readout(241,r)==readout(242,r)&&!readout(271,r));
        CHECK(readout(252,r)==readout(30,r)&&readout(252,r)>=0);
        CHECK(readout(263,r)==-1&&!readout(264,r)&&!readout(265,r));
        CHECK(readout(266,r)==-1&&readout(267,r)==-1&&!readout(268,r));
        CHECK(allowed(FAST+r)&&allowed(SLOW+r));
    }
}
static void streets(void){
    const wh_world *w=current();
    int count=0,bridges=0;
    uint32_t h=digest();
    for(unsigned i=0;i<w->edge_count;i++){
        const wh_edge *e=&w->edge[i];
        if(!e->open||e->kind>WH_EDGE_LIFT)continue;
        int a=e->from,b=e->to,dm=street(a,b,0),rise=readout(235,b)-readout(235,a);
        int wet=readout(243,b),ladder=readout(232,a)!=readout(232,b);
        CHECK(dm>0&&dm==street(b,a,0)&&street(a,b,1)==1);
        CHECK(street(a,b,2)==street(b,a,2)&&street(a,b,3)==rise);
        CHECK(street(a,b,4)==dm+(rise>0?rise/2:-rise/8)+2*readout(241,b)+18*wet+80*ladder);
        CHECK(street(a,b,5)==wet&&(street(a,b,6)&readout(253,a)));
        bridges+=street(a,b,2);count++;
    }
    CHECK(count==4770&&bridges==1880&&street(0,8,7)==-1);
    CHECK(street(1,0,0)==-1&&street(0,0,1)==-1&&street(-1,0,1)==-1&&street(0,N,1)==-1);
    CHECK(digest()==h);
}
/* Reconstruct each minute rate independently. One step delays a room's
 * contribution by 15 minutes. The final step also tests the periodic seam. */
static void rain_cycle(void){
    start(0);
    int left=(15-R(3)%15)%15;
    if(left)go(AWAY_BASE+left);
    static int direct[DAY3][N];
    int in[16]={0},out[16]={0},last[N]={0},high[N]={0},end[N],rain[DAY3][16];
    for(int r=0;r<N;r++){
        end[r]=forecast(r,DAY3);
        high[r]=readout(242,r);
        last[r]=readout(249,r);
    }
    for(int tick=1;tick<=DAY3;tick++){
        go(803);
        int incoming[N]={0};
        for(int d=0;d<16;d++)rain[tick-1][d]=readout(130,d);
        for(int r=0;r<N;r++){
            int down=readout(236,r);
            if(down>=0)incoming[down]+=last[r];
        }
        for(int r=0;r<N;r++){
            int d=readout(231,r),q=readout(249,r),mm=depth(q,readout(261,r));
            direct[tick-1][r]=q-incoming[r];
            CHECK(readout(270,r)==q&&readout(241,r)==mm);
            if(readout(236,r)<0)out[d]+=q;
            if(mm>high[r])high[r]=mm;
            CHECK(readout(242,r)==high[r]&&forecast(r,0)==mm);
            if(tick==DAY3)CHECK(end[r]==mm);
            last[r]=q;
        }
    }
    /* Check the inferred inflow against the rain log independently of
     * the start phase. Groundwater comes from the nearest street roof. */
    for(int r=0;r<N;r++){
        int d=readout(231,r),tier=readout(232,r);
        int rate=2+readout(254,r)/20,lag=0;
        if(tier){
            int site=(r-512)%32,col=site%8;
            int roof=16+31*d+6*(site/8)+(col>5?5:col);
            rate=(readout(254,roof)+9)/21+3*(readout(256,r)==4);
            lag=6*tier+site%6;
        }
        for(int t=0;t<DAY3;t++){
            int q=rate*rain[(DAY3+t-lag)%DAY3][d];
            CHECK(direct[t][r]==q);
            in[d]+=q;
        }
    }
    for(int d=0;d<16;d++)CHECK(in[d]>0&&in[d]==out[d]);
}

/* Run 16 district trials concurrently, one from each tier in turn.
 * Compare the path taken by each pulse to the room-by-room travel time.
 * Integrate surplus litres at every gauge, including every final outlet. */
static void waves(void){
    start(0);
    int enter=R(4),origin[16],width[16],lag[N],volume[N]={0},peak[N]={0};
    int hour[N],three[N],duration=0;
    for(int i=0;i<N;i++)lag[i]=-1;
    for(int d=0;d<16;d++){
        int a=d<2?d:d==15?2047:d%4==0?16+31*d+27:512+96*d+32*(d%4-1)+23;
        origin[d]=a;width[d]=d%2?8:4;
        int length=0;
        for(int p=a;p>=0;p=readout(236,p))lag[p]=length++;
        int span=length-1+width[d];
        if(span>duration)duration=span;
        go((d%2?SLOW:FAST)+a);
        CHECK(!allowed(FAST+d)&&!allowed(SLOW+16+31*d)&&!play(FAST+a));
    }
    int launch=R(4);
    uint32_t launched=digest();
    for(int r=0;r<N;r++){
        CHECK(readout(267,r)==lag[r]&&readout(268,r)==1);
        hour[r]=readout(250,r);three[r]=readout(260,r);
        CHECK(hour[r]==forecast(r,4)&&three[r]==forecast(r,12));
    }
    for(int t=0;t<=duration;t++){
        if(t)go(803);
        for(int r=0;r<N;r++){
            int d=readout(231,r),w=width[d],a=origin[d],n=t-lag[r];
            int extra=lag[r]>=0&&n>=0&&n<w?2560/w:0;
            int q=readout(249,r),mm=readout(241,r);
            CHECK(q==readout(270,r)+extra&&mm==depth(q,readout(261,r)));
            CHECK(readout(243,r)==(!mm?0:mm<12?1:mm<105?2:3));
            CHECK(readout(263,r)==a&&readout(265,r)==w&&readout(266,r)==t);
            int left=readout(237,a)+w-t;
            CHECK(readout(264,r)==(left>0?left:0));
            CHECK(allowed(FAST+r)==(left<=0)&&allowed(SLOW+r)==(left<=0));
            volume[r]+=15*extra;
            if(extra&&mm>peak[r])peak[r]=mm;
            CHECK(readout(271,r)==!!peak[r]&&readout(242,r)>=mm&&readout(242,r)>=peak[r]);
            if(t==4)CHECK(mm==hour[r]);
            if(t==12)CHECK(mm==three[r]);
        }
    }
    int before=R(4);
    for(int r=0;r<N;r++){
        CHECK(volume[r]==(lag[r]<0?0:38400));
        CHECK(current()->state[r].pressure==line_pressure(r));
    }
    for(int d=0;d<16;d++)go((d%2?FAST:SLOW)+512+96*d+64);
    for(int r=0;r<N;r++){
        CHECK(readout(268,r)==2&&readout(242,r)>=peak[r]);
        CHECK(current()->state[r].pressure==line_pressure(r)+peak[r]);
        CHECK(readout(271,r)==!!peak[r]);
    }
    streets();
    go(804);go(805);go(803);
    int end=R(4);uint32_t finished=digest();
    CHECK(recall(enter-1));hidden();
    CHECK(recall(enter)&&R(230)&&R(263)==-1&&!R(268)&&!R(271));
    CHECK(recall(launch)&&digest()==launched&&R(268)==1&&R(266)==0&&!allowed(803));
    CHECK(!play(805)&&!play(SLOW)&&digest()==launched);
    CHECK(recall(before)&&R(264)==0&&current()->state[0].pressure==100);
    CHECK(recall(before+1)&&current()->state[0].pressure==100+peak[0]);
    CHECK(recall(end)&&digest()==finished&&R(266)==29);
}
/* Recompute CRC to make the loader actually check the older format and
 * reject an otherwise intact Watershed run. The old cursor must survive. */
static void sign_tape(int n){
    uint8_t *p=savebuf();uint32_t v=UINT32_MAX;
    for(int i=0;i<n-4;i++){
        v^=p[i];
        for(int j=0;j<8;j++)v=(v>>1)^(0xedb88320u&(0u-(v&1)));
    }
    v=~v;
    for(int j=0;j<4;j++)p[n-4+j]=(uint8_t)(v>>(8*j));
}
static void replay(void){
    int end=R(5),n=encode();uint32_t final=digest();
    CHECK(n==16+2*end&&savebuf()[3]==13&&recall(R(269)-1));
    hidden();int early=R(4);uint32_t h=digest();
    for(int i=0;i<2;i++){
        CHECK(encode()==n);
        if(i)savebuf()[8]^=1;else savebuf()[3]=12;
        sign_tape(n);
        CHECK(!decode(n)&&R(4)==early&&digest()==h);hidden();
        CHECK(recall(end)&&digest()==final&&R(230)&&recall(early));
    }
    CHECK(encode()==n&&decode(n)==1&&digest()==final&&R(4)==end&&R(230));
}
static void visits(void){
    start(0);
    int n=readout(252,512),m=readout(252,16),turn=R(4);
    go(16);go(WALK_TO(512));go(WALK_TO(544));go(WALK_TO(576));
    go(804);go(805);go(803);go(WALK_TO(544));go(WALK_TO(512));go(16);
    CHECK(readout(252,512)==n+2&&readout(252,16)==m+2);
    CHECK(recall(turn)&&readout(252,512)==n&&readout(252,16)==m);
    CHECK(recall(turn+2)&&readout(252,512)==n+1&&readout(252,16)==m+1);
    CHECK(recall(R(5)));replay();
}
static void privacy(void){
    start(1);go(758);go(AWAY_BASE+60);
    CHECK(R(181)==1&&!R(0)&&R(230));
    for(int i=740;i<=742;i++)if(allowed(i))go(i);
    go(743);go(744);int shut=R(4);
    hidden();go(AWAY_BASE+5);hidden();go(746);
    CHECK(R(230)&&recall(shut)&&R(154));hidden();
    CHECK(recall(shut-1)&&R(230)&&recall(shut+2)&&R(230));
    go(SLOW+2047);go(803);replay();
}
static void memory_cursor(void){
    two_keys();go(752);go(761);go(758);go(AWAY_BASE+60);go(802);
    CHECK(R(181)==1&&R(230));
    go(FAST);go(AWAY_BASE+60);CHECK(R(181)==2);
    int t=R(4),n=encode();uint32_t h=digest();
    CHECK(memory_begin(0));hidden();
    CHECK(!play(803)&&!play(FAST+1)&&!recall(0)&&!new_game()&&!decode(n));
    memory_end();CHECK(R(4)==t&&digest()==h);
    CHECK(memory_begin(1)&&R(230)&&R(263)==0&&R(266)==4);
    CHECK(!allowed(803)&&!allowed(FAST+1)&&!play(SLOW+1));
    memory_end();CHECK(R(4)==t&&digest()==h);
}
/* Cover both complete command ranges, including both ends of every
 * district. Let the previous wave reach the outfall before each turn. */
static void every_source(void){
    start(0);
    for(int c=FAST;c<SLOW+N;c++){
        int r=(c-FAST)%N,w=c<SLOW?4:8;
        go(c);
        CHECK(readout(263,r)==r&&readout(265,r)==w&&!readout(267,r));
        CHECK(readout(249,r)-readout(270,r)==2560/w);
        CHECK(readout(264,r)==w+readout(237,r));
        go(805);
        if(readout(264,r))go(804);
        CHECK(!readout(264,r)&&readout(271,r));
    }
    for(int d=0;d<16;d++)CHECK(readout(268,d)==256);
    int n=encode();uint32_t h=digest();
    CHECK(decode(n)==1&&digest()==h);
}
/* A legal tape can exceed the low 24 bits of the survey clock. Start after
 * that boundary, descend to Lodgings and release water from the last id. */
static void high_clock(void){
    two_keys();
    int tick=(1<<24)+3;
    while(R(3)<15*tick){
        int left=15*tick-R(3);
        go(AWAY_BASE+(left>AWAY_MAX?AWAY_MAX:left));
    }
    go(16);go(WALK_TO(512));go(WALK_TO(544));go(WALK_TO(576));
    int before=R(4);
    go(802);
    CHECK(R(272)==R(3)/15&&R(272)>tick);
    go(SLOW+2047);
    int first=R(4),hour=forecast(2047,4);
    CHECK(readout(266,2047)==0&&readout(249,2047)-readout(270,2047)==320);
    go(804);CHECK(readout(266,2047)==4&&readout(241,2047)==hour);
    go(805);CHECK(!readout(264,2047)&&readout(271,2047));
    CHECK(recall(before));hidden();
    CHECK(recall(first)&&readout(266,2047)==0&&readout(263,2047)==2047);
    CHECK(recall(R(5)));replay();
}
int main(void){
    CHECK(new_game()&&!allowed(802));
    hidden();
    rain_cycle();waves();replay();visits();privacy();memory_cursor();high_clock();every_source();
    puts("Watershed passed. 288 rain ticks, groundwater, 4096 release commands, 16 simultaneous 38,400 L pulses, retired crests, streets, stops, privacy and v13 replay.");
    return 0;
}
