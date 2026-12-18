/* The Night Ferry. A pocket directory from the steamship office.
 * Only the current turn's three reported sounds are printed on the right.
 * Cabin positions are fixed. Missing signals do not eliminate any cabin. */
#include "game.h"
#include "draw.h"
#include "font.h"

typedef uint8_t *Sheet;
enum {
    W=KAS_PAPER, B=KAS_INK,
    Haze=KAS_PAT(KAS_PAT_GREY,42),
    Coal=KAS_PAT(KAS_PAT_GREY,53),
    Tin=KAS_PAT(KAS_PAT_GREY,22)
};
#define rule(...) kas_line(f,__VA_ARGS__)
#define stroke(...) kas_line_thick(f,__VA_ARGS__)
#define wash(...) kas_rect_fill(f,__VA_ARGS__)
#define border(...) kas_rect(f,__VA_ARGS__)
#define disc(...) kas_disc(f,__VA_ARGS__)
#define ring(...) kas_circle(f,__VA_ARGS__)
#define oval(...) kas_ellipse_fill(f,__VA_ARGS__)
#define arc(...) kas_arc(f,__VA_ARGS__)
#define horiz(...) kas_hspan(f,__VA_ARGS__)

static void legend(Sheet f,int x,int y,const char *s,int size,int ink){
    x-=kas_text_width(s,-1,size)/2;
    y-=4*size;
    if(!(size&1)){x&=~1;y&=~1;}
    kas_text(f,x,y,s,-1,size,ink,KAS_TEXT_PLAIN,9);
}

static int grain(int seed,int t,int n){
    return (int)(kas_hash2(seed,t)%(uint32_t)n);
}

static void eyelet(Sheet f,int x,int y,int r){
    disc(x,y,r+1,B);disc(x,y,r,W);disc(x,y,r-2,B);
    kas_px(f,x-1,y-1,W);
}

/* The skyline stays behind the rigging. The valley between the
 * flagstaffs is left clear enough for the pilot's lamp. */
static void shore(Sheet f){
    for(int i=0;i<137;i++){
        int x=grain(0,i,524)+12,y=grain(1,i,72)+5;
        if(i%12==1){
            rule(x,y-3,x,y+3,W);horiz(x-2,x+2,y,W);
        }else kas_px(f,x,y,W);
    }
    disc(67,46,34,W);
    for(int i=0;i<135;i++){
        int x=grain(i,100,49)-24,y=grain(i,101,46)-23;
        if(x*x+y*y<780 && x+y<0)horiz(67+x,68+x,46+y,i%5==0?B:Haze);
    }
    for(int i=0;i<13;i++){
        int y=43+i*3,x=42+grain(i,37,75);
        horiz(x-21,x+10+grain(i,11,22),y,B);
        horiz(x-18,x+16,y+1,Haze);
        horiz(x-16,x+17,y+2,W);
    }
    for(int i=0;i<53;i++){
        int x=i*10+6,h=grain(2,i,30)+9,y=102-h;
        wash(x,y,x+9,110,B);horiz(x,x+8,y,Tin);
        rule(x,y,x,y+h,Tin);
        if(i%6==0)stroke(x+6,y-11,x+6,y,2,W);
        for(int v=y+4;v<103;v+=5){
            if(grain(x,v,3))horiz(x+3,x+4,v,W);
            if(grain(v,x,2))horiz(x+7,x+8,v,W);
        }
    }
    /* Ribbed domes and pointed smoke vents. */
    for(int k=0;k<2;k++){
        int x=k?499:45,y=k?65:72;
        disc(x,y,17,W);disc(x,y,15,B);
        wash(x-15,y,x+15,y+28,B);
        for(int i=1;i<4;i++)kas_ellipse(f,x,y,i*4,14,W);
        wash(x-15,y,x+15,y+18,B);
        stroke(x-19,y,x+19,y,3,W);
        for(int i=-15;i<=15;i+=5)rule(x+i,y+4,x+i,y+24,W);
        stroke(x,y-24,x,y-16,3,W);
        stroke(x,y-25,x,y-16,1,B);disc(x,y-26,2,W);
    }
    for(int x=9;x<531;x+=2){
        int y=94+kas_isin(x*2)/220;
        if(x>62&&x<480)continue;
        rule(x,y,x,y+10,B);
        kas_px(f,x,y,W);
    }
    for(int i=0;i<15;i++){
        int x=290+i*15,y=28-i+grain(380,i,6),s=i/2+7;
        oval(x,y,13+i,s,Coal);oval(x+5,y+2,15+i,s-2,Haze);
        for(int j=0;j<5;j++){
            int a=x+grain(i,j+1,28)-13,b=y+grain(i,j+23,14)-7;
            horiz(a,a+3+grain(j,i,11),b,j%3?Coal:Tin);
        }
    }
}

