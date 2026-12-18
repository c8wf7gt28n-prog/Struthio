/* Night Rounds. Check the city readings through the public command tape.
 * Build with game/game.c, world/src/world.c and the ordinary game flags. */
#include "game.h"
#include <stdio.h>
#include <stdlib.h>
#include <time.h>

enum { N=2048 };
#define R(k) readout((k),0)
#define CHECK(q) do{if(!(q)){fprintf(stderr,"Fabric line %d, turn %d: %s\n",__LINE__,R(4),#q);exit(1);}}while(0)
static int door[N][8],degree[N],walk_dm[N][8],survey[2][N][20];
static void go(int cmd){
    if(!allowed(cmd))fprintf(stderr,"Rejected %d\n",cmd);
    CHECK(allowed(cmd)&&play(cmd)==1);
}
static void atlas(void){
    const wh_world *w=current();
    int count=0;
    for(unsigned i=0;i<w->edge_count;i++){
        const wh_edge *e=&w->edge[i];
        if(!e->open||e->kind>WH_EDGE_LIFT)continue;
        int r=e->from,n=degree[r]++;
        CHECK(n<8);door[r][n]=e->to;
        walk_dm[r][n]=street(r,e->to,0);CHECK(walk_dm[r][n]>0);
        count++;
    }
    CHECK(count==4770);
}

/* Reference route load by propagating equal destination weights backwards
 * over complete BFS layers. Sixteen fractional bits, versus twelve in the
 * game. Compare with tolerance for the final log-scale rounding. */
static int scale(uint64_t n){
    n+=131072;
    int z=0;
    while(n>=262144){z+=256;n>>=1;}
    return z+(int)(n-131072)/512;
}
static void traffic(void){
    static uint64_t through[N],paths[N],load[N];
    static int d[N],order[N];
    for(int s=0;s<N;s++){
        for(int r=0;r<N;r++){d[r]=-1;paths[r]=0;load[r]=65536;}
        d[s]=0;paths[s]=1;order[0]=s;
        int n=1;
        for(int i=0;i<n;i++){
            int a=order[i];
            for(int j=0;j<degree[a];j++){
                int b=door[a][j];
                if(d[b]<0){d[b]=d[a]+1;order[n++]=b;}
                if(d[b]==d[a]+1)paths[b]+=paths[a];
            }
        }
        CHECK(n==N);
        for(int i=N-1;i>0;i--){
            int a=order[i];
            CHECK(paths[a]&&paths[a]<=UINT32_MAX);
            through[a]+=load[a]-65536;
            for(int j=0;j<degree[a];j++){
                int b=door[a][j];
                if(d[b]==d[a]-1)load[b]+=(load[a]*paths[b]+paths[a]/2)/paths[a];
            }
        }
    }
    int max=0;
    for(int r=0;r<N;r++)if(scale(through[r])>max)max=scale(through[r]);
    CHECK(max>0);
    for(int r=0;r<N;r++){
        int observed=readout(318,r),expected=(scale(through[r])*100+max/2)/max;
        CHECK(abs(observed-expected)<=1);
        if(degree[r]==1)CHECK(observed==0);
    }
}

static int target(int r,int shaft){
    if(shaft)return r>=512?r%32==0:r>=16&&(r-16)%31==0;
    if(r>=512)return night_site((r-512)/32)==r;
    int i=(r-16)%31;
    return r<16||i==1||i==16||i==23;
}
/* The triangle inequality for every edge plus a strict descending witness
 * to the selected endpoint proves each reported geodesic distance. */
static void routes(int shaft){
    int id=shaft?320:319,dm=shaft?321:327,sites=0;
    for(int r=0;r<N;r++){
        int a=readout(id,r),length=readout(dm,r);
        CHECK(a>=0&&a<N&&target(a,shaft)&&length>=0);
        if(target(r,shaft)){CHECK(!length&&a==r);sites++;continue;}
        int witness=0;
        for(int j=0;j<degree[r];j++){
            int b=door[r][j],alt=readout(dm,b)+walk_dm[r][j];
            CHECK(length<=alt);
            if(length==alt){
                CHECK(a<=readout(id,b));
                witness|=a==readout(id,b);
            }
        }
        CHECK(witness);
    }
    CHECK(sites==(shaft?64:112));
}

/* A room has only one way out exactly when removing a single passage
 * cuts it off from all the other shaft mouths. Check every such cut. */
