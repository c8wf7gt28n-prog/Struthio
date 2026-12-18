/* The night bell. All six states share a camera, a shelf and the same
 * chipped wall. Materials stay where Kas left them between visits. */
#include "game.h"
#include "folio.h"
#include "draw.h"
#include "font.h"

typedef uint8_t *Plate;
enum {
    W=KAS_PAPER, B=KAS_INK, PIT=KAS_PAT(KAS_PAT_CONCRETE,31),
    SHADE=KAS_PAT(KAS_PAT_GREY,50), HALF=KAS_PAT(KAS_PAT_GREY,32),
    EDGE=KAS_PAT(KAS_PAT_SHADOW,2), COAL=KAS_PAT_DARK
};
#define line(...) kas_line(f,__VA_ARGS__)
#define pen(...) kas_line_thick(f,__VA_ARGS__)
#define taper(...) kas_line_taper(f,__VA_ARGS__)
#define box(...) kas_rect_fill(f,__VA_ARGS__)
#define disc(...) kas_disc(f,__VA_ARGS__)
#define oval(...) kas_ellipse(f,__VA_ARGS__)
#define fill(...) kas_ellipse_fill(f,__VA_ARGS__)
#define arc(...) kas_arc(f,__VA_ARGS__)
#define shape(p,...) do {const kas_pt v[]={__VA_ARGS__};\
    kas_poly_fill(f,v,(int)(sizeof v / sizeof *v),p);} while(0)

static int grit(int x,int y,int lim){
    return (int)(kas_hash2(x,y)%(unsigned)lim);
}

/* Quadratic pen paths. Repeated black and white passes make a narrow
 * thread legible even where it crosses a polished surface. */
static void stroke(Plate f,int x,int y,int u,int v,int a,int b,int width,int ink){
    int p=x,q=y;
    for(int i=1;i<=32;i++){
        int j=32-i;
        int nx=(x*j*j+2*u*i*j+a*i*i+512)/1024;
        int ny=(y*j*j+2*v*i*j+b*i*i+512)/1024;
        pen(p,q,nx,ny,width,ink);
        p=nx;q=ny;
    }
}

static void bolt(Plate f,int x,int y,int r){
    disc(x,y,r+2,B);
    disc(x-1,y-1,r,PIT);
    disc(x+1,y+2,r-2,B);
    line(x-r+2,y+2,x+r-2,y-2,B);
    line(x-r+2,y+3,x+r-2,y-1,W);
}

static void wall(Plate f,int guarded){
    /* A shaft of light crosses the cracked plaster behind the sewing kit. */
    for(int y=0;y<349;y++){
        int left=548-7*y/5,right=730-4*y/11;
        for(int x=left-30;x<right;x++){
            int p=(x-left)*2+(340-y)/4+grit(x/8,y/27,45);
            if(p>188)p=188;
            if(grit(x,y,230)<p)kas_px(f,x,y,W);
        }
    }
    for(int i=0;i<480;i++){
        int x=grit(i,43,800),y=grit(i,71,343);
        taper(x,y,x-1,y+grit(i,3,16),1+grit(i,7,4),1,B);
    }
    for(int i=0;i<11;i++){
        int x=grit(i,41,590)+140,y=grit(i,87,220);
        for(int j=0;j<15;j++){
            int a=x-2+grit(i,j,13),b=y+grit(i*17,j,11);
            line(x,y,a,b,B);line(x+1,y,a+1,b,B);
            if(j==4||j==11)taper(x,y,x-9,y+16,2,1,B);
            x=a;y=b;
        }
    }
    /* Brass observation port. A sliding plate masks it when guarded. */
    disc(158,151,69,B);
    arc(158,151,67,240,113,2,W);
    arc(158,151,63,251,155,4,W);
    arc(158,151,62,170,226,1,W);
    disc(158,151,48,COAL);
    arc(158,151,49,117,300,3,W);
    disc(158,151,41,B);
    for(int i=0;i<8;i++)bolt(f,158+kas_icos(32*i)*56/1024,151+kas_isin(32*i)*56/1024,4);
    if(guarded){
        box(124,111,192,193,COAL);
        for(int i=0;i<5;i++){
            box(124,118+i*14,192,121+i*14,PIT);
            line(124,122+i*14,180,122+i*14,W);
        }
        arc(158,151,44,0,256,8,B);
    }else{
        arc(158,151,36,27,108,4,W);
        disc(175,136,7,W);disc(166,130,2,W);
        arc(158,151,33,186,228,2,W);
    }
    for(int k=0;k<2;k++){
        int x=718+24*k;
        box(x-4,0,x+12,353,B);box(x-2,0,x+2,353,PIT);
        line(x+11,0,x+11,353,W);
        for(int y=69;y<335;y+=188){
            box(x-7,y,x+14,y+21,B);box(x-6,y,x+5,y+16,EDGE);
            line(x-6,y-1,x+14,y-1,W);bolt(f,x,y+8,4);
        }
    }

    /* Worn wooden shelf, thrown shadow, the line of the wall. */
    box(42,344,766,479,B);
    shape(PIT,{344,348},{764,348},{765,457},{168,457});
    for(int j=0;j<570;j++){
        int x=grit(j,45,790),y=349+grit(j,31,113);
        taper(x,y,x+grit(j,93,92),y-grit(j,68,3),grit(j,38,3),1,B);
    }
    pen(355,346,759,346,2,W);
    pen(131,382,776,380,4,B);
    pen(51,426,786,425,4,B);
    pen(65,458,717,458,3,W);
    line(137,466,613,466,W);
}

