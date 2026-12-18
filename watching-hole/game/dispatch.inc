/* Eight balances likelihood of a reply within six hours, the uncertainty
   of that estimate, new sky, earlier visits and the cost of the journey.
   No observation is recorded for a recalled, uncompleted errand. */
static int launch(int n){
    int wish=evidence(T_WISH)-1,stars=evidence(T_LIGHT),best=-30000,goal=-1;
    routes(0,90,1);
    for(int r=1;r<512;r++){
        if(network_map[r].first<0||!known(r))continue;
        int d=circuit(r),prior=evidence(T_PRIOR+d),samples=(prior&255)+(prior>>8);
        int seen=(tint(&live,r)&127),times=evidence(T_TOTAL+d);
        int score=chance(prior)/2+42/(1+samples)+(wish==d?1000:0)+
            (!(stars&(1<<d))?130:0)+((tint(&live,r)&128)?0:24);
        score+=live.state[512+r].epoch>0?15:0;
        score-=network_map[r].cost/3+network_map[r].wet/6+
                (times>20?40:times*2)+(seen>15?15:seen);
        if(r==evidence(T_GOAL)-1)score-=36;
        if(score>best){best=score;goal=r;}
    }
    if(goal<0){bad=1;return 0;}
    wheel(T_TRIPS,evidence(T_TRIPS)+1);wheel(T_GOAL,goal+1);
    wheel(T_GATE,best+30000);wheel(T_MODE,OUTWARD);
    wheel(T_START,n+1);wheel(T_REPLY,0);wheel(T_WAIT,0);wheel(T_ARRIVAL,0);
    return goal;
}
static int short_count(int a){return a>32767?32767:a;}
/* The mouse moves first. Kas can choose to answer when she reaches the
   ticking box. The paper can only leave on the following hour. */
static void wind_mouse(int n,int16_t *v){
    int pos=evidence(T_ROOM),mode=evidence(T_MODE),flags=0,goal=evidence(T_GOAL)-1;
    v[74]=pos;v[87]=mode;
    if(mode==NEST&&evidence(T_REST))wheel(T_REST,evidence(T_REST)-1);
    else if(mode==NEST){
        goal=launch(n);flags=WIND;mode=OUTWARD;
    }
    int d=circuit(goal),finish=mode==OUTWARD?goal:0;
    int prior=evidence(T_PRIOR+d);
    v[91]=evidence(T_TOTAL+d);v[97]=chance(prior);v[98]=evidence(T_GATE)-30000;
    v[99]=prior&255;v[100]=(prior&255)+(prior>>8);
    v[88]=v[89]=0;
    if(mode!=READY&&mode!=NEST){
        if(!(flags&WIND))routes(pos,90,1);
        RouteNode route=network_map[finish];
        int next=route.first;
        if(next<0||next==pos||!path(pos,next)){bad=1;return;}
        v[88]=network_map[next].cost;v[89]=route.hops-1;
        wheel(T_ROOM,next);wheel(T_DISTANCE,evidence(T_DISTANCE)+1);
        flags|=ROLL;pos=next;
        if(damp(&live,pos)>=2){flags|=WATER_LINE;wheel(T_WET,evidence(T_WET)+1);}
        if(pos==finish){
            if(mode==OUTWARD){
                mode=READY;flags|=REACHED;wheel(T_ARRIVAL,n+1);
            }else{
                if(mode==CARRY){
                    flags|=UNWOUND;
                    wheel(T_HOME,evidence(T_HOME)+1);
                    wheel(T_TOTAL+d,v[91]+1);
                    update_counts(T_PRIOR+d,evidence(T_WAIT)<=6);
                    if(!(evidence(T_LIGHT)&(1<<d))){
                        flags|=NEW_LIGHT;wheel(T_LIGHT,evidence(T_LIGHT)|(1<<d));
                        wheel(T_FIRST+d,n+1);
                        if(evidence(T_LIGHT)==65535)flags|=ALL_LIT;
                    }
                }else flags|=CAME_BACK;
                /* With the lamp complete, give her a day of ordinary life
                   before winding again. A player may still wind it by hand. */
                if((flags&UNWOUND)&&evidence(T_LIGHT)==65535)wheel(T_REST,24);
                mode=NEST;
            }
            wheel(T_MODE,mode);
        }
    }
    if(mode==READY)wheel(T_WAIT,evidence(T_WAIT)+1);
    v[75]=pos;v[77]=goal;v[78]=flags;v[81]=d;v[82]=evidence(T_TRIPS);
    v[83]=damp(&live,pos);v[85]=evidence(T_START)-1;
    v[90]=tin_risk(pos);v[92]=short_count(n+1-v[85]);v[93]=last_mouse[pos];
    v[94]=evidence(T_POLICY);v[95]=!!(flags&NEW_LIGHT);v[96]=tint(&live,pos)&127;
    v[101]=short_count(evidence(T_WAIT));v[102]=evidence(T_ARRIVAL)-1;
    v[103]=evidence(T_FIRST+d)-1;
    update_counts(T_RAIN+4*circuit(pos)+rain_at(live.minute,circuit(pos)),v[83]>=2);
}
static void finish_mouse(int n,int16_t *v){
    int pos=v[75],mark=tint(&live,pos),flags=v[78];
    if(v[4]==TIN_LETTER){
        wheel(T_MODE,CARRY);wheel(T_REPLY,n+1);wheel(T_INK,evidence(T_INK)+1);
        mark|=128;flags|=ANSWERED;
    }
    if((mark&127)<127)mark++;
    set(1536+pos,WH_F_EPOCH,mark);
    if(pos==v[3])flags|=MET;
    if(pos==v[2]&&v[74]==v[3]&&pos!=v[3])flags|=PASSED;
    v[76]=evidence(T_MODE);v[78]=flags;v[79]=(int16_t)evidence(T_LIGHT);v[80]=evidence(T_HOME);
    v[84]=evidence(T_INK);v[86]=evidence(T_REPLY)-1;
    /* The chime has its own six exposures. Other activations are seen from
       the second camera only at narratively significant events. */
    if(v[4]!=KEYS){
        if(flags&ALL_LIT)v[29]=344;
        else if(flags&NEW_LIGHT)v[29]=(v[80]==1||(v[80]%2==0))?342:341;
        else if(flags&UNWOUND)v[29]=341;
        else if(flags&ANSWERED)v[29]=v[84]&1?339:340;
        else if(flags&WIND)v[29]=337;
        else if(flags&WATER_LINE)v[29]=343;
        else if(flags&REACHED)v[29]=338;
    }
    v[104]=evidence(CUT_CHOICE);v[105]=evidence(CUT_RETURNS);
    if(v[4]==LINGER&&v[17])v[29]=v[17]==2?344:342;
    last_mouse[pos]=n;
}
