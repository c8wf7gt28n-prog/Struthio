/* The rim lock on Kasandra's side of the door.  A fixed jamb and a
 * sliding leaf share a camera.  The rack, its gear train and the daylight
 * opening move together when she admits a caller.  Pixel units, no heap. */
#include "draw.h"
#include "font.h"
#include "folio.h"
#include "game.h"

typedef uint8_t *Page;
enum {
    W=KAS_PAPER, B=KAS_INK, LIGHT=KAS_PAT(KAS_PAT_CONCRETE,19),
    HATCH=KAS_PAT(KAS_PAT_SHADOW,2), HALF=KAS_PAT(KAS_PAT_GREY,32),
    SHADE=KAS_PAT(KAS_PAT_GREY,52), NIGHT=KAS_PAT_DARK
};
#define line(...) kas_line(f,__VA_ARGS__)
#define pen(...) kas_line_thick(f,__VA_ARGS__)
#define cut(...) kas_line_taper(f,__VA_ARGS__)
#define box(...) kas_rect_fill(f,__VA_ARGS__)
#define dot(...) kas_disc(f,__VA_ARGS__)
#define rim(...) kas_circle(f,__VA_ARGS__)
#define arch(...) kas_arc(f,__VA_ARGS__)
#define shape(p,...) do { const kas_pt pts[]={__VA_ARGS__}; \
    kas_poly_fill(f,pts,(int)(sizeof pts/sizeof *pts),p); } while(0)

static int pick(int x,int y,int count){
    return (int)(kas_hash2(x,y)%(unsigned)count);
}

static void plate(Page f,int x,int y,int u,int v,int c,int pat){
    shape(pat,{x+c,y},{u-c,y},{u,y+c},{u,v-c},{u-c,v},
           {x+c,v},{x,v-c},{x,y+c});
}

static void screw(Page f,int x,int y,int r,int angle){
    int a=kas_icos(angle)*(r-2)/1024,b=kas_isin(angle)*(r-2)/1024;
    dot(x+2,y+3,r+3,B);dot(x,y,r+2,B);dot(x,y,r,LIGHT);
    arch(x,y,r-1,133,293,3,B);arch(x,y,r+2,140,252,1,W);
    pen(x-a,y-b,x+a,y+b,r>6?3:2,B);
    line(x-a,y-b+2,x+a,y+b+2,W);
}

static int dx(int t,int r);
static int dy(int t,int r);

/* Two shafts of light on a pine door.  Each ink vein bows around the
 * nearest knot and ends in a dry point.  All tool marks stay on the
 * same plank when the leaf slides past the fixed jamb. */
static int vein(int x,int y,int z){
    static const int kx[]={66,255,367,595,714};
    static const int ky[]={390,97,454,73,312};
    int u=0;
    for(unsigned i=0;i<sizeof kx/sizeof *kx;i++){
        int h=x-kx[i],v=y-ky[i];
        if(h>54||h< -54||v< -115||v>115)continue;
        int m=h<0?-h:h;
        int n=(54-m)*25/(56+v*v/31);
        u+=h<0?-n:n;
    }
    return x+u+dx(y/2+z,2)+dy(y/3+z,2);
}