static void rail(Sheet f,int x1,int x2,int y){
    for(int x=x1;x<=x2;x+=7)rule(x,y-10,x,y,W);
    rule(x1,y-10,x2,y-10,W);rule(x1,y-6,x2,y-6,W);
}

static void funnel(Sheet f,int x,int y){
    for(int i=0;i<42;i++){
        int a=x-i/5,b=y+i;
        horiz(a-2,a+27,b,B);horiz(a,a+24,b,W);
        horiz(a+5,a+24,b,i<7||i==21||i==22?B:Tin);
        horiz(a+17,a+22,b,i==11||i==18?W:B);
    }
    wash(x-2,y-2,x+28,y,B);border(x-3,y-3,x+28,y+1,W);
    stroke(x-6,y+39,x-36,y+53,2,W);
    rule(x+23,y+19,x+43,y+44,W);
}

static void steamer(Sheet f){
    shore(f);
    /* Flag and stays. */
    rule(84,90,167,8,W);rule(167,8,280,73,W);
    rule(169,17,435,59,Haze);rule(433,27,479,92,W);
    for(int i=0;i<2;i++){
        int x=i?427:167,y=i?26:9;
        stroke(x,y,x-4,90,6,B);stroke(x,y,x-4,90,3,W);
        stroke(x-9,y+19,x+10,y+19,2,W);
        for(int j=0;j<32;j++){
            int b=y+3+kas_isin(10*j)/500;
            rule(x+j,b,x+j,b+8-j/5,W);
        }
        rule(x-10,y+19,x-26,83,W);
        rule(x+9,y+19,x+27,84,W);
    }
    /* Funnel, wheelhouse, promenade and lifeboats. */
    funnel(f,284,29);
    wash(180,62,381,93,B);border(180,62,381,93,W);
    for(int x=188;x<375;x+=16){
        wash(x,66,x+9,78,W);rule(x+3,66,x+3,77,B);
        if(x%7)rule(x+1,67,x+7,74,B);
    }
    wash(194,39,251,62,W);wash(200,43,246,57,B);
    for(int x=203;x<245;x+=9)wash(x,45,x+5,54,W);
    wash(189,37,256,40,W);rule(190,41,255,41,B);
    stroke(216,34,216,24,3,W);
    disc(216,24,5,B);disc(216,24,3,W);
    for(int i=0;i<5;i++){
        int a=i*25;
        rule(216+kas_icos(a)/130,24-kas_isin(a)/130,216+kas_icos(a)/88,24-kas_isin(a)/88,W);
    }
    wash(118,78,424,97,W);
    for(int x=124;x<415;x+=15){
        wash(x,81,x+10,95,B);
        rule(x+2,83,x+9,83,W);
        if(x%4)wash(x+3,86,x+8,92,Tin);
    }
    for(int i=0;i<2;i++){
        int x=330+49*i;
        rule(x+6,76,x+9,56,W);rule(x+37,76,x+34,56,W);
        oval(x+22,67,23,9,B);oval(x+22,67,21,7,W);
        wash(x-1,60,x+45,66,B);horiz(x+2,x+43,65,W);
        for(int j=0;j<3;j++)rule(x+11+j*11,66,x+8+j*11,74,B);
    }
    rail(f,74,117,93);rail(f,427,472,94);
    /* White icebreaker stripe, portholes and the wakes of the paddle. */
    for(int i=0;i<26;i++){
        int y=94+i,a=70+i*4/3,b=479-i*i/22;
        horiz(a-2,b+3,y,B);horiz(a,b,y,W);
        if(i>=3&&i<=20)horiz(a+4,b-3,y,B);
        if(i>12&&i<21)horiz(a+16,b-3,y,Coal);
    }
    for(int x=113;x<463;x+=14)disc(x,103,2,W);
    disc(264,114,32,B);arc(264,114,29,0,128,3,W);
    arc(264,114,23,0,128,1,W);
    for(int a=0;a<=128;a+=8){
        int dx=kas_icos(a),dy=kas_isin(a);
        stroke(264+dx/135,114-dy/135,264+dx/42,114-dy/42,2,W);
    }
    eyelet(f,264,114,9);
    for(int y=112;y<=137;y++){
        int first=y<121?3:1;
        for(int j=0;j<60/first;j++){
            int x=7+grain(y,j,520);
            if(y<120&&x>110&&x<425)continue;
            int a=y<121?W:(grain(y+55,j,6)<4?B:W);
            horiz(x,x+grain(j,y,9),y,a);
        }
    }
    for(int i=0;i<3;i++){
        int x=101-i*8,y=110-i*5;
        for(int j=1;j<9;j++)disc(x-j*5,y+j*j/6,3-j/4,W);
    }
    stroke(9,140,532,140,2,W);
}

