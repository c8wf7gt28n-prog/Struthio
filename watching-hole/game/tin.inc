static int free_hours(void);
/* The Tin Mouse. Only its present mechanism and district statistics belong to
   the world. The two paths and the letters are indexed into the same journal. */
enum { TIN=1720, T_ROOM,T_MODE,T_GOAL,T_LIGHT,T_HOME,T_INK,T_WISH,T_POLICY,T_MISS,
    T_DISTANCE,T_WET,T_TRIPS,T_START,T_ARRIVAL,T_REPLY,T_WAIT,T_GATE,T_REST,T_FIRST=1740,
    T_PRIOR=1756,T_TOTAL=1772,T_RAIN=1788 };
enum { OUTWARD, READY, CARRY, NEST, RECALLING };
enum { WIND=1, ROLL=2, REACHED=4, ANSWERED=8, UNWOUND=16, NEW_LIGHT=32,
       ALL_LIT=64, CAME_BACK=128, WATER_LINE=256, PASSED=512, MET=1024 };
static int tin_on(void){return self(&live,TIN)!=0;}
static void wheel(int slot,int n){if(self(&live,slot)!=n)life_set(slot,(unsigned)n);}
#include "afterlight.inc"
static int tint(const wh_world *w,int room){return (int)w->state[1536+room].epoch;}
static int tin_read(const wh_world *w,int k,int r){
    if(!self(w,TIN)||drawn_shutter(w)||(FLAGS(w)&CLOSED))return k==201?0:-1;
    switch(k){
    case 201:return 1;
    case 202:return self(w,T_ROOM);
    case 203:return self(w,T_MODE);
    case 204:return self(w,T_GOAL)-1;
    case 205:return self(w,T_LIGHT);
    case 206:return self(w,T_HOME);
    case 207:return self(w,T_INK);
    case 208:return self(w,T_WISH)-1;
    case 209:return r>=0&&r<512?tint(w,r)&127:0;
    case 210:return self(w,T_START)?self(w,NDEC)+1-self(w,T_START):0;
    case 211:return self(w,TIN)-1;
    case 212:return self(w,T_POLICY);
    case 213:return self(w,T_MISS);
    case 214:{
        unsigned bits=0;
        for(int i=1;i<512;i++)if(w->state[i].memory>1)bits|=1u<<circuit(i);
        return (int)bits;}
    case 215:return r>=0&&r<512?tint(w,r)>>7:0;
    case 216:return self(w,T_DISTANCE);
    case 217:return self(w,T_WET);
    case 218:return self(w,T_TRIPS);
    case 219:return self(w,T_REST);
    case 220:return self(w,CUTS);
    case 221:return self(w,CUT_ERRORS);
    case 222:return self(w,CUT_CHOICE);
    case 223:return self(w,CUT_BASE)-1;
    case 224:return self(w,CUT_ATTEMPT)-1;
    case 225:return r>=0&&r<self(w,CUTS)?cut_star(w,r):-1;
    case 226:return self(w,CUT_RETURNS);
    case 227:return r>=0&&r<16?self(w,T_FIRST+r)-1:-1;
    default:return -1;
    }
}
static int tin_allowed(int c){
    if(c==761)return !tin_on()&&mind_on()==1&&self(&live,NDEC)<LIFE_CAP&&free_hours();
    if(!tin_on())return 0;
    if(c>=786||c==766||c==767)return cut_allowed(c);
    if(self(&live,NDEC)>=LIFE_CAP)return 0;
    if(c==762)return self(&live,T_WISH)>0;
    if(c==763)return self(&live,T_MODE)<=READY&&self(&live,T_ROOM)!=0;
    if(c==764)return 1;
    if(c==765)return self(&live,T_REST)>0;
    if(c>=770&&c<786)return self(&live,T_WISH)!=c-769&&(tin_read(&live,214,0)&(1<<(c-770)));
    return 0;
}
static const char *tin_act(int c){
    if(c>=786||c==766||c==767)return cut_action(c);
    if(c==761){
        wheel(TIN,self(&live,NDEC)+1);wheel(T_MODE,NEST);wheel(REWARDS+TIN_LETTER,32);
        life_set(HOURS_SCENE,337);
        return "Eight made it out of a tea caddy. When I turn the key I can still smell the leaves. She's left the price on the bottom.";
    }
    if(c==765){
        wheel(T_REST,0);return "I gave the key one long turn. Eight already had the paper cut to size. She'd even rounded off the corners.";
    }
    if(c==763){
        wheel(T_MODE,RECALLING);wheel(T_MISS,self(&live,T_MISS)+1);
        return "I tapped the short call on the pipe. The little feet went quiet for a moment. Now I can hear them coming back.";
    }
    if(c==764){
        wheel(T_POLICY,!self(&live,T_POLICY));
        return self(&live,T_POLICY)?"We took the long spring out. Now it counts doors. Eight made me let it go first so I wouldn't hold any open for it.":"Eight would rather wait a little longer and have the paper come back dry. She showed me what happens to a full stop in the rain.";
    }
    wheel(T_WISH,c==762?0:c-769);
    return c==762?"I rubbed the circle off the map and handed Eight the pencil. She can pick the next one.":"I ringed a district in pencil and held the map to the light. Eight can see it from the other side.";
}
static int tin_risk(int r){
    int row=FORECASTS+4*circuit(r)+rain_at(live.minute,circuit(r));
    /* A separate rain log. A dry meeting place can still have a dangerous approach. */
    int t=evidence(T_RAIN+row-FORECASTS);
    return (2*chance(t)+chance(evidence(row)))/3;
}
static int tin_cost(int r,int kind,int wet){
    if(self(&live,T_POLICY))return 10;
    return 8+wet/6+3*damp(&live,r)+(kind==WH_EDGE_LADDER?5:0)
        +(floor_water(&live,r)==2?4:0)-(tint(&live,r)?2:0);
}