static void exits(void){
    static int isolated[N],queue[N],seen[N];
    int generation=0,mask=0;
    for(int a=0;a<N;a++)for(int j=0;j<degree[a];j++){
        int b=door[a][j];
        if(a>b)continue;
        int n=0;generation++;
        for(int r=0;r<N;r++)if(target(r,1)){queue[n++]=r;seen[r]=generation;}
        for(int i=0;i<n;i++){
            int r=queue[i];
            for(int k=0;k<degree[r];k++){
                int t=door[r][k];
                if((r==a&&t==b)||(r==b&&t==a)||seen[t]==generation)continue;
                seen[t]=generation;queue[n++]=t;
            }
        }
        for(int r=0;r<N;r++)if(seen[r]!=generation)isolated[r]=1;
    }
    for(int r=0;r<N;r++){
        int n=readout(322,r);
        CHECK(n>=1&&n<=4&&n<=degree[r]);
        if(!target(r,1))CHECK((n==1)==isolated[r]);
        mask|=1<<n;
    }
    CHECK(mask==30);
}

static void sample(int mode){
    uint32_t h=digest();
    int (*book)[20]=survey[mode/2];
    for(int r=0;r<N;r++){
        for(int k=310;k<=329;k++){
            int v=readout(k,r);
            if(mode&1)CHECK(book[r][k-310]==v);
            else book[r][k-310]=v;
            if((k>310&&k<=318)||k==325||k==326)CHECK(v>=0&&v<=100);
        }
        CHECK(readout(310,r)==readout(244,r)&&readout(316,r)==readout(247,r));
        CHECK(readout(311,r)==readout(246,r)&&readout(312,r)==readout(245,r));
        CHECK(readout(328,r)<=readout(310,r)&&readout(329,r)>0);
        CHECK(readout(323,r)>0&&readout(324,r)>0);
    }
    CHECK(digest()==h);
}
static void lamp(void){
    /* Two parallel one-minute actions isolate the lamp from weather. */
    int n=encode();int before=R(4);CHECK(n>0&&R(0)==0&&R(106)<0);
    go(668);
    int temp=R(310),lit=R(311),door_temp=readout(310,16),door_light=readout(311,16);
    int distant=readout(311,2047),minute=R(3);
    CHECK(decode(n)==1&&R(4)==before);
    go(669);
    CHECK(R(3)==minute&&R(310)>temp&&R(311)>lit);
    CHECK(readout(310,16)>door_temp&&readout(311,16)>door_light);
    CHECK(readout(311,2047)==distant);
    CHECK(recall(before));sample(1);
    CHECK(recall(before+1)&&R(311)>lit);
    CHECK(decode(n)==1);sample(1);
}
static void switches(void){
    /* The seal forge is below ground on the Warm Wall's own circuit. */
    int n=encode(),forge=517;
    CHECK(readout(257,forge)==forge);
    go(668);
    int sound=readout(312,forge),lit=readout(311,forge),temp=readout(310,forge);
    int outside=readout(312,2047);
    CHECK(decode(n)==1);go(673);
    CHECK(readout(312,forge)<sound&&readout(311,forge)<lit&&readout(310,forge)<temp);
    CHECK(readout(312,2047)==outside);
    CHECK(decode(n)==1);go(TEST_HEAD);
    temp=readout(310,2047);
    int vapour=readout(313,2047),drying=readout(329,2047);
    CHECK(decode(n)==1);go(TEST_HEAD+2047);
    CHECK(readout(310,2047)<temp&&readout(313,2047)>vapour);
    CHECK(readout(329,2047)>drying);
    CHECK(decode(n)==1);sample(1);
}
static void history(void){
    int base=R(4);go(AWAY_BASE+96*60);
    int count=R(281);CHECK(count==384);
    uint32_t h=digest();sample(2);
    for(int i=0;i<count;i++){
        int r=round_step(i,2);
        CHECK(round_begin(i));
        CHECK(readout(310,r)==round_step(i,26)&&readout(311,r)==round_step(i,27));
        CHECK(readout(312,r)==round_step(i,28)&&readout(314,r)==round_step(i,11));
        memory_end();CHECK(digest()==h);
    }
    CHECK(recall(base-1)&&!R(280)&&R(310)==-1);
    CHECK(recall(base));sample(1);
    CHECK(recall(base+1)&&digest()==h);sample(3);
    int n=encode();CHECK(n>0&&decode(n)==1&&digest()==h);sample(3);
    CHECK(recall(base));sample(1);
}
int main(void){
    CHECK(new_game());
    FILE *f=fopen("extras/panel-bank/Two-Keys.whs","rb");CHECK(f);
    int n=(int)fread(savebuf(),1,SAVE_CAP,f);CHECK(!fclose(f)&&decode(n)==1);
    go(712);go(752);go(761);go(802);
    CHECK(!R(280)&&R(310)==-1);
    clock_t start=clock();go(806);
    long ms=(long)((clock()-start)*1000/CLOCKS_PER_SEC);
    CHECK(R(280)&&readout(310,-1)==-1&&readout(329,N)==-1);
    atlas();sample(0);traffic();routes(0);routes(1);exits();lamp();switches();history();
    printf("Fabric passed. 2048 rooms, all-pairs traffic, 112 landmarks, 64 shafts, exit cuts, lamp and 96-hour history. Survey startup %ld ms.\n",ms);
    return 0;
}
