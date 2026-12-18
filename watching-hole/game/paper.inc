/* Her coat and field notes. These pages have no state of their own.
 * All marks come from the same world snapshot as the room on the glass. */
enum { carbon=KAS_INK, linen=KAS_PAPER, rag=KAS_PAT(KAS_PAT_CONCRETE,40),
       stitch=KAS_PAT(KAS_PAT_GREY,52) };
static int fleck(int x,int y,int n){
    return (int)(kas_hash2(x,y)%(unsigned)n);
}
/* A 2x label must start on a 2x2 boundary. The compact panel then
 * retains one complete dot per stroke instead of dropping thin stems. */
static void print_label(int x,int y,const char *s,int size,int c){
    if(size==2){x&=~1;y&=~1;}
    lettering(x,y,s,size,c);
}
static void pencil(int x,int y,const char *s,int size,int c){
    kas_text(fb,x,y,s,-1,size,c,KAS_TEXT_HAND,(uint32_t)(x+69*y));
}
static void hairline(int x,int y,int u,int v){
    kas_line(fb,x,y,u,v,linen);
}
static void smear(int x,int y,int u,int v,int t,int c){
    kas_line_taper(fb,x,y,u,v,t,1,c);
}
static void dot(int x,int y,int r,int c){
    kas_disc(fb,x,y,r,c);
}
static void patch(int x,int y,int u,int v,int c){
    kas_rect_fill(fb,x,y,u,v,c);
}
/* Torn linen. The edge has both deep notches and short, loose fibres. */
static void selvage(int x,int y,int u,int v){
    patch(x,y,u,v,rag);
    for(int i=x;i<=u;i++){
        int a=fleck(i/7,y,5)+fleck(i,y,4), b=fleck(i/6,v,4)+fleck(i,v,5);
        kas_line(fb,i,y-1,i,y+a,carbon);
        kas_line(fb,i,v+1,i,v-b,carbon);
    }
    for(int j=y;j<=v;j++){
        int a=fleck(j/3,x,6)+fleck(j,x,3), b=fleck(j/4,u,5)+fleck(j,u,4);
        kas_hspan(fb,x-1,x+a,j,carbon);kas_hspan(fb,u-b,u+1,j,carbon);
    }
}
static void seam(int x,int y,int end){
    for(int i=x;i+5<end;i+=10){
        int j=y+fleck(i,y,3);
        kas_line_thick(fb,i,j,i+5,j-1,2,linen);
        dot(i-1,j+1,1,carbon);
    }
}
/* The pocket mouth curves down under the weight of the lining. */
static void empty_pocket(int x,int y,int w,int h,int label_y,const char *tag){
    int low=y+h;
    for(int i=-w;i<=w;i++){
        int lip=low-18*i*i/(w*w),x0=x+i;
        kas_line(fb,x0,y+fleck(i/4,y,4),x0,lip+3,carbon);
        if(fleck(x0,low,7)!=0)kas_line(fb,x0,lip+3,x0,lip+4+fleck(i,51,3),linen);
        if(fleck(i,58,4))kas_px(fb,x0,lip+10,linen);
        if(fleck(i,59,5))kas_px(fb,x0,lip-5,linen);
    }
    for(int i=0;i<4*w;i++){
        int a=x-w+5+fleck(i,y,2*w-12), b=y+5+fleck(i,low,h-36);
        int spread=(a-x)*(a-x)*28/(w*w);
        if(b-y<spread+9||i%5==0)smear(a,b,a-1-fleck(i,27,5),b+3+fleck(i,73,7),1,linen);
    }
    int half=kas_text_width(tag,-1,2)/2;
    patch(x-w+6,label_y-1,x+w-7,label_y+55,carbon);
    selvage(x-w+12,label_y,x+w-13,label_y+53);
    print_label(x-half,label_y+17,tag,2,carbon);
}
static void cuff_marks(unsigned f){
    const kas_pt sleeve[]={{87,75},{199,65},{279,66},{309,101},{299,184},
                          {277,247},{211,262},{113,261},{101,249},{110,191}};
    kas_poly_fill(fb,sleeve,10,carbon);
    kas_poly(fb,sleeve,10,linen);
    for(int j=0;j<110;j++){
        int x=106+fleck(j,9,176), y=84+fleck(j,116,155);
        smear(x,y,x+12,y-6,1,stitch);
    }
    smear(100,81,232,70,5,linen);smear(89,80,127,153,6,linen);
    smear(287,181,298,99,4,linen);smear(103,248,269,245,4,linen);
    seam(114,91,274);seam(121,235,264);
    dot(137,134,29,carbon);dot(137,134,25,rag);dot(139,137,22,carbon);
    kas_circle(fb,137,134,19,linen);
    for(int i=-1;i<=1;i+=2){
        for(int j=-1;j<=1;j+=2)dot(137+6*i,134+6*j,3,linen);
        kas_line_thick(fb,131,134-6*i,143,134+6*i,2,linen);
    }
    print_label(182,119,"CUFF",2,linen);
    kas_line_dash(fb,126,172,274,172,6,4,linen);
    if(f&TAG)pencil(135,185,"H3",4,linen);
    if(f&SIGNAL){
        for(int i=0;i<3;i++){
            int x=200+24*i;
            dot(x,201,8,rag);kas_circle(fb,x,201,10,linen);
        }
    }
    if(!(f&(TAG|SIGNAL)))pencil(151,191,"unmarked",2,linen);
}
static void pocket(const wh_world *w){
    unsigned f=FLAGS(w);
    plate(13);
    /* Conceal the artist's sample props until she has the real objects.
     * A loaded save may place the fuse in the lift and thread on the bell. */
    if(readout(13,0))empty_pocket(409,68,102,118,195,"IN BELL");
    if(!(f&LENS))empty_pocket(607,82,83,105,196,"EMPTY");
    if(!(f&FUSE)||(f&LIFT))empty_pocket(127,278,78,81,377,(f&LIFT)?"IN LIFT":"EMPTY");
    if(!(f&KITCHEN))empty_pocket(305,257,91,110,376,"EMPTY");
    cuff_marks(f);
    /* The back of her ticket covers the last two seams. The return stub
     * has a perforated edge and a single round punch. */
    patch(401,285,756,464,carbon);
    selvage(402,287,755,458);
    kas_rect(fb,419,303,736,441,carbon);
    kas_rect(fb,422,306,733,438,carbon);
    for(int j=296;j<453;j+=10)dot(671,j,2,carbon);
    for(int i=0;i<2;i++)dot(671,i?450:294,9,carbon);
    dot(704,331,12,carbon);kas_circle(fb,704,331,15,carbon);
    for(int i=0;i<12;i++){
        int y=359+6*i;
        kas_line_thick(fb,686,y,719,y,1+fleck(i,8,4),carbon);
    }
    print_label(442,319,"RETURN TICKET",2,carbon);
    kas_line(fb,438,345,651,345,carbon);
    kas_text(fb,441,357,(f&RECORD)?"08 / 09 / 10":"K-09",-1,3,carbon,KAS_TEXT_STENCIL,12);
    if(f&EYE)pencil(442,400,"GLASS 09-K",2,carbon);
}
/* A contact print held down at its torn edge. Coordinates refer to the
 * original plate. The portrait follows her place and the condition of the home room. */
