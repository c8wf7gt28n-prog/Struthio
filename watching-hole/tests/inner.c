/* Inner Life, black-box journey tests. All changes are commands on a real
 * tape. Answers are inferred from the photographs and material origins. */
#include "game.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { OPEN_BOOK=INNER, QUIET=884, STEP=814, ITEMS=6, ROOMS=2048,
       DAY=96, DURATION=10*DAY, BOOK_LIMIT=24576 };
#define R(k) readout((k),0)
#define CHECK(test) do{if(!(test)){fprintf(stderr, \
    "Inner life L%d, turn %d, quarter %d, stage %d, prompt %d: %s\n", \
    __LINE__,R(4),R(281),R(362),R(366),#test);exit(1);}}while(0)
static int opening,desk,prior;
static unsigned accepted;
static void go(int cmd){
    int old=R(4);
    if(!allowed(cmd))fprintf(stderr,"Expected command %d\n",cmd);
    CHECK(allowed(cmd)&&play(cmd)==1&&R(4)==old+1&&R(5)==R(4));
    CHECK(readout(20,old+1)==cmd);
    accepted++;
}
static void reject(int cmd){
    int turn=R(4),last=R(5),events=R(6);
    uint32_t h=digest();
    CHECK(!allowed(cmd)&&!play(cmd));
    CHECK(h==digest()&&R(4)==turn&&R(5)==last&&R(6)==events);
}
static int room(int r){return (unsigned)r<ROOMS;}
static int pct(int v){return (unsigned)v<=100;}
static void hidden(void){
    CHECK(!R(360));
    for(int k=361;k<=422;k++)CHECK(R(k)==-1);
    for(int c=OPEN_BOOK;c<=QUIET;c++)CHECK(!allowed(c));
}
static void launch(int lag){
    FILE *f=fopen("extras/panel-bank/The-Night-Rounds.whs","rb");
    CHECK(f);
    int size=(int)fread(savebuf(),1,SAVE_CAP,f);
    CHECK(!fclose(f)&&savebuf()[3]==14&&decode(size)==1);
    CHECK(!R(360)&&R(280)&&R(282)&&!R(281));
    if(lag)go(AWAY_BASE+15*lag);
    prior=R(281);
    CHECK(prior==lag);
    go(OPEN_BOOK);opening=R(4);desk=R(363);
    CHECK(R(360)&&R(361)==opening&&!R(362)&&room(desk)&&!R(364));
    CHECK(!R(366)&&!R(367)&&!R(372));
    CHECK(encode()==16+2*opening&&savebuf()[3]==16);
    for(int c=OPEN_BOOK;c<=QUIET;c++)reject(c);
    for(int k=380;k<=388;k++)CHECK(readout(k,-1)==-1&&readout(k,ROOMS)==-1);
    for(int k=390;k<=398;k++)CHECK(readout(k,-1)==-1&&readout(k,ROOMS)==-1);
    for(int k=400;k<=409;k++)CHECK(readout(k,-1)==-1&&readout(k,ITEMS)==-1);
}
static void ledger(void){
    int held=-1,used=0,steps=R(364);
    CHECK(R(360)&&R(361)==opening&&R(363)==desk&&steps==R(281)-prior);
    CHECK(R(365)==-1||room(R(365)));
    for(int i=0;i<ITEMS;i++){
        int origin=readout(400,i),place=readout(401,i),state=readout(402,i);
        int found=readout(403,i),fixed=readout(404,i);
        CHECK((unsigned)state<=2);
        if(!state){
            for(int k=400;k<=409;k++)if(k!=402)CHECK(readout(k,i)==-1);
            continue;
        }
        CHECK(room(origin)&&room(place));
        CHECK(pct(readout(405,i))&&readout(406,i)>0&&pct(readout(407,i)));
        CHECK(found>prior&&found<=R(281)&&round_step(found-1,2)==origin);
        CHECK(readout(409,i)==round_step(found-1,0));
        CHECK(readout(406,i)==1+(fixed?fixed:R(281))-found);
        CHECK((unsigned)readout(408,i)<10000);
        if(state==1){
            CHECK(held<0&&place==R(0)&&fixed<=0);
            held=i;
        }else{
            CHECK(place==desk&&fixed>=found&&fixed<=R(281));
            CHECK(round_step(fixed-1,2)==desk);
            used++;
        }
    }
    CHECK(held==R(379)&&used==R(362));
    CHECK((unsigned)R(366)<=3&&(unsigned)R(371)<4&&(unsigned)R(372)<=2);
    CHECK(R(367)==R(368)+R(369)+R(370)+!!R(366));
    int sum=0;
    for(int i=0;i<4;i++){
        int p=readout(373,i);
        CHECK((unsigned)p<=10000&&p<=readout(373,R(371)));
        sum+=p;
    }
    CHECK(sum==10000);
    if(R(372))CHECK(used==ITEMS);
    CHECK(R(418)==prior);
    if(R(366))CHECK(R(377)+R(281)-R(378)==64);
}
/* Recover the model from the public footfalls. Check each observation
 * against the last known one, including the projected depth before seeing
 * the room. The extra columns must not leak into earlier patrols. */
