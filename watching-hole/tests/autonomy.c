/* Closed-world trials on actual command tapes. No state injection. */
#include "game.h"
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
#define CHECK(q) do {if(!(q)){fprintf(stderr,"Life line %d at turn %d failed: %s\n",__LINE__,R(4),#q);exit(1);}}while(0)
static int R(int k){return readout(k,0);}
static void go(int c){CHECK(allowed(c)&&play(c)==1);}
static void start(void){
    FILE *f=fopen("extras/panel-bank/Two-Keys.whs","rb");CHECK(f);
    int n=(int)fread(savebuf(),1,SAVE_CAP,f);CHECK(!fclose(f)&&decode(n)==1);
    CHECK(!allowed(752));go(712);go(752);CHECK(!allowed(752)&&R(180)==1);
}
static int round4(int n){return n<0?-((-n+2)/4):(n+2)/4;}
static int path_exists(int a,int b){
    const wh_world *w=current();
    if(a==b)return 1;
    for(unsigned j=0;j<w->edge_count;j++){
        const wh_edge *e=&w->edge[j];
        if(e->from==a&&e->to==b&&e->open&&e->kind<=WH_EDGE_LIFT)return 1;
    }
    return 0;
}
static int trial[744][74];
#define E(k) episode(i,(k))
static int audit(void){
    int last[512],val[512]={0},places=0;memset(last,-1,sizeof last);
    for(int i=0;i<R(181);i++){
        int a=E(2),b=E(3),u=0,v=0;
        CHECK(a>=0&&a<512&&b>=0&&b<512&&path_exists(a,b));
        CHECK(!i||(a==episode(i-1,3)&&E(1)==episode(i-1,1)+60));
        CHECK(E(16)==last[b]);places+=last[b]<0;last[b]=i;
        for(int j=0;j<8;j++){u+=E(30+j);v+=E(40+j);}
        CHECK(u==E(9)&&v==E(10)&&u>=v);
        CHECK(E(15)==100*(1+E(53))/(2+E(53)+E(54)));
        CHECK(E(24)==100*(1+E(55))/(2+E(55)+E(56)));
        CHECK(E(65)==val[a]&&E(66)==val[b]&&E(70)==val[E(5)]&&E(71)==val[E(7)]);
        CHECK(E(68)==E(67)+round4(3*val[b])-val[a]);
        int next=val[a]+round4(E(68));val[a]=next>60?60:next< -60?-60:next;
        CHECK(E(69)==val[a]);
    }
    for(int r=0;r<512;r++)CHECK(readout(200,r)==val[r]);
    return places;
}
static void capture(int n){
    for(int i=0;i<n;i++)for(int j=0;j<74;j++)trial[i][j]=E(j);
}
static void same(int n,int first){
    for(int i=0;i<n;i++)for(int j=first;j<74;j++)CHECK(trial[i][j]==E(j));
}
static void visit(int n){go(1024+60*n);go(755);go(754);}
int main(void){
    CHECK(new_game());start();int before=R(4);go(45664);
    CHECK(R(181)==744&&audit()==110&&R(143)==11&&R(194)==18);
    CHECK(episode(27,18)==6&&episode(26,18)==5);capture(744);
    int n=encode();uint32_t hash=digest();
    CHECK(n==16+2*R(5)&&savebuf()[3]==11);
    savebuf()[n-1]^=1;CHECK(!decode(n)&&digest()==hash);same(744,0);
    savebuf()[n-1]^=1;CHECK(decode(n)&&digest()==hash);same(744,0);
    CHECK(recall(before)&&!R(181)&&episode(0,1)==-1&&episode(743,1)==-1);
    CHECK(recall(before+1)&&digest()==hash);same(744,0);
    start();go(1054);CHECK(!R(181));go(1054);go(2404);CHECK(R(181)==24);same(24,1);
    start();go(756);go(45664);CHECK(R(181)==744&&audit()==238&&R(143)==0);
    start();for(int j=0;j<9;j++)visit(1);
    go(1084);capture(10);CHECK(episode(9,24)==90&&episode(9,3)==264&&episode(9,5)==0);
    start();visit(9);go(1084);CHECK(episode(9,24)==33&&episode(9,3)==265&&episode(9,17)==4);
    for(int i=0;i<9;i++)CHECK(trial[i][3]==E(3)&&trial[i][4]==E(4));
    for(int j=50;j<=54;j++)CHECK(trial[9][j]==episode(9,j));
    CHECK(episode(9,1)==trial[9][1]&&episode(9,2)==trial[9][2]&&episode(9,27)==trial[9][27]);
    CHECK(allowed(759)&&allowed(760));go(760);CHECK(!allowed(759)&&!allowed(760));
    go(753);CHECK(R(180)==2);go(1084);CHECK(R(181)==10);go(753);go(1084);CHECK(R(181)==11);
    puts("Life: 2 x 744 decisions, 110 vs 238 places. Scores, movement, learning, tape, pause and recall OK.");
    puts("Same 9 hours in Brass Market. Hourly returns: 90%, home 68 vs keys 67. One long gap: 33%, keys 67 vs home 64.");
}