static void timber(Page f,int slide){
    static const int cracks[]={9,43,126,153,175,204,357,511,633,661,769};
    kas_clear(f,B);
    /* Slivers of light show the direction of the lamp. */
    shape(LIGHT,{slide+596,0},{slide+763,0},{slide+421,479},{slide+201,479});
    shape(HATCH,{slide+553,0},{slide+597,0},{slide+202,479},{slide+160,479});
    shape(HATCH,{slide+784,0},{slide+812,0},{slide+484,479},{slide+456,479});
    shape(HALF,{0,328},{139,271},{139,426},{0,479});
    for(int i=0;i<1230;i++){
        int z=pick(i,77,49),x=pick(i,9,800);
        int y=pick(i,31,645)-155,dy0=12+pick(i,4,166);
        int k=pick(i/2,5,3)==1?W:B;
        int w=pick(i,46,5)+1;
        int x0=vein(x,y,z)+(x>154?slide:0);
        for(int j=0;j<4;j++){
            int y1=y+dy0/4;
            int x1=vein(x,y1,z)+(x>154?slide:0);
            cut(x0,y,x1,y1,1+w*(4-j)/4,1+w*(3-j)/4,k);
            x0=x1;y=y1;
        }
    }
    /* The lower planks and hinge side fall into shadow. */
    for(int x=0;x<800-slide;x++){
        int p=x+(x>=155?slide:0);
        for(int y=0;y<480;y++){
            int lit=x+3*y/4;
            int shade=lit>765?82:lit<525?67:8;
            if(x<139)shade=y>290?30:60;
            if(pick(x,y,256)<shade&&pick(x/3,y/65,5))kas_px(f,p,y,B);
            if(pick(x,y+23,900)<5)kas_px(f,p,y,W);
        }
    }
    for(unsigned k=0;k<sizeof cracks/sizeof *cracks;k++){
        int a=cracks[k],x=a+(a>=155?slide:0);
        box(x-7,0,x+5,479,B);line(x-6,0,x-6,479,W);
        for(int j=0;j<17;j++){
            int y=pick(a,j,496)-9;
            cut(x+6,y,x+7,y+pick(a+2,j,71),1+pick(j,a,4),1,W);
        }
    }
    for(int j=0;j<116;j++){
        int x=pick(j,18,607)+160+slide,y=pick(j,55,480);
        cut(x,y,x+pick(j,28,21)-9,y+pick(j,88,106),pick(j,19,3)+1,1,j%4?B:W);
    }
}

/* Black edge, chipped paint and the dark glass of the corridor. */
static void boards(Page f,int slide){
    timber(f,slide);
    box(139,0,161+slide,479,B);box(141,0,144,479,LIGHT);
    line(165+slide,0,165+slide,479,W);
    if(slide){
        /* The latch crosses the bright gap. Fogged panes beyond. */
        box(147,0,154+slide,479,W);
        for(int i=0;i<63;i++){
            int x=149+pick(i,1,slide+2),y=pick(i,2,480);
            line(x,y,x-1,y+pick(i,3,19),B);
        }
        for(int y=31;y<480;y+=135){
            shape(SHADE,{147,y},{154+slide,y+23},{154+slide,y+29},{147,y+7});
        }
        line(151,0,151,479,B);box(197,0,199,479,HALF);
        pen(197,24,197,73,3,B);
        shape(B,{190,72},{204,72},{206,80},{213,86},{181,86},{188,80});
        pen(182,86,212,86,2,B);
        arch(197,86,10,128,256,1,B);
        for(int i=0;i<4;i++){
            int angle=147+i*29;
            pen(197+dx(angle,17),86+dy(angle,17),197+dx(angle,22),86+dy(angle,22),2,B);
        }
        box(159+slide,0,162+slide,479,W);
    }
}

/* Two alternating faces of a safety chain. The free end hangs from
 * its wall plate until she secures it to the sliding leaf. */
static void chain(Page f,int slide,int on){
    int x=222+slide;
    plate(f,x-29,26,x+29,103,9,B);plate(f,x-25,30,x+25,99,8,LIGHT);
    plate(f,x-21,34,x+21,95,7,NIGHT);
    screw(f,x,44,6,103);screw(f,x,85,6,10);
    pen(x-15,66,x+13,66,10,W);pen(x-10,66,x+11,66,6,B);
    dot(x+10,66,7,W);dot(x+10,66,4,B);
    plate(f,12,26,78,96,8,B);plate(f,15,29,74,92,8,LIGHT);
    plate(f,19,33,70,88,6,NIGHT);
    screw(f,27,45,5,76);screw(f,59,78,5,20);
    dot(45,59,15,B);arch(45,59,13,0,256,3,W);dot(45,59,7,LIGHT);
    int px=45,py=59;
    for(int i=1;i<=12;i++){
        int nx=on?45+(x-45)*i/12:45-i*2;
        int ny=on?59+7*i/12+i*(12-i):59+i*15;
        int thick=(i%2==0)?6:4;
        pen(px+4,py+4,nx+4,ny+4,2*thick+5,B);
        pen(px,py,nx,ny,2*thick+6,B);
        pen(px,py,nx,ny,2*thick+1,W);
        pen(px,py,nx,ny,2*thick-5,B);
        if(i>1)pen(px-1,py-2,px+2,py+2,3,W);
        px=nx;py=ny;
    }
    screw(f,px,py,8,47);
}

/* The worm of brass around the edge is a raised moulding, with
 * little sections lost to filing at the corners. */