static void trace(void){
    int previous[ROOMS]={0},seen[ROOMS]={0},installed=0,carrying=-1;
    int questions=0,expired=0,misses=0,decision=0,jobs=0,fixtures[3]={-1,-1,-1};
    if(prior)for(int k=32;k<40;k++)CHECK(round_step(prior-1,k)==-1);
    for(int i=prior;i<R(281);i++){
        int r=round_step(i,2),event=round_step(i,32),piece=round_step(i,33);
        int marks=round_step(i,39),old=previous[r]-1;
        int water=round_step(i,10),prior_mm=round_step(old,10);
        int prediction=round_step(i,38),warp=round_step(i,36);
        CHECK(round_step(i,40)==-1&&pct(warp)&&(unsigned)event<=7);
        CHECK(round_step(i,35)==prior_mm&&round_step(i,37)==round_step(old,36));
        int regional=12+5*readout(254,r)+(readout(232,r)==3?18:0);
        int h=15+4*(seen[r]>15?15:seen[r]);
        int age=old<0?0:(round_step(i,0)-round_step(old,0))/60;
        int weight=old<0?0:h*100/(h+age);
        CHECK(prediction==(regional*100+weight*(prior_mm-regional)+50)/100);
        CHECK((marks&1)==(old>=0&&abs(water-prior_mm)>24));
        misses+=marks&1;
        questions+=!!(marks&4);expired+=!!(marks&2);
        if(event==1){
            CHECK((unsigned)piece<ITEMS&&carrying<0&&readout(403,piece)==i+1);
            CHECK(r==readout(400,piece));
            carrying=piece;
        }else if(event==2){
            CHECK(carrying>=0&&piece==carrying&&readout(404,piece)==i+1&&r==desk);
            carrying=-1;installed++;
        }else{
            CHECK(piece==carrying);
            if(event==3){CHECK(installed==ITEMS&&!decision&&r==7);decision=1;}
            if(event>=4){
                CHECK(decision);
                if(event<7)fixtures[event-4]=r;
                else CHECK(r==desk);
                jobs++;
            }
        }
        CHECK(round_step(i,34)==installed);
        CHECK(!!(marks&4)==((event==2&&!(installed%2))||event==7));
        previous[r]=i+1;seen[r]++;
    }
    CHECK(questions==R(367)&&expired<=R(370)&&misses==R(415));
    CHECK(installed==R(362)&&carrying==R(379)&&decision==!!R(372)&&jobs==R(411));
    for(int k=0;k<3;k++)CHECK(R(412+k)==fixtures[k]);
}
static void survey(void){
    trace();
    int known=0,last[ROOMS]={0},counts[ROOMS]={0};
    for(int i=prior;i<R(281);i++){
        int r=round_step(i,2),a=round_step(i,1);
        CHECK(room(r)&&room(a)&&(r==a||street(a,r,0)>0));
        if(i>prior)CHECK(round_step(i-1,2)==a);
        last[r]=i+1;counts[r]++;
    }
    for(int r=0;r<ROOMS;r++){
        int mm=readout(380,r),age=readout(382,r),n=readout(386,r);
        CHECK(pct(readout(381,r))&&pct(readout(383,r))&&pct(readout(388,r)));
        CHECK((unsigned)readout(384,r)<=800&&abs(readout(385,r))<=100);
        CHECK((unsigned)n<=255&&readout(387,r)==forecast(r,0));
        if(last[r]){
            CHECK(n>0&&mm==round_step(last[r]-1,10));
            CHECK(age==R(3)-round_step(last[r]-1,0));
            CHECK(n==(counts[r]>255?255:counts[r]));
            CHECK(readout(388,r)==round_step(last[r]-1,36));
        }
        if(n){CHECK(age>=0&&(unsigned)mm<=800);known++;}
        else CHECK(mm==-1&&age==-1);
        for(int k=390;k<=395;k++)if(k!=393)CHECK(pct(readout(k,r)));
        int source=readout(393,r),stain=readout(398,r);
        CHECK(source==-1||(room(source)&&source!=r&&readout(236,source)==r));
        CHECK(stain>=-1&&stain<R(281));
        CHECK(readout(396,r)==(stain<0?-1:R(3)-round_step(stain,0)));
    }
    CHECK(known==R(389));
}
/* Alter a catchment after she has walked out. The instrument should pick up
 * the flood immediately and the next joint a quarter-hour later. Her pencil
 * record must remain unchanged across both measurements. */
