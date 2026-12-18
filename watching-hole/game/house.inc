/* The House Key. A part has a single address. There is no separate bit
 * for "found" or "in use" that could disagree with that address.
 * Digit 4 means in the roll. The numbers 0..3 name the four benches.
 * The first six stages are a product of wax state and brass state.
 * Two histories converge only after both jobs have really been done. */
enum { HK_CODE=1980, HK_OPEN, HK_CHANGED, HK_LIFTS=1986, HK_TRIPS,
       HK_SCALE=625, HK_SITES=4, HK_ROLL=4 };
static const int hk_room[]={0,12,6,15};
static const int hk_unit[]={1,5,25,125};
static int hk_at(int r){
    for(int i=0;i<4;i++)if(hk_room[i]==r)return i;
    return -1;
}
static int hk_place(int v,int i){return v/hk_unit[i]%5;}
static int hk_hands(int v){
    int n=0;
    for(int i=0;i<4;i++)n+=hk_place(v,i)==HK_ROLL;
    return n;
}
static int hk_near(int v,int i,int s){
    int at=hk_place(v,i);
    return at==HK_ROLL||at==s;
}
static int hk_valid(int v){
    return v>=0&&v<9*HK_SCALE&&hk_hands(v)<=2&&
        (v/HK_SCALE!=8||hk_place(v,1)==0);
}
/* Pure rules for both the game and the guide. The numeric argument is
 * hypothetical. This function cannot read the world or grant anything. */