static void moulding(Page f,int a,int x0,int y0,int x1,int y1,int c){
    int x=x0+a,u=x1+a,y=y0,v=y1;
    shape(SHADE,{u-c,v},{u,v-c},{u,y+c},{u+10,y+c+10},
                {u+10,v-c+6},{u-c+2,v+8});
    shape(HALF,{x+c,v},{u-c,v},{u-c+2,v+8},{x+c+8,v+8});
    for(int j=x+c+7;j<u-c;j+=13){
        cut(j,v+2,j-4,v+7,1+pick(j-a,c,3),1,B);
    }
    pen(u+8,y+c+22,u+8,v-c+5,2,B);
    pen(x+c,v,u-c,v,3,B);
    pen(u-c,v,u,v-c,3,B);
    pen(u,v-c,u,y+c,3,B);
    cut(x+c+1,v+2,x+(u-x)/2,v+2,2,1,W);
    cut(u+2,y+c+2,u+2,v-c-8,3,1,W);
    cut(u+4,v-c+2,u-c+3,v+3,2,1,W);
    pen(x+c,y,u-c,y,3,W);
    cut(x+3,y+c,x+c,y,6,2,W);
    pen(x+c+2,y+4,u-c-3,y+4,1,B);
    for(int j=0;j<20;j++){
        int k=x+c+pick(j,y,u-x-c*2);
        cut(k,y+1,k-7,y+5,1,2,j%3?B:W);
    }
}

/* The lamplight picks out one corner, one thread of a screw
 * head and the rough file marks on the bolt. */
static void gleam(Page f,int x,int y,int radius){
    for(int i=0;i<4;i++){
        int t=64*i+5;
        int r=i%2?radius:radius*2/3;
        cut(x,y,x+dx(t,r),y+dy(t,r),4,1,W);
    }
    dot(x,y,4,W);
    dot(x+4,y+5,1,W);
}

static void lettering(Page f,int slide,int style,int ready){
    const char *s=style==1?"KNOCK FIRST":style==2?"COME IN":"NO CALLERS";
    int x=456+slide;
    if(!ready){
        kas_line_dash(f,x-173,35,x+173,35,22,6,W);
        kas_line_dash(f,x-160,93,x+171,93,9,6,W);
        for(int j=-1;j<=1;j+=2){
            int u=x+j*175;
            rim(u,64,6,W);line(u-10,64,u+10,64,W);line(u,53,u,75,W);
        }
        plate(f,x-81,31,x+75,92,10,B);
        cut(x-75,35,x+70,35,3,1,W);
        cut(x+73,88,x-75,88,3,1,W);
        kas_text(f,x-60,46,"09-K",-1,5,W,KAS_TEXT_HAND,41);
        return;
    }
    plate(f,x-197,21,x+211,124,18,B);
    plate(f,x-201,15,x+200,111,18,B);
    plate(f,x-196,20,x+195,106,17,LIGHT);
    moulding(f,slide,260,20,651,106,17);
    plate(f,x-191,25,x+190,100,14,B);
    plate(f,x-187,29,x+186,97,14,HATCH);
    plate(f,x-161,32,x+160,94,8,B);
    plate(f,x-159,34,x+158,92,7,LIGHT);
    for(int j=-1;j<=1;j+=2){
        int m=x+j*150;
        for(int q=0;q<4;q++){
            int k=m-j*(q*6);
            line(k,37,k-j*8,44,B);
            line(k,88,k-j*8,81,B);
        }
    }
    for(int j=-1;j<=1;j+=2)screw(f,x+j*173,62,8,j*49);
    if(style){
        int scale=style==2?6:style==3?5:4;
        int start=x-kas_text_width(s,-1,scale)/2;
        kas_text(f,start,62-scale*9/2,s,-1,scale,B,KAS_TEXT_PLAIN,0);
        if(style==1){
            kas_text(f,start+1,62-scale*9/2,s,-1,scale,B,KAS_TEXT_PLAIN,0);
            for(int j=-1;j<=1;j+=2){
                int u=x+j*144;
                shape(B,{u,56},{u+6,62},{u,68},{u-6,62});
            }
        }
    }else{
        line(x-131,76,x+131,76,B);
        for(int i=0;i<14;i++){
            int a=x-132+i*20;
            line(a,76,a,71,B);
        }
    }
    for(int j=0;j<20;j++){
        int a=x-138+pick(j,39,260),b=33+pick(j,84,59);
        line(a,b,a+pick(j,83,14),b-3,B);
    }
}