static void stale_note(void){
    launch(0);go(817);
    int upstream=-1;
    for(int i=R(281)-1;i>=0;i--){
        int a=round_step(i,2);
        if(a!=R(0)&&readout(236,a)>=0&&readout(380,a)<90){upstream=a;break;}
    }
    CHECK(room(upstream));
    int r=upstream,down=readout(236,r),mm=readout(380,r),then=R(4);
    int age=readout(382,r),minute=R(3),fidelity=readout(381,r);
    uint32_t dry=digest();
    go(TEST_HEAD+r);
    CHECK(readout(387,r)>mm&&readout(380,r)==mm);
    go(803);
    CHECK(readout(394,down)>0&&readout(380,r)==mm);
    for(int i=0;i<4;i++)go(805);
    CHECK(readout(380,r)==mm&&readout(382,r)==age+R(3)-minute);
    CHECK(readout(381,r)<fidelity&&R(364)==DAY);
    CHECK(recall(then)&&digest()==dry&&readout(382,r)==age);
    CHECK(recall(R(5)));survey();
}
static void private_visit(void){
    launch(0);
    go(807);
    for(int c=740;c<=744;c++)go(c);
    int closed=R(4);CHECK(R(154));hidden();reject(QUIET);
    go(746);
    CHECK(!R(154)&&R(360));
    CHECK(recall(closed));hidden();
    CHECK(recall(R(5)));ledger();
}
static void stamp_crc(int n){
    uint8_t *p=savebuf();uint32_t v=UINT32_MAX;
    for(int i=0;i<n-4;i++){
        v^=p[i];
        for(int j=0;j<8;j++)v=(v>>1)^(0xedb88320u&(0u-(v&1)));
    }
    v=~v;
    for(int j=0;j<4;j++)p[n-4+j]=(uint8_t)(v>>(8*j));
}
static void replay(void){
    uint32_t h=digest();
    int end=R(5),bytes=encode(),steps=R(364);
    uint8_t tape[SAVE_CAP];
    CHECK(bytes==16+2*end&&savebuf()[3]==16);
    memcpy(tape,savebuf(),(size_t)bytes);
    CHECK(recall(opening-1));hidden();
    uint32_t before=digest();
    for(int bad=0;bad<4;bad++){
        CHECK(encode()==bytes&&!memcmp(savebuf(),tape,(size_t)bytes));
        if(!bad)savebuf()[3]=15;
        else if(bad==1)savebuf()[8]^=1;
        else if(bad==2){
            /* A legacy prefix cannot cover the first new action. */
            savebuf()[6]=(uint8_t)opening;savebuf()[7]=(uint8_t)(opening>>8);
        }else savebuf()[bytes-1]^=1;
        if(bad<3)stamp_crc(bytes);
        CHECK(!decode(bytes)&&R(4)==opening-1&&digest()==before);
        hidden();
    }
    CHECK(encode()==bytes&&decode(bytes)==1&&R(4)==end&&digest()==h&&R(364)==steps);
    CHECK(encode()==bytes&&!memcmp(savebuf(),tape,(size_t)bytes));
    ledger();survey();
}
static int answer(void){
    int q=R(366);
    CHECK(q&&R(377)>0);
    if(q==1){CHECK(R(376)>=1&&R(376)<=3);return R(376);}
    int i=R(375),correct=0;
    CHECK((unsigned)i<ITEMS&&readout(402,i)==2);
    for(int j=0;j<3;j++){
        int r=readout(374,j),card=readout(420,j);
        CHECK(room(r)&&(unsigned)card<ITEMS&&readout(402,card)==2);
        CHECK(readout(400,card)==r);
        for(int k=0;k<j;k++)CHECK(readout(374,k)!=r);
        if(r==readout(400,i))correct=1+j;
    }
    CHECK(correct);return correct;
}
/* Verify the four probabilities against an independent, transposed
 * likelihood table. The last cell collects integer rounding remainders. */