/* The plan's bow points left on both decks. Each berth door opens
 * inwards on the printed side, without rotating the reference axes. */
static void shell(Sheet f,int y,int inset,int col){
    const int a=12+inset,b=532-inset,w=63-inset;
    const kas_pt ship[]={
        {a,y},{a+16,y-w/3},{a+54,y-2*w/3},{a+113,y-w+3},{a+141,y-w},
        {b-44,y-w},{b-18,y-w+7},{b-7,y-w+17},{b,y-w+38},
        {b,y+w-38},{b-7,y+w-17},{b-18,y+w-7},{b-44,y+w},
        {a+141,y+w},{a+113,y+w-3},{a+54,y+2*w/3},{a+16,y+w/3}};
    kas_poly_fill(f,ship,(int)(sizeof ship/sizeof ship[0]),col);
}

static void berth(Sheet f,int x,int y,int cabin,unsigned mistakes,int found){
    const char no[]={(char)('0'+cabin),0};
    int paper=found==cabin?B:W,ink=found==cabin?W:B;
    int crossed=!!(mistakes & (1u<<(cabin-1)));
    wash(x-44,y-21,x+44,y+21,paper);
    for(int sign=-1;sign<=1;sign+=2){
        int a=x+sign*44;
        for(int r=0;r<7;r++){
            horiz(a,a-sign*(7-r),y-21+r,B);
            horiz(a,a-sign*(7-r),y+21-r,B);
        }
        eyelet(f,x+sign*35,y,3);
        if(!crossed)for(int k=-1;k<=1;k+=2)rule(x+sign*18,y+5*k,x+sign*25,y+5*k,ink);
    }
    if(found==cabin){border(x-44,y-21,x+44,y+21,W);border(x-42,y-19,x+42,y+19,W);}
    /* Keep the number readable beside a heavy cancellation stamp. */
    if(crossed){
        stroke(x-25,y-10,x-7,y+10,4,B);
        stroke(x-25,y+10,x-7,y-10,4,B);
    }
    legend(f,x+crossed*14,y,no,4,ink);
}

static void deck(Sheet f,int cy,int upper,unsigned mistakes,int found){
    shell(f,cy,0,W);shell(f,cy,3,B);shell(f,cy,6,W);shell(f,cy,8,B);
    /* Central passage, bulkheads and grating at the narrow end. */
    stroke(130,cy-52,130,cy+52,2,W);
    stroke(338,cy-54,338,cy+54,2,W);
    stroke(234,cy-55,234,cy+55,2,W);
    horiz(130,515,cy-4,W);horiz(130,515,cy+4,W);
    wash(229,cy-3,239,cy+3,B);
    for(int x=150;x<493;x+=17)horiz(x,x+6,cy,Haze);
    for(int i=-3;i<=3;i++){
        int w=3-i*i/3,x=36+i*3;
        stroke(x,cy-w-1,x,cy+w+1,2,W);
    }
    for(int i=0;i<4;i++){
        int x=182+(i%2)*104,y=cy+(i<2?-29:29);
        berth(f,x,y,(upper?5:1)+i,mistakes,found);
    }
    for(int sign=-1;sign<=1;sign+=2){
        int y=cy+sign*29;
        for(int i=0;i<5;i++)horiz(492,507,y-10+i*5,Tin);
        legend(f,418,y,sign<0?"PORT":"STARBOARD",2,W);
        if(sign<0){
            for(int i=-1;i<=1;i+=2)eyelet(f,418+i*47,y,5);
        }
        for(int x=87;x<=113;x+=13)eyelet(f,x,cy+sign*32,4);
    }
    legend(f,88,cy,upper?"UPPER":"LOWER",2,W);
}