static void cuff(Plate f,int cut){
    /* A folded coat sleeve with a turned cuff and fraying edge. */
    shape(B,{23,220},{159,227},{209,243},{245,258},{276,305},
             {245,336},{265,344},{347,421},{380,484},{36,484});
    shape(SHADE,{26,234},{153,227},{204,253},{168,264},{77,257});
    taper(50,230,149,224,3,1,W);taper(149,224,228,249,2,5,W);
    shape(PIT,{180,236},{230,247},{262,294},{229,302},{151,280},{85,292},{148,260},{220,273});
    shape(B,{118,266},{187,283},{164,279},{240,296},{178,288},{129,281});
    taper(97,246,183,266,8,1,B);taper(148,229,234,266,1,8,B);
    taper(86,281,146,265,1,4,W);
    shape(EDGE,{46,321},{192,283},{250,296},{208,328},{117,313});
    shape(B,{38,326},{158,296},{237,306},{161,304},{78,329});
    /* Curved stitched facing. */
    stroke(f,37,368,93,295,248,305,20,B);
    stroke(f,37,366,93,299,248,304,3,W);
    stroke(f,37,383,93,310,235,318,1,W);
    for(int i=0;i<18;i++){
        int x=67+i*10,y=310+(17-i)*(17-i)/9;
        if(i<13||!cut)pen(x,y,x+4,y-1,2,W);
        else disc(x,y,1,W);
    }
    for(int j=0;j<37;j++){
        int x=grit(j,0,135)+68,y=360+grit(j,1,113);
        line(x,y,x+grit(j,4,20),y-6,W);
    }
    for(int j=0;j<2;j++){
        int x=117+64*j,y=373-j*19;
        disc(x,y,23,B);
        arc(x,y,21,0,238,3,W);
        arc(x,y,16,116,332,2,W);
        for(int k=-1;k<=1;k+=2)for(int l=-1;l<=1;l+=2)disc(x+5*k,y+5*l,2,W);
        line(x-5,y-5,x+5,y+5,W);line(x-5,y+5,x+5,y-5,W);
    }
    taper(222,369,307,435,6,1,W);
    taper(230,366,297,414,2,5,EDGE);
    for(int j=0;j<7;j++){
        int x=241+grit(j,61,13),y=295+grit(j,34,16);
        stroke(f,x,y,271+j,300-j*3,267+grit(j,14,22),300+grit(j,63,18),1,W);
    }
}

static void tools(Plate f){
    /* Standing spool with a needle through it. */
    fill(302,409,91,11,B);
    fill(319,396,43,15,B);fill(318,392,39,13,W);
    box(285,320,351,391,B);
    for(int y=322;y<=388;y+=3){
        stroke(f,287,y,308,y+18,346,y-1,1,W);
    }
    fill(318,320,43,15,B);fill(318,317,42,13,PIT);
    fill(318,318,30,8,B);fill(318,316,29,8,EDGE);
    fill(318,316,11,5,B);
    pen(315,316,367,218,7,B);
    taper(315,316,367,218,1,4,W);
    pen(364,224,373,209,9,B);
    pen(364,224,373,209,5,W);
    pen(364,224,373,209,1,B);

    /* Two eyes, pivot and opposing steel blades of the scissors. */
    for(int k=0;k<2;k++){
        int x=438-10*k,y=367+48*k;
        fill(x,y+3,48,25,B);
        fill(x,y,47,22,EDGE);fill(x,y,44,19,B);
        fill(x,y,34,12,PIT);
        oval(x,y,37,15,W);
        pen(x+35,y,545,387,15,B);
        pen(x+35,y-3,545,384,3,W);
        pen(x+35,y-2,545,385,1,B);
    }
    shape(B,{500,400},{534,375},{732,360},{710,373},{569,398});
    shape(PIT,{532,391},{555,380},{716,363},{629,384});
    shape(B,{505,373},{573,386},{733,419},{690,423},{567,412},{539,401});
    shape(HALF,{525,377},{575,390},{694,414},{566,399});
    taper(519,381,693,416,4,1,W);
    bolt(f,542,390,9);
}

