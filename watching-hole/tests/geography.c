/* Independent graph and drainage checks for the fixed survey. Compile with
 * world/src/world.c, -Iworld/include -Igame -Ibuild and the expanded atlas.
 * The checks build the atlas themselves, so they stay on even under NDEBUG. */
#undef NDEBUG
#include <assert.h>
#include <stdio.h>
#include "atlas.h"
#include "geography.inc"

enum { N=2048 };
static wh_world atlas;
static int adj[N][8], degree[N], steps[N], pending[N], upstream[N], farthest[N];

/* Ignore the direct passage to test for a detour without Tarjan's method. */
static void walk(int start,int avoid){
    for(int i=0;i<N;i++)steps[i]=-1;
    steps[start]=0;
    pending[0]=start;
    int n=1;
    for(int i=0;i<n;i++){
        int a=pending[i];
        for(int j=0;j<degree[a];j++){
            int b=adj[a][j];
            if(steps[b]>=0||(a==start&&b==avoid))continue;
            steps[b]=steps[a]+1;
            pending[n++]=b;
        }
    }
}

int main(void){
    assert(geo_street(0,8,0)==-1&&geo(235,0)==-1);
    assert(!wh_layout(&atlas));
    geography_init(&atlas);
    assert(geo_street(0,-1,0)==-1&&geo_street(N,0,2)==-1);
    assert(geo(231,-1)==-1&&geo(259,N)==-1);
    for(unsigned i=0;i<atlas.edge_count;i++){
        const wh_edge *e=&atlas.edge[i];
        if(e->open&&e->kind<=WH_EDGE_LIFT){
            assert(degree[e->from]<8);
            adj[e->from][degree[e->from]++]=e->to;
        }
    }
    int outlets=0,bridges=0,passages=0;
    int bottom[4]={9999,9999,9999,9999},top[4]={-9999,-9999,-9999,-9999};
    unsigned materials=0,uses=0;
    for(int r=0;r<N;r++){
        int d=r<16?r:r<512?(r-16)/31:(r-512)/96;
        int tier=r<512?0:1+(r-512)/32%3;
        assert(geo(231,r)==d&&geo(232,r)==tier);
        int row=d/4,x=100*(row%2?3-d%4:d%4),y=100*row;
        if(r>=16){
            int site=r<512?(r-16)%31:r%32,width=r<512?6:8;
            x+=(site%width+1)*10;
            y+=(site/width+1)*10;
        }
        assert(geo(233,r)==x&&geo(234,r)==y);
        int h=geo(235,r);
        if(h>top[tier])top[tier]=h;
        if(h<bottom[tier])bottom[tier]=h;
        assert(geo(240,r)==degree[r]&&geo(254,r)>=0&&geo(254,r)<=100);
        assert((unsigned)geo(248,r)<8&&(unsigned)geo(256,r)<16);
        materials|=1u<<geo(248,r);
        uses|=1u<<geo(256,r);
        walk(r,-1);
        int shaft=N,machine=-1;
        for(int b=0;b<N;b++){
            assert(steps[b]>=0);
            assert((geo_street(r,b,0)>0)==(steps[b]==1));
            if((b>=512?b%32==0:b>=16&&(b-16)%31==0)&&steps[b]<shaft)shaft=steps[b];
            if(geo(257,b)==b&&(machine<0||steps[b]<steps[machine]))machine=b;
        }
        assert(geo(251,r)==steps[0]&&geo(255,r)==shaft);
        assert(machine>=0&&geo(257,r)==machine&&geo(262,r)==steps[machine]);
        int mask=0,count=0;
        for(int j=0;j<degree[r];j++){
            int b=adj[r][j],length=geo_street(r,b,0);
            int dx=100*(geo(233,b)-geo(233,r)),dy=100*(geo(234,b)-geo(234,r));
            int dz=geo(235,b)-geo(235,r);
            long long square=1LL*dx*dx+1LL*dy*dy+1LL*dz*dz;
            assert(1LL*(10*length-5)*(10*length-5)<=square);
            assert(1LL*(10*length+5)*(10*length+5)>square);
            assert(geo_street(r,b,3)==dz);
            int dir=geo_street(r,b,6),reverse=geo_street(b,r,6);
            assert(dir>0&&dir<=32&&!(dir&(dir-1)));
            assert(reverse==(dir==1?4:dir==2?8:dir==4?1:dir==8?2:dir==16?32:16));
            mask|=dir;
            walk(r,b);
            int bridge=steps[b]<0;
            assert(bridge==geo_street(r,b,2));
            count+=bridge;
        }
        assert(mask==geo(253,r)&&count==geo(239,r));
        bridges+=count;
        passages+=degree[r];
        int distance=0;
        for(int a=r;;){
            upstream[a]++;
            if(distance>farthest[a])farthest[a]=distance;
            int b=geo(236,a);
            if(b==-1){
                assert(a==512+96*d+64);
                if(!distance)outlets++;
                break;
            }
            assert(geo(231,b)==d&&geo_street(a,b,0)>0);
            int drop=geo(235,a)-geo(235,b);
            if(geo(232,a)==geo(232,b))assert(drop>=4&&drop<=16);
            else assert(drop>=400&&drop<=800);
            a=b;
            distance++;
            assert(distance<=127);
        }
        assert(distance==geo(237,r));
    }
    for(int r=0;r<N;r++){
        assert(upstream[r]==geo(238,r));
        int a=geo(259,r);
        for(int j=0;j<farthest[r];j++)a=geo(236,a);
        assert(a==r);
    }
    for(int i=1;i<=3;i++)assert(top[i]<bottom[i-1]);
    assert(uses==65535&&materials==255);
    assert(outlets==16&&passages==4770);
    geography_init(&atlas);
    for(int r=0;r<N;r++)assert(geo(238,r)==upstream[r]&&geo(240,r)==degree[r]);
    printf("%d rooms, %d passages, %d bridges, %d outfalls. Height %d..%d cm.\n",
           N,passages/2,bridges/2,outlets,bottom[3],top[0]);
    return 0;
}
