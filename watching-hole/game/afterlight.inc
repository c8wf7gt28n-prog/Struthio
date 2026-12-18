/* The seventeenth light. A three-cut key made out of this save's first
   deliveries. No tie is settled by district ID or by a future journey. */
enum { CUTS=1852,CUT_ERRORS,CUT_CHOICE,CUT_BASE,CUT_ATTEMPT,CUT_LAST,CUT_RETURNS };
static int cut_star(const wh_world *w,int rank){
    unsigned used=0;
    if(self(w,T_LIGHT)!=65535||rank<0||rank>2)return -1;
    int id=-1;
    for(int k=0;k<=rank;k++){
        int best=-40000,early=40000;
        for(int d=0;d<16;d++){
            if(used&(1u<<d))continue;
            int j=self(w,T_FIRST+d)-1;
            if(j<0||j>=self(w,NDEC))return -1;
            int score=k==0?-j:k==1?j-diary[j].v[85]:diary[j].v[101];
            if(score>best||(score==best&&j<early)){best=score;early=j;id=d;}
        }
        used|=1u<<id;
    }
    return id;
}
static int cut_allowed(int c){
    if(self(&live,T_LIGHT)!=65535||self(&live,CUT_CHOICE))return 0;
    int n=self(&live,CUTS);
    if(c==766||c==767)return n==3;
    if(c>=786&&c<802&&n<3){
        for(int i=0;i<n;i++)if(c==786+cut_star(&live,i))return 0;
        return 1;
    }
    return 0;
}
static const char *cut_action(int c){
    int k=self(&live,CUTS);
    if(c>=786){
        int d=c-786;
        if(d==cut_star(&live,k)){
            wheel(CUTS,k+1);wheel(CUT_ATTEMPT,0);
            if(k==2)life_set(HOURS_SCENE,342);
            return k==0?"One brass tooth comes up. There’s a smear of jam on it.":k==1?
              "The second tooth slips into place. From somewhere inside, a thread of light.":
              "The key turns. Eight asks whose eye we ought to leave the last hole for.";
        }
        wheel(CUT_ERRORS,self(&live,CUT_ERRORS)+1);wheel(CUT_ATTEMPT,1+d);
        return "It catches. Leave the good teeth where they are. There’s a little give in this one.";
    }
    int choice=c==766?1:visits_read(&live,162,0)>visits_read(&live,161,0)?3:2;
    int step=self(&live,T_FIRST+cut_star(&live,2))-1;
    wheel(CUT_CHOICE,choice);wheel(CUT_BASE,diary[step].v[77]+1);
    wheel(CUT_LAST,self(&live,NDEC));
    life_set(HOURS_SCENE,choice==2?344:342);
    if(choice==1)return "I took the lamp to the room where I kept it waiting. The last hole points into my sleeve. That bit is ours.";
    if(choice==3)return "I heard you ask. I remember what happened when I drew the shutter. I’m keeping this little piece of night.";
    return "I meant to show you outside. But the only picture I have of it is a thumbprint. Will you settle for that?";
}