static void update(const int old[4],int kind,int choice){
    static const int like[4][6]={
        {85,11,4,10,25,65},{30,28,42,15,22,63},
        {58,23,19,34,40,26},{82,9,9,89,7,4}};
    int column=(kind==1?0:3)+choice;
    int64_t weight[4],total=0;
    for(int i=0;i<4;i++){
        weight[i]=(old[i]*49+2500)*like[i][column];
        total+=weight[i];
    }
    int rest=10000;
    for(int i=0;i<3;i++){
        int expected=(int)(weight[i]*10000/total);
        CHECK(readout(373,i)==expected);
        rest-=expected;
    }
    CHECK(readout(373,3)==rest&&R(416)==choice+1);
}
static int due[4];
static int branch(int choice){
    launch(0);
    int first=0,count=0;
    uint32_t saved=0;
    for(int s=0;s<DURATION*2&&!R(372);s++){
        go(STEP);ledger();
        if(!R(366))continue;
        int response=answer(),t=R(4),kind=R(366);
        if(!choice){CHECK(count<3&&kind==count+1);due[count]=R(364);}
        uint32_t question=digest();
        if(!first){first=t;saved=question;}
        if(choice==1)response=response%3+1;
        if(choice==2)response=4;
        for(int c=881;c<=884;c++)CHECK(allowed(c));
        int old[4];
        for(int j=0;j<4;j++)old[j]=readout(373,j);
        go(880+response);count++;
        CHECK(!R(366)&&R(368+choice)==count);
        update(old,kind,choice);
        for(int c=881;c<=884;c++)reject(c);
        CHECK(recall(t)&&digest()==question&&R(366)==kind);
        reject(881);reject(QUIET);
        CHECK(recall(t+1)&&!R(366));ledger();
    }
    CHECK(count>=3&&R(372)&&R(362)==ITEMS);
    int verdict=R(372);
    if(!choice)due[3]=R(364);
    printf("Inner branch %d, %d answers, decision %d at step %d, %d rooms.\n",
            choice,count,verdict,R(364),R(389));
    CHECK(recall(first)&&R(366)&&!R(372)&&digest()==saved);
    CHECK(recall(R(5)));survey();
    if(!choice)replay();
    return verdict;
}
/* All 3^3 semantic response patterns on the same initial save. The cards
 * and intended reply can change between trials. Only the timestamps are
 * borrowed from the first playthrough. */
