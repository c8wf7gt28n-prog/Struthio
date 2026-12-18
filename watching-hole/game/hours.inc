/* Only the late game can start these clocks. Nothing moves under historical
 * cursors. Every derived reading is a pure function of the restored world. */
static int drawn_shutter(const wh_world *w){return visits_read(w,154,0);}
static int site_for(int r){return r<16?1:(r-16)%31+2;}
static int routine(const wh_world *w,int r){
    if(w->kasandra.room!=r)return 0;
    if(!r&&visits_read(w,152,0))return 5;
    if(here_bed(w,r)&&(daylight(w->minute)==1||w->minute%120<35))return 4;
    if(life_get(w,PROJECT)==(unsigned)(r+1))return 2;
    if(!daylight(w->minute)&&(r==0||r==12))return 1;
    if(moth_count(w,r)>=2)return 5;
    return w->minute/45%3==0?3:0;
}
static int hours_plate(const wh_world *w){
    int r=w->kasandra.room,insert=life_get(w,HOURS_SCENE);
    if(drawn_shutter(w))return 318;
    if(insert)return insert;
    if(!r)return visits_read(w,151,0);
    if(r==140){
        int s=shoot(here_bed(w,140));
        return 321+(s?s-1:0);
    }
    return -1;
}
static int plot_count(const wh_world *w){
    int n=0;for(int d=0;d<16;d++)n+=!!bed(w,d);
    return n;
}
static int hours_read(const wh_world *w,int key,int r){
    if(key>=150&&key<=169)return visits_read(w,key,r);
    if(!life_on(w)){
        if(key==141||key==144||key==145||key==148||key==173)return -1;
        return 0;
    }
    switch(key){
    case 120:return 1;
    case 121:return sky(w);
    case 123:return daylight(w->minute);
    case 131:return 90-(w->minute%90);
    case 132:return (int)time_alive(w);
    case 140:return life_get(w,PIPS);
    case 141:return hours_plate(w);
    case 142:return life_get(w,FRUIT);
    case 143:return plot_count(w);
    case 144:return (int)life_get(w,PROJECT)-1;
    case 145:return (int)life_get(w,LAST_JOB)-1;
    case 146:return life_get(w,JOB_MINS);
    case 147:return life_get(w,JOB_DONE);
    case 148:return (int)life_get(w,LAST_STUDY)-1;
    case 149:return life_get(w,PICKED);
    case 171:return life_get(w,CARE_MODE);
    }
    if(r<0||r>=512)return -1;
    unsigned b=here_bed(w,r);
    switch(key){
    case 122:return damp(w,r);
    case 124:return shift_at(w,r);
    case 125:return moth_count(w,r);
    case 126:return minerals(w,r);
    case 127:return pan(w,r);
    case 128:return mended(w,r);
    case 129:return shoot(b);
    case 130:return rain_at(w->minute,circuit(r));
    case 133:return ripe(b);
    case 134:return points(b);
    case 135:return !!(b&DRIP);
    case 136:return !!(b&POLLEN);
    case 137:return !!(b&GATHERED);
    case 138:return cause_here(w,r);
    case 139:return notes_at(w,r);
    case 170:return routine(w,r);
    case 172:return (w->state[circuit(r)].door>>3)==2?2:damp(w,r)==3?1:0;
    case 173:return bedsite(bed(w,circuit(r)),circuit(r));
    case 174:return 90-(int)((w->minute+4320-23*circuit(r))%90u);
    case 175:return shift_at(w,r)==0&&rain_at(w->minute,circuit(r))==3&&!mended(w,r);
    }
    return -1;
}
const char *note_at(int r,int cause){
    const wh_world *w=current();
    if(!life_on(w)||drawn_shutter(w)||r<0||r>=512||cause<0||cause>5||!(notes_at(w,r)&(1u<<cause)))return "";
    return field_note(w,r,cause);
}
static void mend(int r){
    set(512+r,WH_F_OBJECT_BITS,live.state[512+r].object_bits|(1u<<19));
}
static void install_pan(int r){
    unsigned stamp=live.minute/5u;
    life_set(1024+r,(stamp&0x7fffffu)+1u);
    if(stamp>>23)set(512+r,WH_F_OBJECT_BITS,live.state[512+r].object_bits|((stamp>>23)<<26));
}
static int hours_allowed(int c,int r){
    if(!bit(HOME)||bit(CLOSED))return 0;
    if(c==712)return !life_on(&live)&&r<512;
    if(!life_on(&live))return 0;
    if(c>=740)return visits_allowed(c,r);
    if(r>=512||drawn_shutter(&live))return 0;
    int d=circuit(r),cup=pan(&live,r);
    unsigned b=here_bed(&live,r),p=life_get(&live,PIPS);
    switch(c){
    case 713:case 714:case 715:case 716:case 721:case 732:case 733:return 1;
    case 717:return !cup;
    case 718:return cup&&cup<3&&(floor_water(&live,r)||damp(&live,r)>=2);
    case 719:return mended(&live,r)&&!b;
    case 720:return !mended(&live,r);
    case 722:return r==140&&!(p&1);
    case 723:return !bed(&live,d)&&(r==140?(p&1):d!=4&&(p&128));
    case 724:return b&&!(b&DRIP)&&cup>=2;
    case 725:return b&&points(b)>=10&&!(b&GATHERED)&&(!(b&POLLEN)||!(p&64))&&
           (lamp_at(&live)==r||(live.state[r].damage&3)==2);
    case 726:return ripe(b);
    case 727:return !r&&life_get(&live,FRUIT)&&visits_read(&live,152,0)&&
            (prior_rules||!cup_load(&live).pear);
    case 728:return (b&GATHERED)!=0;
    case 729:return (gear(&live)&15)!=13||life_get(&live,HOURS_SCENE);
    case 730:return !life_get(&live,PROJECT)&&(!mended(&live,r)||!cup||!(notes_at(&live,r)&(1u<<cause_here(&live,r))));
    case 731:return !!life_get(&live,PROJECT);
    case 734:return b&&lamp_at(&live)!=r&&(live.state[r].damage&3)!=2;
    case 735:return b&&(live.state[circuit(r)].door&27)!=0;
    default:return 0;
    }
}
static const char *hours_act(int c){
    const int r=live.kasandra.room,d=circuit(r);
    unsigned b=here_bed(&live,r);
    if(c==712){
        elapsed(1);
        gear_write(gear(&live)|DEEP_MARK);
        life_set(HOURS_BEGIN,live.minute&0xffffffu);
        life_set(HOURS_HIGH,1u+(live.minute>>24));
        look(13);
        return "The third pipe down is cold. From the first bead of water on it I've got just enough time to bring the washing in, pegs and all.";
    }
    life_set(HOURS_SCENE,0);
    look(13);
    if(c>=740)return visits_act(c);
    if(c>=713&&c<=716){
        unsigned wait=c==713?15:c==714?60:c==715?360:1440-((live.minute+1440-300)%1440);
        elapsed(wait);
        return c==716?"First light. The tinwork starts to tick.":"She waits for a gap in the noise of the pipes and tries to hear past it.";
    }
    if(c==733){
        elapsed(90-(live.minute+4320u-23u*d)%90);
        return "The needle takes a step. I have time to draw a breath before the noise gets here.";
    }
    elapsed(c==720||c==724?12:c==723||c==717?4:1);
    switch(c){
    case 717:install_pan(r);return "I put a button in the pan, holes up. When the water closes over the last hole I'll have enough.";
    case 718:life_set(1024+r,0xffffffu);return "She wrings the edge of her coat into the pan and dips it twice in the run-off.";
    case 719:set(512+r,WH_F_OBJECT_BITS,live.state[512+r].object_bits&~(1u<<19));return "One turn of the cap and the old drip's back.";
    case 720:mend(r);return "She packs the joint with wool, then tears a strip off her sleeve to bind it. Less water will get through to the next room.";
    case 721:{
        int cause=cause_here(&live,r);
        chalk_note(r,cause);life_set(LAST_STUDY,r*6+cause+1);
        return field_note(&live,r,cause);
    }
    case 722:mark_pips(1);life_set(HOURS_SCENE,325);return "A pear. I know it by the pips. I rub my tongue against the back of my teeth and there's that little grit again.";
    case 723:life_set(BEDS+d,site_for(r));mark_pips(2);return r==140?"I washed the salt out of the soil three times. With my little finger I made a bed for the pip. Just up to the nail.":"The pip came out of a pear that grew downstairs. I write its mother's address on the pot.";
    case 724:life_set(BEDS+d,b|DRIP);mark_pips(4);if(r==140)life_set(HOURS_SCENE,326);
        return "She threads a strip of cotton through the tap. A dark bead gathers at the tip, hangs there, then falls into the soil and leaves a tiny crater.";
    case 725:
        /* A moth can arrive on a half-hour boundary. Keep the growth that
         * elapsed() just recorded. Older saves used the pre-tick bed. */
        if(!prior_rules)b=here_bed(&live,r);
        life_set(BEDS+d,b|POLLEN);mark_pips(64);if(r==140)life_set(HOURS_SCENE,327);
        return "A wing brushes her lip. On the glass two perfect fans of dust open either side of her reflection.";
    case 726:
        life_set(BEDS+d,b|GATHERED);life_set(FRUIT,life_get(&live,FRUIT)+1);
        life_set(PICKED,life_get(&live,PICKED)+1);mark_pips(128);life_set(HOURS_SCENE,328);
        return "The pear comes away before I've given it a full turn. It's heavier than anything I remember eating. I pass it from hand to hand.";
    case 727:
        mark_pips(256);life_set(FRUIT,life_get(&live,FRUIT)-1);
        return "Eight takes the half with the bruise. We sit with our elbows touching and spit the pips into a saucer. She can do it from much further back.";
    case 728:life_set(BEDS+d,(b&63)|DRIP|(10u<<6));return "She nips off the dead tips. Inside each cut, a curl of green so tight she has to hold it right up to her eye.";
    case 729:return "I'm here. Let me finish this bit while I've still got my hand in.";
    case 730:life_set(PROJECT,r+1);life_set(JOB_MINS,0);return "I can find my own way back. Leave me an hour and the brass spanner.";
    case 731:life_set(PROJECT,0);life_set(JOB_MINS,0);return "She hangs the spanner up again. It swings a while, tapping the wall.";
    case 732:life_set(CARE_MODE,!life_get(&live,CARE_MODE));return life_get(&live,CARE_MODE)?
        "I'll try the next door while you're out. If it sticks I won't force it.":"All right. I'll stick to the jobs we marked together.";
    case 734:set(r,WH_F_DAMAGE,(live.state[r].damage&~3)|2);return "She gives the bulb a quarter turn. Pale wings open all along the edge of the glass, starting at the end nearest her hand.";
    case 735:set(d,WH_F_DOOR,live.state[d].door&4);return "The gauge falls to zero. Leave the wick in. The soil's got enough to be going on with.";
    }
    return "";
}
/* Kas's route must consist of known, open, ordinary passages in both
 * directions. A trip is a series of journalled arrivals, never a teleport.
 * Cost is seven minutes per passage plus a half hour at the job. */