/* The three sound sources. */
static void horn(Sheet f,int x,int y){
    const kas_pt bell[]={{x-22,y-2},{x-3,y-7},{x+11,y-18},{x+11,y+18},
                         {x-3,y+7},{x-22,y+2}};
    kas_poly_fill(f,bell,6,W);
    rule(x-18,y+1,x+11,y+12,B);rule(x-4,y+3,x+11,y+7,B);
    oval(x+11,y,6,18,B);kas_ellipse(f,x+11,y,6,18,W);
    arc(x+12,y,10,-27,27,2,W);
    arc(x+12,y,16,-22,22,2,W);
    stroke(x-16,y+3,x-16,y+15,3,W);
}

static void cascade(Sheet f,int x,int y){
    for(int j=0;j<3;j++){
        int a=x-22+j*13,b=y-18+8*j;
        stroke(a-1,b,a+11,b,3,W);
        stroke(a+11,b,a+11,b+8,3,W);
        for(int i=0;i<3;i++)rule(a+2+i*3,b,a+2+i*3,b+11-i*2,W);
    }
    for(int i=0;i<3;i++)for(int k=0;k<3;k++){
        int a=x-23+i*16,b=y+9+k*5;
        stroke(a,b,a+6,b-2,2,W);stroke(a+6,b-2,a+12,b,2,W);
    }
}

static void bell(Sheet f,int x,int y){
    eyelet(f,x,y-17,5);disc(x,y+15,6,W);
    for(int i=0;i<=29;i++){
        int a=13-(i<10?(10-i)*(10-i)/12:0)+(i>19?(i-19)*(i-19)/13:0);
        horiz(x-a,x+a,y-17+i,W);
        if(i>2&&i<27)horiz(x-a+3,x+3,y-17+i,B);
    }
    horiz(x-17,x+18,y+9,B);
}

static void report(Sheet f,int row,unsigned heard,unsigned facts){
    static const char *const sites[]={"04  HORN","11  WEIR","15  BELL"};
    static const char *const clues[][2]={{"LOWER","UPPER"},{"PORT","STARBOARD"},{"BOW","STERN"}};
    int y=200+104*row;
    if(!row)horn(f,577,y);
    else if(row==1)cascade(f,577,y);else bell(f,577,y);
    legend(f,694,y-17,sites[row],2,W);
    if(heard & (1u<<row)){
        const char *s=clues[row][(facts>>(2-row))&1];
        legend(f,694,y+15,s,3,W);
    }else{
        for(int i=-2;i<=2;i++)stroke(687+i*25,y+14,699+i*25,y+14,3,W);
    }
    if(row<2)kas_line_dash(f,556,y+52,786,y+52,4,5,W);
}

void draw_berths(uint8_t *fb){
    Sheet f=fb;
    const unsigned heard=(unsigned)readout(71,0)&7u;
    const unsigned facts=(unsigned)readout(72,0)&7u;
    const unsigned mistakes=(unsigned)readout(73,0)&255u;
    int found=readout(67,0)>=7 && heard==7?(int)facts+1:0;
    kas_clear(f,B);
    steamer(f);
    for(int d=0;d<2;d++)deck(f,242+147*d,!d,mistakes,found);
    legend(f,183,160,"BOW",3,W);legend(f,286,160,"STERN",3,W);
    for(int i=-1;i<=1;i+=2){
        int x=i<0?20:520;
        stroke(x,160,x-i*99,160,2,W);
        stroke(x,160,x-i*10,154,2,W);stroke(x,160,x-i*10,166,2,W);
    }
    stroke(542,12,542,465,2,W);rule(547,10,547,465,W);
    stroke(558,15,782,15,2,W);
    eyelet(f,568,37,5);eyelet(f,775,37,5);
    legend(f,672,37,"NIGHT FERRY",2,W);
    legend(f,672,76,"CABINS",5,W);
    stroke(558,113,782,113,2,W);horiz(560,781,118,W);
    legend(f,672,137,"HEARD AT",2,W);
    for(int i=0;i<3;i++)report(f,i,heard,facts);
    stroke(12,469,787,469,2,W);
    for(int x=16;x<790;x+=42)eyelet(f,x,469,4);
}