static void strikes(Page f){
    plate(f,50,141,151,319,12,B);
    plate(f,55,145,146,310,11,LIGHT);
    moulding(f,0,55,145,146,310,11);
    plate(f,59,150,142,305,10,B);
    plate(f,62,154,139,299,8,HATCH);
    screw(f,101,172,10,106);screw(f,101,280,10,15);
    box(65,187,143,264,B);box(72,191,147,258,NIGHT);
    box(71,192,144,199,LIGHT);box(68,250,144,255,HALF);
    box(91,202,145,248,B);
}

static void shell(Page f,int a){
    plate(f,a+194,158,a+641,431,29,B);
    plate(f,a+186,139,a+626,413,27,B);
    plate(f,a+191,144,a+622,408,25,LIGHT);
    moulding(f,a,191,144,622,408,25);
    plate(f,a+195,148,a+618,404,24,B);
    plate(f,a+198,151,a+615,401,22,HATCH);
    shape(B,{a+199,380},{a+222,395},{a+598,395},{a+616,380},{a+593,401},{a+219,401});
    plate(f,a+218,164,a+595,386,24,B);
    plate(f,a+223,169,a+590,381,20,SHADE);
    plate(f,a+228,174,a+585,376,15,B);
    for(int k=0;k<100;k++){
        int x=203+pick(k,1,406),y=153+pick(k,2,246);
        if((x<225||x>586||y<169||y>381)&&x<598)
            line(x+a,y,x+a+pick(k,91,13),y-2,B);
    }
    /* Broad reflected streaks across the engraved lower lip. */
    for(int k=0;k<19;k++){
        int u=a+243+pick(k,775,320);
        cut(u,384,u-17,400,1+k%4,1,k%3?B:W);
    }
    for(int i=0;i<4;i++){
        int x=a+(i&1?589:224),y=i&2?375:176;
        dot(x+4,y+6,23,B);
        dot(x,y,22,LIGHT);rim(x,y,22,B);
        arch(x,y,19,173,305,3,B);
        screw(f,x,y,15,78*i+27);
    }
}

/* Coarse rack and pinions. Radial bevels let a tooth read in both
 * ink polarities, including the reduced 416 x 240 frame. */
static int dx(int t,int r){return kas_icos(t)*r/1024;}
static int dy(int t,int r){return -kas_isin(t)*r/1024;}
static void gear(Page f,int x,int y,int radius,int teeth,int phase){
    for(int i=0;i<teeth;i++){
        int t=phase+256*i/teeth;
        int w=51/teeth+1;
        shape(LIGHT,{x+dx(t-w,radius+8),y+dy(t-w,radius+8)},
                    {x+dx(t+w,radius+8),y+dy(t+w,radius+8)},
                    {x+dx(t+w+2,radius-3),y+dy(t+w+2,radius-3)},
                    {x+dx(t-w-2,radius-3),y+dy(t-w-2,radius-3)});
        line(x+dx(t+w,radius+6),y+dy(t+w,radius+6),x+dx(t+w,radius),y+dy(t+w,radius),B);
    }
    dot(x,y,radius,LIGHT);rim(x,y,radius-3,B);
    dot(x,y,radius-10,B);rim(x,y,radius-13,W);
    for(int s=0;s<6;s++){
        int t=s*256/6+phase;
        int u=x+dx(t,radius-9),v=y+dy(t,radius-9);
        pen(x,y,u,v,10,W);pen(x+2,y+2,u+2,v+2,3,B);
        if(radius>42)dot(x+dx(t+21,radius-5),y+dy(t+21,radius-5),2,B);
    }
    arch(x,y,radius-6,163,225,3,B);
    arch(x,y,radius-7,23,78,2,B);
    dot(x,y,18,LIGHT);rim(x,y,15,B);screw(f,x,y,11,phase);
}

