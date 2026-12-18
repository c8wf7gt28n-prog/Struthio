/* The Fourth Place. Scratchboard still life, re-laid from the current turn.
 * Seat indices run in reading order. The central strip belongs to nobody. */
#include "game.h"
#include "draw.h"
#include "font.h"

typedef uint8_t *Page;
enum { B=KAS_INK, W=KAS_PAPER, Zinc=KAS_PAT(KAS_PAT_GREY,21),
       Flax=KAS_PAT(KAS_PAT_GREY,32), Ash=KAS_PAT(KAS_PAT_GREY,47),
       Soot=KAS_PAT(KAS_PAT_GREY,56) };
#define dot(...) kas_disc(f,__VA_ARGS__)
#define arc(...) kas_arc(f,__VA_ARGS__)
#define ring(...) kas_circle(f,__VA_ARGS__)
#define oval(...) kas_ellipse_fill(f,__VA_ARGS__)
#define loop(...) kas_ellipse(f,__VA_ARGS__)
#define cut(...) kas_line(f,__VA_ARGS__)
#define dash(...) kas_line_dash(f,__VA_ARGS__)
#define stroke(...) kas_line_thick(f,__VA_ARGS__)
#define brush(...) kas_line_taper(f,__VA_ARGS__)
#define span(...) kas_hspan(f,__VA_ARGS__)
#define block(...) kas_rect_fill(f,__VA_ARGS__)
#define rim(...) kas_rect(f,__VA_ARGS__)
#define facet(a,p) kas_poly_fill(f,(a),sizeof(a)/sizeof((a)[0]),(p))
#define outline(a,p) kas_poly(f,(a),sizeof(a)/sizeof((a)[0]),(p))

static int pick(int x,int y,int count){return (int)(kas_hash2(x,y)%(unsigned)count);}
static void type(Page f,int x,int y,const char *s,int scale,int col){
    x-=kas_text_width(s,-1,scale)/2;
    y-=scale*4;
    if(!(scale&1)){x&=~1;y&=~1;}
    kas_text(f,x,y,s,-1,scale,col,KAS_TEXT_PLAIN,0);
}
static void star(Page f,int x,int y,int r,int ink){
    for(int s=-1;s<=1;s+=2){
        brush(x,y,x+s*r,y,r/2,1,ink);
        brush(x,y,x,y+s*(r+2),r/2,1,ink);
    }
}
static void screw(Page f,int x,int y,int r){
    dot(x+1,y+1,r+2,B);dot(x,y,r,W);dot(x+1,y+1,r-1,B);
    cut(x-r/2,y+r/2,x+r/2,y-r/2,W);
}
/* Charred plank, ends still wet. The growth lines part around knots. */
static void wood(Page f){
    for(int i=0;i<570;i++){
        int x=pick(40,i,807)-20,y=pick(340,i,455)+11,n=pick(222,i,114)+10;
        int a=pick(761,i,235);
        for(int j=0;j<n;j+=8){
            int v=y+kas_isin(a+j*2)/490;
            int w=y+kas_isin(a+(j+8)*2)/490;
            if(pick(38*i,j,11))cut(x+j,v,x+j+8,w,W);
        }
    }
    for(int k=0;k<20;k++){
        int x=pick(44,k,790)+5,y=pick(35,k,413)+28;
        for(int s=-1;s<=1;s+=2){
            int t=pick(k,71*s,55)+30;
            brush(x,y,x+s*t,y-1,24,1,B);
            cut(x,y+3*s,x+s*t,y-1,W);
            cut(x,y-7*s,x+s*t,y-1,W);
        }
        for(int j=0;j<4;j++)loop(x,y,7+6*j,3+2*j,W);
        oval(x,y,6,3,B);span(x-3,x+2,y,W);
    }
    for(int j=0;j<5;j++){
        int y=10+j*115;
        block(0,y-4,799,y+3,B);
        for(int i=0;i<105;i++){
            int x=pick(j,i,800),d=pick(i,j,33),v=pick(j+20,i,4);
            span(x,x+d,y-2+v,W);
            if(i%4==0)span(x-11,x-3,y+4,W);
        }
        if(j==4)continue;
        for(int s=0;s<2;s++)screw(f,s?786:14,y+pick(s,j,14)+39,6);
    }
}