int key_try(int v,int s,int cmd){
    if(!hk_valid(v)||(unsigned)s>=4)return -1;
    int phase=v/HK_SCALE;
    if(cmd>=841&&cmd<=848){
        int i=(cmd-841)%4,from=hk_place(v,i);
        if(i==1&&phase==8)return -1;
        if(cmd<845){
            if(from!=s||hk_hands(v)>=2)return -1;
            return v+(HK_ROLL-from)*hk_unit[i];
        }
        if(from!=HK_ROLL)return -1;
        return v+(s-HK_ROLL)*hk_unit[i];
    }
    int wax=hk_near(v,0,s),blank=hk_near(v,1,s);
    switch(cmd){
    case 849:if(s==1&&wax&&(phase==0||phase==3))return v+HK_SCALE;break;
    case 850:if(s==0&&wax&&(phase==1||phase==4))return v+HK_SCALE;break;
    case 851:if(s==1&&blank&&phase<3)return v+3*HK_SCALE;break;
    case 852:if(s==2&&wax&&blank&&hk_near(v,3,s)&&phase==5)return v+HK_SCALE;break;
    case 853:if(s==3&&blank&&hk_near(v,2,s)&&phase==6)return v+HK_SCALE;break;
    case 854:if(!s&&blank&&phase==7)return v+HK_SCALE-hk_place(v,1)*5;break;
    }
    return -1;
}
static int hk_visible(const wh_world *w){
    return life_get(w,HK_OPEN)&&!(FLAGS(w)&CLOSED)&&!drawn_shutter(w);
}
static int hk_plates(const wh_world *w,int d){
    int a=16+d*31;
    return !!(w->state[a+5].object_bits&FOUND)+!!(w->state[a+21].object_bits&FOUND)
        +!!(w->state[a+30].object_bits&FOUND);
}
static int hk_evidence(const wh_world *w,int d){
    return (d==0)|(night_solved(w,d)?2:0)|(hk_plates(w,d)>=2?4:0);
}
static int hk_gate(int r){return r>=576&&r<2048&&(r-576)%96==0?(r-576)/96:-1;}
static int hk_read(const wh_world *w,int k,int i){
    if(k==340)return hk_visible(w);
    if(!hk_visible(w))return -1;
    int v=life_get(w,HK_CODE);
    switch(k){
    case 341:return v/HK_SCALE;
    case 342:return (unsigned)i<4?hk_place(v,i):-1;
    case 343:return hk_at(w->kasandra.room);
    case 344:return v;
    case 345:return (unsigned)i<16?hk_plates(w,i):-1;
    case 346:return (unsigned)i<16?hk_evidence(w,i):-1;
    case 347:return life_get(w,HK_OPEN);
    case 348:return (unsigned)i<4?(int)life_get(w,HK_CHANGED+i):-1;
    case 349:return hk_gate(w->kasandra.room);
    case 350:return life_get(w,HK_LIFTS);
    case 351:return life_get(w,HK_TRIPS);
    case 352:return (unsigned)i<4?hk_room[i]:-1;
    case 353:return (unsigned)i<16?576+i*96:-1;
    case 354:return hk_hands(v);
    }
    return -1;
}
static int hk_allowed(int cmd,int r){
    if(!bit(HOME)||bit(CLOSED)||drawn_shutter(&live))return 0;
    if(cmd==HOUSE)return r==0&&!life_get(&live,HK_OPEN);
    if(!hk_visible(&live))return 0;
    int v=life_get(&live,HK_CODE);
    if(cmd<855)return key_try(v,hk_at(r),cmd)>=0;
    if(v/HK_SCALE!=8)return 0;
    if(cmd==855)return hk_gate(r)>=0;
    return !r&&cmd>=856&&cmd<HOUSE_LIMIT&&hk_evidence(&live,cmd-856);
}
static const char *hk_act(int cmd){
    int r=live.kasandra.room;
    if(life_on(&live))life_set(HOURS_SCENE,0);
    if(gear(&live)&15)look(0);
    if(cmd==HOUSE){
        elapsed(1);
        life_set(HK_OPEN,total+1);
        life_set(HK_CODE,1+5*3+25*2);
        for(int i=0;i<4;i++)life_set(HK_CHANGED+i,total+1);
        return "There's a lift behind the blanket. My thumb settles in a hollow worn in the button. Someone else used to come home this way.";
    }
    if(cmd>=855){
        int d=cmd==855?hk_gate(r):cmd-856;
        int seen=life_get(&live,HK_LIFTS);
        elapsed(9+2*(d/4+d%4));
        life_set(HK_LIFTS,seen|(1<<d));life_set(HK_TRIPS,1+life_get(&live,HK_TRIPS));
        arrive(cmd==855?0:576+96*d);
        if(cmd==855)return "I pulled the cord once and counted the floors on my way home. I could smell the blanket before the door opened.";
        if(!seen)return "I kept my hand on the cord all the way down. There are beds here. A glass of water by each one, filled to exactly the same height.";
        if(seen&(1<<d))return "This time I stood well clear when the gate swung out. It went past the end of my nose with an inch to spare.";
        if(night_solved(&live,d))return "A strip of paper caught in the runner. I'd know that cramped writing anywhere. The other end of my letter came down here.";
        return "The two copper edges met in the middle. For a second I could read the name of the street through them.";
    }
    int v=life_get(&live,HK_CODE),next=key_try(v,hk_at(r),cmd);
    if(next<0){bad=1;return "";}
    int piece=cmd<=848?(cmd-841)%4:cmd<=850?0:1;
    elapsed(cmd<=848?1:cmd==853?12:4);
    life_set(HK_CODE,next);
    life_set(HK_CHANGED+piece,total+1);
    if(cmd<=848){
        if(cmd>=845){
            static const char *const leave[]={
              "I set it down paper side first. There's a little curl of wax on my cuff. It goes soft when I breathe on it.",
              "I lined the long edge up with a scratch in the bench. I'll know if it moves.",
              "I laid the file down teeth up. Then I thought of the next hand to feel along this bench in the dark. Teeth down.",
              "I left it flat. In the middle of the bench there's a little blue square of ceiling."};
            return leave[piece];
        }
        if(piece==1&&v/HK_SCALE==7)return "I could try it in every door between here and my bed. I know which one I want.";
        static const char *const take[]={
          "I left the paper on the back of the wax. When I warm it between my hands I can smell a birthday.",
          "A brass shape in the lining of my coat. I close my hand around it to keep it quiet.",
          "I folded the cloth twice over the teeth. It only takes one to pull a thread.",
          "Through the blue glass the little burns on my fingers disappear. I turn my hand over to see what else is missing."};
        return take[piece];
    }
    static const char *const work_lines[]={
      "The wax bends over the rim of the kettle. I'll have to keep it warm all the way to the lock.",
      "I pushed the wax under the tongue of the lock. It came out with four little hills and a long valley.",
      "I turned the blank over the flame. There you are. The first black thing in this place that doesn't reflect me.",
      "With the blue glass over the projector the hills stand out white. I scratched their edges through the soot.",
      "I stopped filing when I felt the last scratch disappear under my thumb. The key has a very ordinary weight. I was glad of that.",
      "I thought the word on the button was OUT. There's a worn letter on either side. ROUTE. I'll take it."};
    return work_lines[cmd-849];
}