static void patterns(void){
    int hinge=0,seal=0,threshold=0;
    for(int code=0;code<27;code++){
        launch(0);
        int policy=code;
        for(int q=0;q<3;q++){
            CHECK(due[q]>R(364));
            go(AWAY_BASE+15*(due[q]-R(364)));
            CHECK(R(366)==q+1&&!R(372));
            int choice=policy%3,reply=answer(),old[4];
            policy/=3;
            if(choice==1)reply=reply%3+1;
            if(choice==2)reply=4;
            for(int j=0;j<4;j++)old[j]=readout(373,j);
            go(OPEN_BOOK+reply);update(old,q+1,choice);
        }
        CHECK(!R(372)&&R(367)==3&&R(368)+R(369)+R(370)==3);
        int decision=R(368)>=2&&readout(373,3)>=3000?1:2;
        go(AWAY_BASE+15*(due[3]-R(364)));
        CHECK(R(372)==decision&&R(0)==7&&R(362)==ITEMS);
        if(decision==1)hinge++;
        else {seal++;threshold+=R(368)>=2;}
    }
    CHECK(hinge&&seal&&threshold);
    printf("Observer matrix, 27 patterns, %d hinges kept, %d doors sealed, %d two-correct seals.\n",
           hinge,seal,threshold);
}
static void moment(int i){
    uint32_t h=digest();int t=R(4);
    CHECK(round_begin(i)&&R(281)==i+1&&round_step(i+1,0)==-1);
    CHECK(!allowed(OPEN_BOOK)&&!allowed(STEP)&&!allowed(QUIET));
    if(i<prior)hidden();
    else {ledger();CHECK(readout(380,R(0))==round_step(i,10));}
    memory_end();CHECK(digest()==h&&R(4)==t);
}
static void compare_absences(void){
    static int record[DURATION][40],rooms[ROOMS][19],pieces[ITEMS][10],status[20];
    launch(0);go(AWAY_BASE+DURATION*15);ledger();survey();
    CHECK(R(364)==DURATION&&R(370)>0);
    for(int i=0;i<DURATION;i++)for(int k=0;k<40;k++)record[i][k]=round_step(i,k);
    for(int i=0;i<ROOMS;i++)for(int k=0;k<19;k++)rooms[i][k]=readout(380+k,i);
    for(int j=0;j<ITEMS;j++)for(int k=0;k<10;k++)pieces[j][k]=readout(400+k,j);
    for(int k=0;k<20;k++)status[k]=R(360+k);
    launch(0);
    int remaining=DURATION*15;
    for(int q=0;remaining;q++){
        int n=1+(q*83)%131;
        if(n>remaining)n=remaining;
        go(AWAY_BASE+n);remaining-=n;
    }
    ledger();survey();
    for(int i=0;i<DURATION;i++)for(int k=0;k<40;k++)
        if(k!=17)CHECK(record[i][k]==round_step(i,k)); /* Turn boundaries differ. */
    for(int i=0;i<ROOMS;i++)for(int k=0;k<19;k++)CHECK(rooms[i][k]==readout(380+k,i));
    for(int j=0;j<ITEMS;j++)for(int k=0;k<10;k++)CHECK(pieces[j][k]==readout(400+k,j));
    for(int k=0;k<20;k++)CHECK(status[k]==R(360+k));
}
static void long_run(void){
    launch(0);
    go(AWAY_BASE+AWAY_MAX);ledger();survey();
    CHECK(R(364)==AWAY_MAX/15&&R(362)==6&&R(372));
    int t=R(4);uint32_t h=digest();
    for(int j=1;j<9;j++)go(AWAY_BASE+AWAY_MAX);
    CHECK(R(281)==BOOK_LIMIT&&!R(282)&&!allowed(STEP));
    CHECK(R(411)>4&&R(415)>0&&R(367)>3&&R(370)>3);
    ledger();survey();
    moment(BOOK_LIMIT-1);moment(1023);moment(1024);moment(0);
    int seen=R(389),events=R(6);
    CHECK(recall(t)&&digest()==h);ledger();
    CHECK(recall(R(5)));
    printf("Inner long run, %d quarter hours, %d remembered addresses, %d events.\n",
        BOOK_LIMIT,seen,events);
}
int main(void){
    CHECK(new_game());hidden();
    private_visit();stale_note();
    launch(DAY);go(817);ledger();moment(DAY-1);moment(DAY);moment(DAY*2-1);
    int correct=branch(0),wrong=branch(1),quiet=branch(2);
    CHECK(correct!=wrong||correct!=quiet);
    patterns();compare_absences();long_run();
    printf("Inner Life passed. %u accepted commands, split time, three replies, two decisions, history, shutter and v16 replay.\n",accepted);
    return 0;
}