static void portrait(const wh_world *w,int page){
    unsigned flags=FLAGS(w);
    int id=1, left=386,top=18,span=194;
    if(page==2){id=24;left=336;top=0;span=244;}
    else if(page==1){id=12;left=59;top=41;span=192;}
    else if(w->kasandra.room>=512){
        int deck=((w->kasandra.room-512)/32)%3;
        if(deck==0){id=25;left=326;top=0;span=240;}
        else if(deck==1){id=32;left=201;top=0;span=246;}
        else{id=41;left=240;top=0;span=244;}
    }
    else if(w->kasandra.room>=16){
        /* Where the district painting catches her in passing, keep
         * that piece beside the map. Elsewhere use the print from home. */
        static const int subjects[][2]={{45,452},{48,295},{50,198},{52,287},
                                        {55,269},{57,206},{59,126}};
        int place=44+(w->kasandra.room-16)/31;
        id=12;left=64;top=44;span=182;
        for(unsigned i=0;i<sizeof subjects/sizeof *subjects;i++){
            if(subjects[i][0]!=place)continue;
            id=place;left=subjects[i][1];top=0;span=246;
        }
    }
    else if(flags&HOME){id=12;left=64;top=44;span=182;}
    else if(flags&RETURNING){id=11;left=321;top=9;span=208;}
    else if(w->state[0].water){id=2;left=228;top=105;span=175;}
    const uint8_t *src=ink+KAS_FB_BYTES*id;
    for(int y=0;y<406;y++){
        int edge=602+fleck(y/5,101,7)+fleck(y,12,5)-y/35;
        for(int x=edge;x<800;x++){
            int sx=left+(x-591)*span/209,sy=top+y*span/209;
            kas_px(fb,x,y,kas_px_get(src,sx,sy));
        }
        if(fleck(y,9,20))kas_hspan(fb,edge-5,edge-2,y,rag);
        if(y>315){
            int level=(y-315)*60/91;
            kas_hspan(fb,edge,799,y,KAS_PAT(KAS_PAT_GREY,level)|KAS_PAT_OVER);
        }
    }
    /* The code is still printed in full on the contact print even when
     * all the other rooms on this floor share the same district prefix. */
    const char *code=w->room[w->kasandra.room].code;
    selvage(608,371,793,440);
    print_label(700-kas_text_width(code,-1,4)/2,387,code,4,carbon);
    kas_line(fb,628,430,761,428,carbon);
}
static void position(int id,int *x,int *y){
    static const int p[16][2]={{78,135},{159,306},{51,306},{222,207},{83,387},
        {387,185},{491,185},{538,384},{120,221},{273,306},{194,387},{387,89},
        {379,283},{379,380},{491,283},{273,89}};
    if(id>=512){int n=(id-512)%32;*x=44+74*(n%8);*y=90+97*(n/8);}
    else if(id<16){*x=p[id][0];*y=p[id][1];}
    else{int n=(id-16)%31;*x=57+96*(n%6);*y=86+63*(n/6);}
}
static void chalkpath(int x,int y,int a,int b,int dark){
    int u=x,v=y;
    int n=(a-x)*(a-x)+(b-y)*(b-y);
    int steps=(int)kas_isqrt((uint32_t)n)/8+1;
    for(int i=1;i<=steps;i++){
        int dx=x+(a-x)*i/steps,dy=y+(b-y)*i/steps;
        int sway=kas_isin((x+y)%144+255*i/steps)*3/1024;
        if(a==x)dx+=sway;
        else dy+=sway;
        if(dark){
            kas_line_taper(fb,u,v,dx,dy,5,4+fleck(dx,dy,3),rag);
            if(i%3)hairline(u-2,v+3,dx-1,dy+2);
        }else{
            dot(dx,dy,2,rag);
        }
        u=dx;v=dy;
    }
}
static void chalkmark(int x,int y,int width,const char *s,int size,int visited,int here){
    int h=17;
    for(int j=-h;j<=h;j++){
        int notch=(j*j)/(h*3);
        int x0=x-width+notch+fleck(j/3,x,3), x1=x+width-notch-fleck(j/3,y,3);
        kas_hspan(fb,x0,x1,y+j,visited?rag:carbon);
        if(j%5!=0){
            kas_hspan(fb,x0-2,x0,y+j,linen);
            kas_hspan(fb,x1,x1+1,y+j,linen);
        }
    }
    for(int i=-width+6;i<width-4;i++){
        int t=y-h-fleck(i/3,x,3),b=y+h+fleck(i/4,y,3);
        if(visited||(i+width)%8>1){
            kas_line(fb,x+i,t,x+i,y-h+1,linen);
            kas_line(fb,x+i,y+h-1,x+i,b,linen);
        }
    }
    if(here){
        /* Two impatient pencil loops. */
        kas_ellipse_fill(fb,x,y,width+1,h+3,carbon);
        visited=0;
        for(int k=0;k<2;k++){
            int a=width+6-k*3,b=h+7-k*3;
            kas_ellipse(fb,x+k,y-k,a,b,carbon);
            kas_ellipse(fb,x+k,y-k,a+1,b+1,linen);
            kas_ellipse(fb,x+k,y-k,a+2,b+2,linen);
        }
    }
    int l=kas_text_width(s,-1,size)/2;
    if(visited)patch(x-l-1,y-4*size,x+l+1,y+4*size,linen);
    print_label(x-l,y-size*5+1,s,size,visited?carbon:linen);
}
static void chart(const wh_world *w){
    int r=w->kasandra.room, outer=r>=16, night=r>=512;
    int lo=night?r/32*32:outer?16+(r-16)/31*31:0,hi=night?lo+32:outer?lo+31:16;
    unsigned char seen[32]={0};
    const char *deck[]={"DISPATCH","PUMPWORKS","LODGINGS"};
    kas_clear(fb,carbon);
    for(int i=0;i<760;i++){
        int x=fleck(i,95,596),y=60+fleck(i,41,359);
        if(i%3==0)kas_px(fb,x,y,linen);
    }
    for(int x=17;x<589;x+=31)for(int y=62;y<423;y+=31){
        kas_line_dash(fb,x-2,y,x+2,y,1,1,linen);
        kas_line_dash(fb,x,y-2,x,y+2,1,1,linen);
    }
    if(outer){
        const char *title=night?deck[((r-512)/32)%3]:"OUTER DISTRICT";
        pencil(21,12,title,3,linen);
        kas_text(fb,506,12,w->room[r].code,3,3,linen,KAS_TEXT_STENCIL,0);
    }else pencil(20,12,"AETHELGARD  /  INNER MAZE",3,linen);
    smear(17,49,571,46,4,linen);
    smear(179,53,445,49,2,linen);
    portrait(w,0);
    for(int i=lo;i<hi;i++)if(w->state[i].memory>1)seen[i-lo]=2;
    for(int i=0;i<w->edge_count;i++){
        const wh_edge *e=w->edge+i;int a=e->from,b=e->to,x,y,u,v;
        if(e->kind>WH_EDGE_LIFT || a<lo||a>=hi||b<lo||b>=hi||a>b)continue;
        if(seen[a-lo]!=2&&seen[b-lo]!=2)continue;
        if(!seen[a-lo])seen[a-lo]=1;
        if(!seen[b-lo])seen[b-lo]=1;
        position(a,&x,&y);position(b,&u,&v);
        chalkpath(x,y,u,v,seen[a-lo]==2&&seen[b-lo]==2);
    }
    for(int i=lo;i<hi;i++){
        int x,y;if(!seen[i-lo])continue;
        position(i,&x,&y);
        const char *code=w->room[i].code+(outer?4:0);
        chalkmark(x,y,outer?24:38,code,outer?3:2,seen[i-lo]==2,i==r);
        if(w->state[i].water){
            kas_line_thick(fb,x-21,y+29,x+22,y+29,3,linen);
            hairline(x-17,y+32,x+19,y+32);
        }
        if(outer&&plate_at(i)>=0){
            dot(x+32,y-14,8,carbon);
            dot(x+32,y-14,5,linen);
        }
        if(night&&night_stamp(i)){
            dot(x,y+32,9,carbon);
            dot(x,y+32,7,linen);
            if(!(w->state[i].object_bits&TICKET))dot(x,y+32,4,carbon);
        }
        if(outer&&(w->state[i].object_bits&CHALK)){
            for(int j=-1;j<=1;j+=2)kas_line_thick(fb,x-34,y-19-7*j,x-21,y-19+7*j,6,carbon);
            for(int j=-1;j<=1;j+=2)smear(x-34,y-19-7*j,x-21,y-19+7*j,5,linen);
        }
    }
    smear(16,436,578,433,3,linen);
    print_label(19,448,night?"RING TICKET  DISC TAKEN  X CHALK  CIRCLE HERE  STAIRS 01/33/65":
                  outer?"DOT  PLATE     X  CHALK     CIRCLE  HERE":
                  "CIRCLE  HERE     DOTS  UNSEEN     BAR  WATER",2,linen);
}
/* Enamel index. A district has a little engraved landscape clipped
 * from its own painting. A nine-sample halftone preserves white strokes
 * even in these matchbox-sized prints. */