static void steam(Page f,int x,int y,int n){
    for(int j=0;j<n;j++){
        int a=x+kas_isin(6*j)*(j+10)/3200,b=y-j;
        int w=1+(n-j)/12;
        if(j%23<20){
            span(a-w-2,a+w+2,b,B);
            span(a-w,a+w,b,j<11?W:Flax);
            kas_px(f,a-w,b,W);
        }
    }
}
static void kettle(Page f){
    int x=400,y=128;
    const kas_pt neck[]={{350,132},{332,109},{323,83},{309,74},{331,68},
                         {334,79},{356,100},{378,102},{365,152}};
    const kas_pt flare[]={{313,75},{327,72},{333,89},{354,116},{349,133},{324,85}};
    oval(x+8,y+9,61,61,B);
    facet(neck,W);facet(flare,B);
    cut(326,81,345,113,W);cut(330,81,349,110,W);
    stroke(308,74,331,68,7,B);stroke(308,74,331,68,4,W);cut(310,74,328,69,B);
    steam(f,317,66,51);steam(f,325,66,36);
    dot(x,y,59,B);dot(x,y,55,W);dot(x,y,53,B);
    for(int i=0;i<45;i++){
        int a=59+2*i,dx=kas_icos(a),dy=kas_isin(a);
        cut(x+dx*37/1024,y-dy*37/1024,x+dx*52/1024,y-dy*52/1024,W);
    }
    arc(x,y,48,84,145,5,W);arc(x,y,50,210,249,2,W);
    arc(x,y,40,214,303,1,W);arc(x,y,44,197,239,3,W);
    arc(x,y,42,-8,37,5,W);arc(x,y,48,-9,44,1,W);
    dot(x,y,36,W);dot(x,y,34,B);ring(x,y,31,W);
    for(int i=0;i<8;i++){
        int a=32*i,dx=kas_icos(a),dy=kas_isin(a);
        brush(x+dx/75,y+dy/75,x+dx/39,y+dy/39,6,1,W);
    }
    dot(x,y,13,B);dot(x,y,12,W);dot(x,y,9,B);arc(x,y,6,63,152,3,W);
    /* Black hinged handle and chipped enamel. */
    int h=98;
    arc(x,h,59,0,128,17,B);arc(x,h,59,13,115,13,W);arc(x,h,59,14,114,9,B);
    arc(x,h,61,48,104,2,W);
    for(int a=32;a<=96;a+=4){
        int u=kas_icos(a),v=kas_isin(a);
        cut(x+u*54/1024,h-v*54/1024,x+u/16,h-v/16,W);
    }
    for(int s=-1;s<=1;s+=2){
        int u=x+59*s;
        stroke(x+56*s,77,u,127,12,B);
        stroke(x+56*s,77,u,127,9,W);
        stroke(x+56*s+1,77,u+1,125,5,B);
        screw(f,u,127,6);
    }
    star(f,x+39,y-31,7,W);
}
static void key(Page f,int x,int y,int d){
    int u=x+d*37,v=y+63;
    stroke(x,y,u,v,14,B);stroke(x,y,u,v,10,W);stroke(x+1,y,u+1,v,5,B);
    for(int i=0;i<2;i++){
        int a=u-d*(6*i+3),b=v-10*i-3;
        stroke(a,b,a-14*d,b+8,6,W);cut(a,b,a-11*d,b+6,B);
    }
    for(int i=-1;i<=1;i++){
        int a=x+i*10,b=y+(i==0?-7:5)-d*i*5;
        dot(a,b,11,B);dot(a,b,9,W);dot(a,b,5,B);
    }
    screw(f,x,y+6,5);
}
/* The lock and the two addresses share a split ring. */
static void lock(Page f){
    int x=400,y=372;
    dot(x,y+6,57,B);
    arc(x,324,30,0,128,16,B);arc(x,324,30,0,128,12,W);
    arc(x,324,30,0,128,6,B);arc(x,324,31,71,122,1,W);
    for(int s=-1;s<=1;s+=2){
        int a=x+s*30;
        stroke(a,324,a,354,12,W);stroke(a+1,324,a+1,354,7,B);
        cut(a-1,324,a-1,354,W);
    }
    const kas_pt plate[]={{363,344},{437,344},{446,357},{446,396},{428,417},
                          {400,426},{372,417},{354,396},{354,357}};
    facet(plate,W);
    for(int i=0;i<17;i++){
        int v=372+i;
        cut(v,417+i/3,v-14,397-i,B);
    }
    dot(x,y+8,40,B);ring(x,y+8,37,W);ring(x,y+8,35,W);
    for(int i=0;i<32;i++){
        int a=i*8;
        dot(x+kas_icos(a)/34,y+8+kas_isin(a)/34,i%4?1:3,W);
    }
    dot(x,y+1,11,W);brush(x,y+9,x,y+24,7,14,W);
    for(int s=-1;s<=1;s+=2){
        screw(f,x+s*36,355,5);screw(f,x+s*36,393,4);
    }
    key(f,341,367,-1);key(f,459,367,1);
    arc(400,335,66,23,105,5,B);arc(400,335,66,23,105,2,W);
    arc(400,335,66,102,203,4,B);arc(400,335,66,102,203,2,W);
    arc(400,335,66,-22,33,4,B);arc(400,335,66,-22,33,2,W);
    arc(400,335,62,9,167,1,W);
}