static void bearings(Page f,int a){
    /* Fixed bed, three points of attachment and the journal for the
     * small pinion. Reflection lines under the driving wheel. */
    box(a+229,250,a+482,372,NIGHT);
    arch(a+332,302,70,95,250,2,W);
    arch(a+332,302,74,117,193,1,W);
    arch(a+436,302,52,148,299,2,W);
    for(int j=0;j<5;j++){
        int x=a+388+16*j;
        line(x,360,x+6,366,W);line(x+1,360,x+7,366,W);
    }
    plate(f,a+378,194,a+486,245,8,LIGHT);
    box(a+389,201,a+480,239,B);line(a+395,234,a+475,234,W);
    screw(f,a+464,219,9,8);
    pen(a+434,328,a+471,246,8,W);
    pen(a+436,328,a+473,246,5,B);
    screw(f,a+473,247,6,23);
    line(a+225,203,a+271,203,W);
    pen(a+251,181,a+271,181,7,W);
    pen(a+251,181,a+271,181,3,B);
}

static void spring(Page f,int x,int y){
    pen(x,y,x+154,y,14,B);pen(x,y,x+154,y,7,W);
    pen(x,y+2,x+154,y+2,3,B);
    for(int j=0;j<11;j++){
        int z=x+18+j*12;
        pen(z-6,y-9,z+2,y+11,10,B);pen(z-7,y-10,z+1,y+10,5,W);
        line(z-6,y-10,z+2,y+10,B);
    }
    screw(f,x,y,9,8);screw(f,x+154,y,9,57);
}

static void slider(Page f,int a,int extended){
    int end=a+(extended?94:200);
    int x=a+(extended?375:474);
    /* Dark groove and rack. The last teeth of the rack are above
     * the pinion even with the bolt pulled back. */
    box(a+186,193,x,246,B);
    box(end,200,x,232,LIGHT);box(end,220,x,230,HALF);
    box(end+3,205,x-2,209,B);
    line(end,230,x,230,W);
    box(end,232,x,237,SHADE);
    for(int i=x-6;i>=a+247;i-=17){
        box(i-9,232,i,241,LIGHT);line(i-2,232,i-2,240,B);
    }
    for(int j=0;j<48;j++){
        int u=end+pick(j,79,160),y=201+pick(j,20,25);
        line(u,y,u+pick(j,56,39),y-1,j%3?B:W);
    }
    if(extended){
        box(end-8,194,end+29,247,B);box(end-4,195,end+25,246,HATCH);
        box(end+13,195,end+23,245,B);line(end+18,198,end+18,240,W);
    }
    box(191+a,186,225+a,255,B);
    box(195+a,188,219+a,250,LIGHT);
    box(197+a,189,208+a,249,HATCH);line(212+a,190,212+a,249,B);
    screw(f,207+a,208,6,7);screw(f,207+a,237,6,39);
}

static void escutcheon(Page f,int x,int y,int open){
    plate(f,x-47,y-94,x+48,y+91,17,B);
    plate(f,x-44,y-91,x+45,y+88,16,HATCH);
    plate(f,x-40,y-87,x+41,y+84,14,B);
    for(int h=-1;h<=1;h+=2){
        int v=y+65*h;
        shape(LIGHT,{x-28,v},{x,v-20},{x+28,v},{x,v+20});
        screw(f,x,v,9,43*h);
    }
    dot(x,y,49,B);dot(x,y,45,LIGHT);rim(x,y,41,B);
    arch(x,y,37,42,144,3,B);arch(x,y,37,170,235,2,B);
    /* The key slot turns with the bolt. */
    int t=open?0:64;
    dot(x+dx(t,9),y+dy(t,9),14,B);
    if(open)shape(B,{x-31,y-11},{x+10,y-4},{x+10,y+4},{x-31,y+11});
    else shape(B,{x-11,y+30},{x-4,y-9},{x+4,y-9},{x+11,y+30});
}