static int errands(int r,int dest,int *route){
    int prev[512],q[512],i=0,n=1;
    for(int j=0;j<512;j++)prev[j]=-1;
    prev[r]=r;q[0]=r;
    while(i<n&&prev[dest]<0){
        int a=q[i++];
        for(unsigned k=0;k<live.edge_count;k++){
            const wh_edge *e=&live.edge[k];int b=e->to;
            if(e->from!=a||b>=512||!e->open||e->kind>WH_EDGE_LIFT||prev[b]>=0||
               live.state[b].memory<2||!path(a,b)||!path(b,a))continue;
            q[n++]=b;prev[b]=a;
        }
    }
    if(prev[dest]<0)return -1;
    int len=0;for(int a=dest;a!=r;a=prev[a])route[len++]=a;
    return len;
}
static int choose_job(int r){
    int best=-1,score=-1000;
    for(unsigned k=0;k<live.edge_count;k++){
        const wh_edge *e=&live.edge[k];int b=e->to;
        if(e->from!=r||b>=512||!e->open||e->kind>WH_EDGE_LIFT||live.state[b].memory<2)continue;
        if(mended(&live,b)&&pan(&live,b)&&(notes_at(&live,b)&(1u<<cause_here(&live,b))))continue;
        int s=4*damp(&live,b)+(!mended(&live,b)?7:0)+(!pan(&live,b)?3:0)-(int)live.state[b].memory/4;
        if(s>score&&path(r,b)&&path(b,r)){score=s;best=b;}
    }
    return best;
}
static int do_errand(unsigned minutes){
    int start=live.kasandra.room,dest=(int)life_get(&live,PROJECT)-1;
    if(start>=512||drawn_shutter(&live)||aboard(&live)||!bit(HOME))return 0;
    unsigned avail=minutes+life_get(&live,JOB_MINS);
    if(dest<0){
        if(!life_get(&live,CARE_MODE)||minutes<90)return 0;
        dest=choose_job(start);
        if(dest<0)return 0;
    }else if(avail<60){life_set(JOB_MINS,avail);return 0;}
    int route[512],len=errands(start,dest,route);
    if(len<0)return 0;
    /* Up to half an hour of preparation can be spread across breaks.
       Walk both legs within the current absence, in timestamp order. */
    unsigned travel=14u*(unsigned)len,credit=life_get(&live,JOB_MINS);
    unsigned work_mins=credit>=29?1:30-credit;
    if(minutes<travel+work_mins){life_set(JOB_MINS,avail>60?60:avail);return 0;}
    int v=live.state[start].view;
    for(int i=len-1;i>=0;i--){elapsed(7);arrive(route[i]);}
    elapsed(work_mins);
    if(!mended(&live,dest))mend(dest);
    if(!pan(&live,dest))install_pan(dest);
    chalk_note(dest,cause_here(&live,dest));
    for(int i=1;i<len;i++){elapsed(7);arrive(route[i]);}
    if(len){elapsed(7);arrive(start);}
    focus(v);
    life_set(PROJECT,0);life_set(JOB_MINS,0);life_set(LAST_JOB,dest+1);
    life_set(JOB_DONE,life_get(&live,JOB_DONE)+1);
    return (int)(travel+work_mins);
}
static void hours_tick(unsigned old,int c){
    if(!life_on(&live)||c==712)return;
    unsigned delta=live.minute-old;
    if(c<712||c>=LIMIT)life_set(HOURS_SCENE,0);

    visits_tick(delta,c);
    if((c>AWAY_BASE&&c<=AWAY_BASE+AWAY_MAX&&live.kasandra.room<512)||drawn_shutter(&live))look(13);
}