static void tea(Page f,int x,int y,int side,int full){
    int a=x+side*32,b=y+17;
    dot(x+2,y+4,43,B);dot(x,y,41,W);dot(x,y,39,B);ring(x,y,35,W);
    for(int i=0;i<32;i++){
        int t=i*8;
        dot(x+kas_icos(t)/27,y+kas_isin(t)/27,i%4?1:2,W);
    }
    dot(a,b,13,B);dot(a,b,11,W);dot(a,b,6,B);
    dot(x,y,31,B);dot(x,y,29,W);dot(x,y,25,B);
    ring(x,y,23,W);arc(x,y,20,65,147,2,W);arc(x,y,18,84,122,1,W);
    arc(x,y,19,-54,-13,1,W);
    if(full){
        for(int i=0;i<13;i++)dot(x+pick(i,x,18)-10,y+pick(i,y,20)-10,i%4?0:1,W);
        steam(f,x,y-8,45);
    }else{
        ring(x,y,10,W);arc(x,y,13,215,296,2,W);
    }
}
static void fork(Page f,int x,int y,int sign){
    int a=x+sign*5;
    stroke(x,y-54,a,y+64,19,B);
    brush(x,y-29,a,y+62,5,13,W);brush(x+1,y-28,a+2,y+61,2,7,B);
    cut(x+1,y-29,a+2,y+61,W);
    dot(a,y+62,6,W);dot(a,y+62,4,B);dot(a,y+62,2,W);
    for(int i=0;i<4;i++)brush(x+6*i-9,y-59,x+6*i-8,y-33,2,4,W);
    for(int i=0;i<7;i++)span(x-10+i,x+10-i,y-33+i,W);
    stroke(x-3,y-24,x+4,y-24,2,W);
}
static void linen(Page f,int x,int y){
    /* The burned corner has eaten through the checked top fold. */
    const kas_pt cloth[]={{x-49,y-18},{x+18,y-39},{x+49,y+4},
                          {x+47,y+25},{x-17,y+44},{x-47,y+8}};
    facet(cloth,W);
    for(int j=0;j<3;j++){
        int a=x-47+j,b=y-17+j*10;
        brush(a,b,a+29,b+33,4,6,B);brush(a+29,b+33,a+89,b+14,6,4,B);
        cut(a+32,b+32,a+86,b+15,W);
    }
    for(int i=0;i<7;i++){
        int a=x-43+i*9,b=y-19-i*3;
        stroke(a,b,a+23,b+29,4,B);cut(a+1,b,a+24,b+29,W);
    }
    for(int i=0;i<4;i++){
        int a=x-42+i*6,b=y-12+i*7;
        stroke(a,b,a+62,b-20,3,B);cut(a,b,a+62,b-20,W);
    }
    for(int i=0;i<16;i++){
        int a=x-15+i*4,b=y+43-i*5/4;
        cut(a,b,a-1,b+pick(i,0,6)+4,W);
    }
    for(int i=0;i<13;i++){
        int a=x+26+i*2,b=y-30+i*2;
        dot(a,b,11+pick(i,1,6),B);
        if(i%2)dot(a-8,b+9,1,W);
    }
    for(int i=0;i<10;i++)dot(x+8+pick(13,i,19),y-19+pick(17,i,13),pick(21,i,4),B);
}
static void spoon(Page f,int x,int y){
    int a=x-17,b=y-25;
    brush(x-9,y-12,x+29,y+43,6,13,W);
    brush(x-8,y-11,x+31,y+44,2,7,B);
    cut(x-7,y-11,x+31,y+44,W);
    dot(x+29,y+43,8,W);dot(x+29,y+43,5,B);star(f,x+29,y+43,3,W);
    for(int i=-16;i<=18;i++){
        int u=a+i*2/3;
        int r=(int)kas_isqrt(360-i*i)*8/9;
        span(u-r,u+r,b+i,W);
        if(i>-14&&i<16)span(u-r+3,u+r-4,b+i,B);
        if(i>-11&&i<7)span(u-r+6,u-r+9-i/4,b+i,W);
        if(i>3&&i<12)span(u+r-8,u+r-7,b+i,W);
    }
    star(f,a+22,b-5,8,W);star(f,a+12,b-18,3,W);
}
static void ferry(Page f,int x,int y){
    const kas_pt fold[]={{x-57,y-15},{x-32,y-10},{x+3,y-41},{x+29,y-12},
                          {x+56,y-18},{x+29,y+24},{x-25,y+30}};
    const kas_pt crease[]={{x-51,y-11},{x+3,y+1},{x-23,y+25}};
    const kas_pt side[]={{x+5,y-36},{x+25,y-10},{x+4,y-5}};
    const kas_pt hull[]={{x-18,y+25},{x+52,y-14},{x+27,y+20}};
    facet(fold,W);facet(crease,B);facet(side,B);facet(hull,Flax);
    stroke(x-21,y+28,x+53,y-16,3,B);
    cut(x-35,y-9,x+4,y-2,B);cut(x-18,y+26,x+26,y+21,B);
    for(int i=0;i<4;i++){
        int a=x-42+6*i,b=y+36+i*4;
        span(a,a+8+i*6,b,W);span(a+31,a+62-i*9,b,W);
    }
}
static void tin(Page f,int x,int y){
    int a=x-15,b=y-15;
    /* Twisted cord winding twice under the bottom seam. */
    loop(x-12,y+33,35,9,W);loop(x-11,y+34,35,10,W);
    loop(x+13,y+43,20,6,W);cut(x+22,y+33,x+43,y+22,W);
    const kas_pt body[]={{a-20,b+20},{a+12,b+52},{a+52,b+12},{a+20,b-20}};
    oval(a+32,b+32,28,26,B);loop(a+32,b+32,28,26,W);
    facet(body,B);
    for(int i=1;i<6;i++){
        int u=a+6*i,v=b+6*i;
        oval(u,v,27,25,W);oval(u-2,v-2,27,25,B);
    }
    stroke(a-20,b+19,a+12,b+51,4,W);
    stroke(a+20,b-19,a+52,b+13,3,W);
    cut(a-13,b+23,a+18,b+54,W);
    cut(a+24,b-15,a+55,b+16,W);
    stroke(a+11,b+19,a+40,b+48,7,W);cut(a+12,b+18,a+41,b+47,B);
    cut(a+16,b+15,a+46,b+45,W);
    oval(a,b,31,29,B);oval(a,b,29,27,W);oval(a,b,26,24,B);
    loop(a,b,22,20,W);loop(a,b,19,17,W);
    screw(f,a,b,6);
    for(int i=0;i<3;i++){
        stroke(a,b+2,a-15,b+18,5-i*2,i==1?W:B);
        stroke(a-15,b+18,a-20,b+46,5-i*2,i==1?W:B);
    }
    cut(a-16,b+19,a-21,b+46,W);
}
static void ticket(Page f,int x,int y,int owner,int done){
    static const char *const names[]={"KAS","EIGHT","TEN","GLASS"};
    int paper=done?B:W,ink=done?W:B;
    block(x-85,y-22,x+86,y+23,B);
    block(x-82,y-20,x+82,y+20,W);
    block(x-80,y-18,x+80,y+18,paper);
    for(int i=-1;i<=1;i+=2){
        int u=x+i*82;
        dot(u,y,5,B);
        if(!done||i<0)for(int j=-12;j<=12;j+=5)dot(u-i*10,y+j,1,ink);
    }
    type(f,x-done*8,y, names[owner],4,ink);
    if(done){
        stroke(x+54,y,x+59,y+5,4,W);stroke(x+59,y+5,x+68,y-7,4,W);
    }
}
static void seat(Page f,int x,int y,int owner,int done,int target,int side){
    tea(f,x+side*118,y-23,-side,done);
    fork(f,x-side*101,y+10,-side);
    dot(x+1,y+7,86,B);dot(x,y,85,B);dot(x,y,82,W);dot(x,y,79,B);
    ring(x,y,76,W);ring(x,y,62,W);ring(x,y,60,W);
    if(target){
        dot(x,y,79,W);dot(x,y,68,B);
        for(int k=0;k<4;k++){
            int a=k*64;
            for(int i=-9;i<=9;i++){
                int w=14-(i<0?-i:i);
                int c=kas_icos(a)/1024,s=kas_isin(a)/1024;
                cut(x+69*c-i*s,y+69*s+i*c,x+(69-w)*c-i*s,y+(69-w)*s+i*c,W);
            }
        }
        for(int k=0;k<4;k++)arc(x,y,73,k*64+7,k*64+57,2,B);
    }else{
        for(int i=0;i<32;i++){
            int a=i*8,dx=kas_icos(a),dy=kas_isin(a);
            int u=x+dx*69/1024,v=y+dy*69/1024;
            if(i%4==0)star(f,u,v,4,W);
            else if(i%4==2)ring(u,v,3,W);
            else dot(u,v,1,W);
        }
    }
    if(done){
        switch(owner){
            case 0:linen(f,x,y);break;
            case 1:spoon(f,x-5,y-6);break;
            case 2:ferry(f,x,y);break;
            case 3:tin(f,x-1,y-6);break;
        }
    }else if(!target){
        for(int a=3;a<256;a+=16)
            arc(x,y,48,a,a+4,1,W);
        arc(x,y,44,66,110,1,W);arc(x,y,41,85,102,1,W);
    }
    ticket(f,x+side*71,y+67,owner,done);
}
static void strip(Page f,int held,int mask){
    static const char *const labels[]={"THE FOURTH PLACE","SCORCHED WOOL","WORN TEASPOON",
                                       "PAPER FERRY","TIN TELEPHONE"};
    block(0,217,799,262,B);
    for(int s=-1;s<=1;s+=2){
        int y=240+s*18;
        span(8,791,y,W);span(11,788,y+3*s,W);
        int x=400+s*209;
        star(f,x,240,10,W);
        for(int i=0;i<5;i++){
            int u=x+s*(16+i*6);
            cut(u,235,u+4*s,240,W);cut(u,245,u+4*s,240,W);
        }
        stroke(x+s*46,240,x+s*175,240,2,W);
    }
    for(int j=0;j<4;j++){
        int x=400+(j<2?-1:1)*(332-54*(j%2));
        dot(x,240,14,B);ring(x,240,11,W);
        if(mask&(1<<j))dot(x,240,8,W);
        else if(held==j+1)star(f,x,240,6,W);
    }
    type(f,400,240,labels[held],4,W);
}

void draw_table(uint8_t *fb){
    Page f=fb;
    int mask=readout(83,0),held=readout(82,0);
    if(held<0||held>4||(held&&(mask&(1<<(held-1)))))held=0;
    kas_clear(f,B);
    wood(f);
    kettle(f);
    lock(f);
    for(int j=0;j<4;j++){
        int owner=readout(84,j);
        if(owner<0||owner>3)continue;
        int done=(mask>>owner)&1;
        seat(f,j%2?622:178,j<2?116:364,owner,done,held&&!done,j%2?1:-1);
    }
    strip(f,held,mask);
}