/* A necklace of three joined loops in the bow of the key. */
static void key(Page f,int x,int complete){
    pen(x-13,264,x-18,416,25,B);dot(x-13,235,52,B);
    pen(x,251,x,406,31,B);pen(x,250,x,406,18,W);
    pen(x+4,253,x+4,405,7,B);line(x-2,253,x-2,396,B);
    for(int k=0;k<3;k++){
        int y=268+k*10+(k==2?61:0);
        box(x-16,y-6,x+16,y+7,B);box(x-13,y-4,x+13,y+4,HATCH);
        line(x-12,y-1,x+12,y-1,W);box(x-12,y+2,x+12,y+4,B);
    }
    if(complete){
        shape(B,{x+5,345},{x+47,345},{x+47,374},{x+38,374},
                {x+38,383},{x+47,383},{x+47,403},{x+5,403});
        shape(LIGHT,{x+7,350},{x+43,350},{x+43,368},{x+29,368},
                   {x+29,385},{x+43,385},{x+43,399},{x+7,399});
        box(x+12,361,x+19,377,B);box(x+24,391,x+30,402,B);
        line(x+7,354,x+40,354,B);line(x+10,395,x+20,395,B);
    }else{
        box(x+4,343,x+45,402,B);box(x+7,348,x+40,397,HALF);
        line(x+7,349,x+40,349,W);line(x+8,349,x+8,395,W);
    }
    for(int j=0;j<5;j++)
        cut(x+25,352+j*3,x+20,357+j*3,1,1,B);
    dot(x,219,50,B);dot(x,219,46,LIGHT);dot(x,219,42,B);
    for(int k=0;k<3;k++){
        int u=x+dx(64+k*85,19),v=219+dy(64+k*85,19);
        dot(u,v,20,LIGHT);dot(u,v,14,B);rim(u,v,11,W);
    }
    arch(x,219,48,158,286,1,W);
    arch(x,219,44,147,238,2,B);
    dot(x,219,9,B);dot(x,219,6,LIGHT);
    pen(x,143,x,180,13,B);pen(x-1,143,x-1,180,5,W);
    line(x,143,x,179,B);screw(f,x,143,11,52);
}

static void drawing(Page f,int x){
    /* A discarded sheet turned black by the duplicator.  A curl on
     * the lower corner is all that is left of the clean side. */
    shape(B,{x+154,133},{x+616,103},{x+633,406},
          {x+574,432},{x+168,444});
    shape(LIGHT,{x+157,120},{x+610,104},{x+621,388},
          {x+577,421},{x+173,433});
    shape(B,{x+161,123},{x+607,108},{x+618,384},
          {x+575,417},{x+176,429});
    shape(SHADE,{x+557,369},{x+616,380},{x+569,417});
    shape(HATCH,{x+565,363},{x+616,378},{x+574,414});
    for(int i=0;i<39;i++){
        int u=x+183+pick(i,273,366);
        cut(u,424-(u-x-180)/34,u-2,418-pick(i,58,12),3,1,W);
    }
    screw(f,x+179,137,9,117);
    screw(f,x+583,128,9,84);
    pen(x+86,211,x+187,211,47,B);
    cut(x+67,212,x+107,212,1,43,B);
    kas_line_dash(f,x+196,164,x+196,380,39,6,W);
    kas_line_dash(f,x+218,402,x+587,402,59,9,W);
    kas_line_dash(f,x+609,164,x+609,380,46,12,W);
    kas_line_dash(f,x+218,142,x+587,142,29,6,W);
    for(int i=0;i<4;i++){
        int u=x+(i&1?586:220),v=i&2?378:167;
        arch(u,v,8,0,256,3,W);line(u-15,v,u+15,v,W);line(u,v-14,u,v+14,W);
    }
    for(int j=0;j<2;j++){
        int y=j?234:198;
        kas_line_dash(f,x+80,y,x+462,y,41,6,W);
    }
    line(x+478,199,x+478,235,W);
    line(x+458,227,x+458,204,W);
    pen(x+465,214,x+116,214,4,W);
    pen(x+116,214,x+132,206,4,W);pen(x+116,214,x+132,222,4,W);
    arch(x+535,273,45,0,256,3,W);rim(x+536,274,39,W);arch(x+535,267,12,0,256,3,W);
    line(x+531,278,x+523,302,W);line(x+540,278,x+547,302,W);
    line(x+523,302,x+547,302,W);
    kas_text(f,x+461,325,"inside",-1,4,W,KAS_TEXT_HAND,453);
}

static void tracery(Page f,int x,int y,int r){
    arch(x,y,r,0,256,3,W);rim(x+1,y+1,r-4,W);
    arch(x,y,r-10,105,302,2,W);
    for(int i=0;i<12;i++){
        int a=i*256/12;
        line(x+dx(a,r+6),y+dy(a,r+6),x+dx(a,r-6),y+dy(a,r-6),W);
    }
    for(int i=0;i<6;i++){
        int a=i*256/6+(r>50?4:18);
        pen(x+dx(a,11),y+dy(a,11),x+dx(a,r-10),y+dy(a,r-10),3,W);
    }
    arch(x,y,10,0,256,3,W);
    line(x-16,y+1,x+16,y-1,W);line(x+1,y-16,x-1,y+16,W);
}