static void thumbprint(int id,int x0,int y0,int width,int height){
    const uint8_t *src=ink+id*KAS_FB_BYTES;
    static const int screen[2][2]={{2,6},{7,4}};
    int span=480*width/height;
    if(span>800)span=800;
    int h=span*height/width;
    int left=(800-span)/2,top=(480-h)/2;
    for(int y=0;y<height;y++)for(int x=0;x<width;x++){
        int n=0;
        for(int a=0;a<3;a++)for(int b=0;b<3;b++)
            n+=kas_px_get(src,left+(3*x+a)*span/(3*width),top+(3*y+b)*h/(3*height));
        kas_px(fb,x0+x,y0+y,n>=screen[x&1][y&1]);
    }
}
static void ledger(const wh_world *w,int page,const char *title,const char *key){
    kas_clear(fb,carbon);
    int n=kas_text_width(title,-1,3);
    pencil(17,8,title,3,linen);
    portrait(w,page);
    int nitems=page==1?plate_count(w):letter_count(w);
    char total[]={(char)('0'+nitems/10),(char)('0'+nitems%10),' ','/',' ',page==1?'4':'1',page==1?'8':'6',0};
    int x=578-kas_text_width(total,-1,3);
    print_label(x,9,total,3,linen);
    smear(n+35,21,x-17,22,4,linen);
    smear(n+60,25,x-46,19,1,linen);
    smear(16,435,578,434,4,linen);
    print_label(19,449,key,2,linen);
}
static void labelstub(int x,int y,int w,int h,int here){
    if(here){
        kas_rect(fb,x-4,y-4,x+w+4,y+h+4,linen);
        kas_rect(fb,x-2,y-2,x+w+2,y+h+2,linen);
    }
    patch(x,y,x+w,y+h,carbon);
    if(here)kas_rect(fb,x,y,x+w,y+h,linen);
    else{
        kas_line_dash(fb,x+8,y,x+w-9,y,7,3,linen);
        kas_line_dash(fb,x+8,y+h,x+w-9,y+h,7,3,linen);
        hairline(x,y+8,x,y+h-8);
        hairline(x+w,y+8,x+w,y+h-8);
        for(int k=0;k<2;k++)for(int j=0;j<2;j++){
            int a=x+k*w,b=y+j*h;
            hairline(a+8-16*k,b,a,b+8-16*j);
        }
    }
}
/* The visible routes in each of the sixteen six-column districts. */
static void survey(const wh_world *w){
    ledger(w,1,"THE COPPER DISTRICTS","DISCS  COPPER     DOUBLE EDGE  CURRENT DISTRICT");
    int r=w->kasandra.room;
    for(int d=0;d<16;d++){
        int x=10+146*(d%4),y=49+96*(d/4),base=16+31*d;
        int here=r>=base&&r<base+31;
        char id[]={'R',(char)('0'+(d+1)/10),(char)('0'+(d+1)%10),0};
        labelstub(x,y,134,85,here);
        thumbprint(44+d,x+5,y+5,45,75);
        patch(x+5,y+5,x+49,y+25,rag);
        print_label(x+11,y+6,id,2,carbon);
        hairline(x+54,y+6,x+54,y+79);
        for(int i=0;i<w->edge_count;i++){
            int a=w->edge[i].from-base,b=w->edge[i].to-base;
            if(a<0||b<0||a>=31||b>=31||a>=b)continue;
            if(w->state[base+a].memory<2||w->state[base+b].memory<2)continue;
            kas_line_thick(fb,x+63+a%6*12,y+11+a/6*13,x+63+b%6*12,y+11+b/6*13,2,linen);
        }
        for(int n=0;n<31;n++){
            int a=x+63+n%6*12,b=y+11+n/6*13;
            if(w->state[base+n].memory>1)dot(a,b,3,linen);
            else kas_px(fb,a,b,linen);
            if(base+n==r)kas_circle(fb,a,b,6,linen);
            int p=plate_at(base+n);
            if(p<0)continue;
            int u=x+88+p*17,v=y+75;
            dot(u,v,6,linen);
            if(!(w->state[base+n].object_bits&FOUND))dot(u,v,4,carbon);
        }
    }
}
static void sealed_letter(int x,int y){
    patch(x,y,x+61,y+31,rag);
    kas_line_thick(fb,x,y+31,x+21,y+13,2,carbon);
    kas_line_thick(fb,x+61,y+31,x+40,y+13,2,carbon);
    kas_line_thick(fb,x,y,x+30,y+19,3,carbon);
    kas_line_thick(fb,x+61,y,x+30,y+19,3,carbon);
    dot(x+30,y+19,7,carbon);kas_circle(fb,x+30,y+19,4,linen);
}
static void postal_map(const wh_world *w){
    ledger(w,2,"THE NIGHT POST","DISC  TICKET    ENVELOPE  OPEN    THREE ROWS  VISITS");
    int r=w->kasandra.room;
    for(int d=0;d<16;d++){
        int x=10+146*(d%4),y=49+96*(d/4);
        int done=night_solved(w,d),here=r>=512&&((r-512)/96)==d;
        char id[]={'N',(char)('0'+(d+1)/10),(char)('0'+(d+1)%10),0};
        labelstub(x,y,134,85,here);
        /* A cancelled stamp for a line that has already carried one letter. */
        patch(x+6,y+8,x+61,y+44,linen);
        print_label(x+8,y+12,id,3,carbon);
        if(done)sealed_letter(x+67,y+11);
        else for(int k=0;k<3;k++){
            int a=x+75+22*k,b=y+27;
            int held_here=w->state[night_site(d*3+k)].object_bits&TICKET;
            kas_circle(fb,a,b,9,linen);kas_circle(fb,a,b,8,linen);
            if(held_here)dot(a,b,6,linen);
        }
        kas_line_dash(fb,x+7,y+51,x+128,y+51,4,2,linen);
        for(int k=0;k<3;k++)for(int i=0;i<32;i++){
            int a=x+4+i*4,b=y+57+k*8;
            if(w->state[512+96*d+32*k+i].memory>1)
                patch(a,b,a+2,b+5,linen);
            else kas_px(fb,a+1,b+2,linen);
        }
    }
}