static void spare_screw(Plate f){
    /* Match the turned lip and the single slot of the eventual clapper. */
    fill(549,453,89,5,B);
    pen(492,445,581,445,14,B);
    pen(498,442,580,442,3,W);
    for(int j=0;j<10;j++){
        int x=496+j*7;
        pen(x-4,437,x+2,451,4,B);
        line(x-3,438,x+3,451,W);
    }
    box(571,430,583,459,B);
    fill(584,444,10,16,B);
    fill(585,444,7,14,PIT);
    fill(584,445,6,12,B);
    pen(583,436,586,453,2,W);
    line(573,433,580,433,W);
}

/* The cord slides over the brass rim. The hook above the pin is fixed. */
static void pulley(Plate f){
    pen(470,-6,470,53,16,B);pen(466,-6,466,55,3,W);
    pen(473,0,473,48,1,W);
    disc(470,88,51,B);disc(470,88,46,PIT);disc(470,88,44,B);
    arc(470,88,39,0,256,2,W);disc(470,88,34,SHADE);
    for(int t=0;t<256;t+=32){
        int x=470+kas_icos(t)*32/1024,y=88+kas_isin(t)*32/1024;
        pen(470,88,x,y,8,B);pen(469,87,x-1,y-1,2,W);
    }
    disc(470,88,17,B);bolt(f,470,88,12);
    arc(470,88,48,58,170,2,W);
}

static void loose(Plate f){
    for(int w=6;w>=2;w-=4){
        int ink=(w==6)?B:W;
        stroke(f,238,302,344,151,407,193,w,ink);
        stroke(f,407,193,447,239,406,249,w,ink);
        stroke(f,406,249,384,247,397,198,w,ink);
        stroke(f,397,198,424,119,365,217,w,ink);
    }
}

static void cable(Plate f){
    for(int w=7;w>=3;w-=4){
        int ink=w==7?B:W;
        stroke(f,238,302,324,127,435,52,w,ink);
        arc(470,88,50,353,135,w,ink);
        pen(520,90,520,136,w,ink);
    }
}

/* Axial light bands follow the rolled enamel, with fine horizontal scuffs. */
static void cup(Plate f,int y,int bell,int reply){
    int end=y+136;
    for(int k=0;k<3;k++){
        int w=(k==0)?31:k==1?20:12,ink=k==1?W:B;
        stroke(f,602,y+26,706,y-1,692,y+63,w,ink);
        stroke(f,692,y+63,691,y+114,617,y+106,w,ink);
    }
    fill(520,y,84,14,B);fill(520,y,81,12,PIT);
    fill(520,y,71,8,B);oval(520,y,68,6,W);
    for(int h=0;h<136;h++){
        int r=85+h*27/136;
        int dy=y+h;
        kas_hspan(f,520-r-3,520+r+3,dy,B);
        for(int i=-r;i<=r;i++){
            int x=520+i,t=i*100/r,s=grit(x,dy,7);
            int bright=0;
            if(t< -96 || t>96)bright=2;
            if(t> -89 && t< -65)bright=s>2?2:1;
            if(t> -72 && t< -28)bright=2;
            if(t> -28 && t< -11)bright=s>3?1:2;
            if(t>=-10 && t<20 && (t+100)%3==0)bright=1;
            if(t>=52&&t<=55)bright=1;
            if(t>77&&t<83)bright=2;
            if(bright)kas_px_pat(f,x,dy,bright==1?EDGE:PIT);
        }
    }
    for(int j=0;j<73;j++){
        int a=grit(j,6,159)+436,b=grit(j,9,129)+y;
        line(a,b,a+grit(j,17,14),b-1,(a>518&&j%3==0)?W:B);
    }
    stroke(f,435,y+6,520,y-12,605,y+6,7,B);
    stroke(f,435,y+4,520,y-15,605,y+4,3,W);
    stroke(f,430,y+32,511,y+13,610,y+32,3,B);
    stroke(f,430,y+34,511,y+15,610,y+34,1,W);
    stroke(f,411,y+121,519,y+66,629,y+121,4,B);
    stroke(f,411,y+123,519,y+68,629,y+123,1,W);
    fill(520,end,119,32,B);fill(520,end-3,115,32,PIT);
    fill(520,end-2,109,28,B);oval(520,end,111,28,B);
    fill(520,end,101,23,SHADE);
    fill(520,end-3,99,19,B);
    stroke(f,418,end-6,496,end-44,618,end-6,1,W);
    stroke(f,429,end+12,526,end+41,611,end+12,2,W);
    /* Eye bolt and knot. */
    disc(520,y-9,14,B);disc(520,y-10,12,W);disc(520,y-10,8,B);
    pen(508,y+1,532,y+1,7,B);pen(509,y,531,y,2,W);
    if(bell){
        /* The screw head hangs below the rolled lip. */
        int x=reply?550:520;
        pen(520,end-17,x,end+53,15,B);
        pen(519,end-17,x-1,end+53,6,W);
        for(int i=0;i<10;i++){
            int a=520+(x-520)*(i+1)/10;
            pen(a-6,end-6+i*6,a+6,end-12+i*6,3,B);
            line(a-6,end-5+i*6,a+6,end-11+i*6,W);
        }
        fill(x,end+56,21,10,B);box(x-20,end+51,x+20,end+58,B);
        fill(x,end+51,19,7,W);
        fill(x,end+54,16,6,B);
        oval(x,end+58,18,7,W);
        pen(x-10,end+61,x+10,end+56,2,W);
    }
    if(reply){
        for(int i=0;i<3;i++){
            arc(531,end-15,135+i*15,143,166,6,B);
            arc(531,end-15,135+i*15,143,166,3,W);
            arc(509,end-15,135+i*15,218,241,6,B);
            arc(509,end-15,135+i*15,218,241,3,W);
        }
    }
}