static void tallies(Page f,int x,int count){
    if(!count)return;
    int u=x+(count-1)/4*63+(count-1)%4*10+10;
    shape(B,{x-15,433},{u-1,429},{u+14,434},
            {u-2,472},{x-16,475},{x-26,470});
    for(int i=0;i<11;i++){
        int k=x-16+pick(i,23,u-x+20);
        int y=423+pick(i,25,12);
        cut(k,y,k+2,y+14,2,4,B);
        cut(k+1,y+37,k+2,y+52,4,1,B);
    }
    for(int i=0;i<count;i++){
        int a=x+(i/4)*63+(i%4)*10;
        int y=437+pick(i,71,8);
        if(i%4==3){
            pen(a-37,y+21,a+6,y-1,6,B);pen(a-37,y+21,a+6,y-1,4,W);
        }else{
            pen(a,y,a+3,y+25,6,B);cut(a,y,a+3,y+25,5,3,W);
        }
    }
}

static void letter(Page f){
    /* A final piece of mail pinned below the jamb. */
    shape(B,{9,378},{141,341},{167,429},{34,465});
    shape(LIGHT,{12,372},{139,339},{158,417},{31,450});
    shape(HATCH,{12,372},{139,339},{136,346},{89,407});
    pen(30,449,71,395,2,B);pen(155,417,101,386,2,B);
    pen(14,373,86,406,3,B);pen(86,406,137,341,3,B);
    dot(85,401,16,B);rim(85,401,11,W);
    shape(LIGHT,{85,394},{89,400},{85,407},{81,400});
    screw(f,77,361,7,41);
}

/* Silent reaction shot.  The first drawing is made while she sews.
 * At the workbench she checks the lock.  When the door opens she
 * looks up.  If it stays shut she turns to look at the reader. */
static void portrait(Page f,int done,int ring,int full){
    int id=(full||ring==2)?11:(ring==1?12:(done?15:1));
    const uint8_t *face=plates_buf()+id*KAS_FB_BYTES;
    for(int y=0;y<480;y++){
        int edge=228-y/9;
        /* The right panel is the oblique view of the lock, printed
         * in place from right to left without a second frame buffer. */
        for(int x=799;x>=edge;x--){
            int u=(x-edge)*800/(800-edge);
            kas_px(f,x,y,kas_px_get(f,u,y));
        }
        for(int x=0;x<edge-8;x++){
            int u=130+x,v=y;
            if(id==1){u=569-x*4/5;v=8+y*4/5;}
            if(id==11){u=322+x;v=7+y*9/10;}
            if(id==12){u=69+x*4/5;v=43+y*4/5;}
            kas_px(f,x,y,kas_px_get(face,u,v));
        }
        kas_hspan(f,edge-8,edge+2,y,B);
        kas_hspan(f,edge-5,edge-2,y,W);
    }
}

void draw_lock(uint8_t *f,int done,int style,int ring,int full){
    /* Stage two is the loose pinion, stage three its retaining screw. */
    if(done==2||done==3){
        folio(f,done==2?15:16,0,0,800,0);
        tallies(f,done==2?576:682,done);
        return;
    }
    int ready=done>=4,open=ready&&style&&ring==1;
    int slide=open?59:0;
    boards(f,slide);
    if(done>0){
        strikes(f);
        shell(f,slide);
    }else drawing(f,slide);
    if(!ready){
        tracery(f,slide+332,302,56);
        tracery(f,slide+436,303,39);
        if(done){
            arch(532,273,37,0,256,3,W);
            rim(532,273,33,W);
            line(506,273,558,273,W);
            line(532,246,532,300,W);
            kas_line_dash(f,212,219,467,219,16,6,W);
        }
    }else{
        bearings(f,slide);
        gear(f,slide+332,302,58,22,open?38:6);
        gear(f,slide+436,302,39,15,open?41:90);
        spring(f,slide+289,187);
        slider(f,slide,!open&&style!=0);
        escutcheon(f,slide+532,273,open);
    }
    lettering(f,slide,style,ready);
    if(ready)chain(f,slide,style&&ring==2);
    key(f,678+slide,ready);
    tallies(f,slide+283,done);
    gleam(f,slide+706,185,17);
    if(done>0)gleam(f,slide+569,145,18);
    if(ready)gleam(f,slide+555,232,12);
    if(full)letter(f);
    portrait(f,done,ring,full);
}