void draw_wire(uint8_t *fb,int stage,int answered,int wet,int guarded){
    Plate f=fb;
    kas_clear(f,B);
    wall(f,guarded);
    /* Raking light cuts across the bench. Keep her hands behind the tools. */
    const uint8_t *face=plates_buf()+(stage<2?1:stage<4?17:18)*KAS_FB_BYTES;
    for(int y=0;y<344;y++){
        int x0=stage?48:217+y/5;
        int right=stage?372-y/6:710;
        for(int x=x0;x<right;x++){
            int sx=stage?(stage==2?137:41)+x-48:312+(x-x0)*92/100;
            int sy=stage?y:y+28;
            int z=stage?right-1-x:x-x0;
            if(z>grit(x,y,17))kas_px(f,x,y,kas_px_get(face,sx,sy));
        }
    }
    cuff(f,stage>0);tools(f);
    if(stage<5)spare_screw(f);
    if(stage>=2)pulley(f);
    if(stage>=3)cup(f,stage>=4?145:190,stage>=5,stage>=5&&answered);
    if(stage>=4)cable(f);
    else if(stage>0)loose(f);
    if(stage==1||stage==3||stage==5){
        int active=stage==5 && answered;
        int page=stage==1?17:stage==3?18:19;
        if(stage==5&&!active)folio(f,page,139,6,646,0);
        else folio(f,page,0,0,800,0);
        if(active)for(int k=0;k<3;k++){
            arc(598,124,70+k*13,225,276,6,B);
            arc(598,124,70+k*13,225,276,3,W);
        }
    }
    if(guarded){
        for(int i=0;i<3;i++){
            box(692,23+i*11,732,33+i*11,B);
            line(695,25+i*11,730,25+i*11,W);
        }
    }
    if(wet){
        for(int y=429;y<480;y++){
            int shift=grit(y,51,31)-15;
            for(int x=49;x<752;x++){
                int sy=428-(y-429)*2;
                int b=kas_px_get(f,x+shift,sy);
                kas_px(f,x,y,grit(x/17,y,4)?b:B);
            }
            int a=60+grit(y,412,642);
            line(a,y,a+grit(9,y,50),y,W);
        }
        kas_line_dash(f,43,429,749,429,22,5,W);
    }
    box(55,10,331,51,B);
    kas_text(f,65,17,"THE NIGHT BELL",-1,3,W,KAS_TEXT_PLAIN,9);
    for(int i=0;i<2;i++){
        int x=i?751:0;
        box(x,0,x+48,479,B);
        line(i?754:45,0,i?754:45,479,W);
        for(int y=10;y<480;y+=42){
            box(x+11,y,x+34,y+17,W);
            box(x+9,y+2,x+36,y+15,W);
        }
    }
}
