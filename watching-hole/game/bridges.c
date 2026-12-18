/* The Second Address. A plan engraved on the face of the ticket clock.
 * Reconstruct the brass counters from the selected turn, never the UI. */
#include "game.h"
#include "draw.h"
#include "font.h"

typedef uint8_t *Ink;
enum {
    B=KAS_INK, W=KAS_PAPER,
    Felt=KAS_PAT(KAS_PAT_GREY,55), Steel=KAS_PAT(KAS_PAT_GREY,38)
};
#define stroke(...) kas_line(f,__VA_ARGS__)
#define pen(...) kas_line_thick(f,__VA_ARGS__)
#define box(...) kas_rect_fill(f,__VA_ARGS__)
#define rim(...) kas_rect(f,__VA_ARGS__)
#define disc(...) kas_disc(f,__VA_ARGS__)
#define oval(...) kas_ellipse_fill(f,__VA_ARGS__)
#define ring(...) kas_circle(f,__VA_ARGS__)
#define arc(...) kas_arc(f,__VA_ARGS__)
#define lens(...) kas_ellipse(f,__VA_ARGS__)
#define bar(...) kas_hspan(f,__VA_ARGS__)

static int pick(int seed,int i,int n){return (int)(kas_hash2(seed,i)%(unsigned)n);}
static int dx(int r,int a){return r*kas_icos(a)/1024;}
static int dy(int r,int a){return -r*kas_isin(a)/1024;}
static void text(Ink f,int x,int y,const char *s,int scale,int col){
    x-=kas_text_width(s,-1,scale)/2;y-=4*scale;
    if(scale==2){x&=~1;y&=~1;} /* one full dot per stroke at half size */
    kas_text(f,x,y,s,-1,scale,col,KAS_TEXT_PLAIN,0);
}
static void quad(Ink f,int x,int y,int a,int b,int c,int d,int u,int v,int col){
    const kas_pt p[]={{x,y},{a,b},{c,d},{u,v}};
    kas_poly_fill(f,p,4,col);
}
static void bolt(Ink f,int x,int y,int r){
    disc(x,y,r+1,B);disc(x,y,r,W);disc(x+1,y+1,r-1,B);
    stroke(x-r/2,y+r/2,x+r/2,y-r/2,W);
}

/* Break the highlights into little reflected strokes. A low row of
 * cross-braced iron spans sits behind the four walking bridges. */
static void basin(Ink f){
    for(int i=0;i<350;i++){
        int x=pick(22,i,800),y=pick(23,i,135);
        if(i%11==0){stroke(x,y-2,x,y+2,W);bar(x-2,x+2,y,W);}
        else kas_px(f,x,y,W);
    }
    for(int k=0;k<14;k++){
        int x=k*61-18,h=pick(k,122,47);
        pen(x,139,x,88-h,5,W);pen(x,138,x,90-h,3,B);
        stroke(x-4,95-h,x+4,95-h,W);
        int y=88-h;
        for(int i=1;i<=61;i++){
            int v=88-h+(h-pick(k+1,122,47))*i/61+i*(61-i)/83;
            stroke(x+i-1,y,x+i,v,W);
            if(i%8==0)stroke(x+i,v,x+i,129,W);
            y=v;
        }
        pen(x,123,x+61,123,4,B);
        bar(x,x+61,121,W);bar(x,x+61,125,W);
        arc(x+30,156,29,2,126,2,W);
    }
    for(int i=0;i<1610;i++){
        int x=pick(i,440,800), y=163+pick(i,441,224);
        int d=(x+23)%61;
        if(d<7||i%6==0)bar(x,x+1+pick(i,78,3+y/60),y,W);
    }
    for(int k=0;k<9;k++){
        int x=pick(k,155,800),y=172+pick(k,268,193);
        for(int i=0;i<10;i++){
            int a=pick(x,i,25)-12;
            kas_line_dash(f,x+a-14,y+3*i,x+a+10,y+3*i,8,6,W);
        }
    }
}

/* Four two-railed walks, on pilings. Their lengths shrink behind the
 * face of the clock. The path brightens as each crossing is recorded. */
static void bridge(Ink f,int sign,int front,int seen){
    int x=400+sign*56,y=219+front*13;
    for(int i=17;i<155;i+=46){
        int u=x+sign*i,v=y+front*i*6/11;
        box(u-8,v,u+7,v+52,B);rim(u-8,v,u+7,v+52,W);
        box(u-5,v,u-2,v+51,Steel);
        pen(u,v+28,u+sign*19,v+front*10,2,W);
        pen(u,v+28,u-sign*19,v-front*10,2,W);
    }
    for(int i=0;i<=170;i++){
        int u=x+sign*i,v=y+front*i*6/11;
        int h=13+front*i/26;
        stroke(u,v-h-3,u,v+h+13,B);
        stroke(u,v-h,u,v+h,seen?W:Steel);
        if(i%9==3||i%9==4)stroke(u,v-h,u,v+h,B);
        if(i%4==0)stroke(u,v+h+5,u,v+h+10,W);
    }
    for(int i=-1;i<=1;i+=2){
        int u=x+sign*170,v=y+front*170*6/11;
        int a=y+i*13,b=v+i*(13+front*6);
        pen(x,a,u,b,6,B);pen(x,a,u,b,2,W);
        if(i==1)pen(x,a+12,u,b+12,2,W);
        for(int j=0;j<=170;j+=15){
            int k=x+sign*j,t=a+(b-a)*j/170;
            pen(k,t,k,t-16,5,B);pen(k,t,k,t-16,2,W);
            disc(k,t-16,3,W);
        }
        pen(x,a-14,u,b-14,5,B);pen(x,a-14,u,b-14,2,W);
    }
    if(seen){
        int u=x+sign*96,v=y+front*96*6/11;
        disc(u,v-30,7,B);disc(u,v-30,5,W);
        stroke(u-9,v-31,u-14,v-32,W);stroke(u+9,v-31,u+14,v-32,W);
        stroke(u,v-40,u,v-45,W);
    }
}
static void gallery(Ink f,int x,int y,int r,int h,int lit){
    arc(x,y-h,r,0,128,4,W);arc(x,y-h,r,0,128,2,B);
    box(x-r-2,y-h,x+r+2,y,W);
    disc(x,y-h,r-2,lit?W:Steel);box(x-r+2,y-h,x+r-2,y,lit?W:Steel);
    for(int i=-r+2;i<=r-2;i+=6)stroke(x+i,y-h,x+i,y,B);
    pen(x-r,y-h,x+r,y-h,3,B);pen(x,y-h,x,y,3,B);
}
static void brick(Ink f,int x,int y,int w,int h){
    box(x-1,y-1,x+w+1,y+h+1,W);box(x,y,x+w,y+h,B);
    for(int j=0;j<h;j+=4)for(int i=0;i<w-6;i+=9){
        int u=x+i+(j%8?3:0);
        if(pick(u,y+j,7)<3)bar(u,u+5,y+j,W);
    }
}
static void roof(Ink f,int x,int y,int w,int h){
    quad(f,x,y,x+w,y-h,x+w+1,y-h,x+2*w,y,B);
    pen(x-2,y,x+w,y-h,5,W);pen(x+w,y-h,x+2*w+2,y,5,W);
    pen(x,y,x+w,y-h,2,B);pen(x+w,y-h,x+w*2,y,2,B);
    for(int i=7;i<w-5;i+=7)bar(x+i,x+i,y-(i*h/w)+3,W);
}
static void laundry(Ink f){
    for(int i=0;i<3;i++){
        int x=40+i*31,y=23+i*10;
        brick(f,x,y,13,62);box(x,y,x+2,y+57,W);
        box(x-3,y-2,x+16,y+3,B);rim(x-3,y-2,x+16,y+3,W);
        for(int j=0;j<13;j++){
            int u=x+7+j*2,v=y-4-j*2;
            kas_ellipse_fill(f,u,v,3+j,1+j/3,Steel);
        }
    }
    brick(f,29,71,128,48);
    for(int i=0;i<3;i++){
        int x=25+43*i;
        roof(f,x,71,23,21);
        disc(x+23,64,3,W);
        gallery(f,x+23,117,14,23,1);
    }
    /* Swaying sheets pinned to a sagging line. */
    for(int i=0;i<2;i++){
        int x=115+i*102;
        pen(x,115,x,38-i*14,6,B);pen(x,115,x,38-i*14,2,W);
        disc(x,38-i*14,4,W);
    }
    int b=40;
    for(int j=1;j<=102;j++){
        int a=40-j/7+j*(102-j)/222;
        stroke(114+j,b,115+j,a,W);b=a;
    }
    for(int i=0;i<3;i++){
        int x=120+i*33,y=40-(x-115)/7+(x-115)*(217-x)/222;
        int h=36+i*6;
        for(int j=0;j<30;j++){
            int a=x+j,b=y+(11-i*12)*j/36,z=b+h+kas_isin(14*j)/310;
            stroke(a,b,a+4,z,B);stroke(a,b,a+4,z-2,W);
            if(j==6||j==8||j==22)stroke(a+1,b+3,a+4,z-7,B);
        }
        for(int k=0;k<2;k++)pen(x+5+k*20,y-3-i*k*4,x+6+k*20,y+4-i*k*4,2,B);
    }
}
static void cinema(Ink f){
    /* A star at the crown, segmented dome and a canopy of bare bulbs. */
    const int x=674;
    for(int k=-1;k<=1;k+=2){
        int a=x+77*k;
        quad(f,a-3,69,a+2,69,a+46*k,3,a+20*k,0,Steel);
        brick(f,a-16,61,32,57);
        for(int j=0;j<5;j++)box(a-11,65+6*j,a+11,67+6*j,W);
        box(a-9,97,a+8,118,W);box(a-6,98,a+5,118,B);
    }
    oval(x,71,62,47,W);oval(x,71,59,45,B);
    for(int i=0;i<5;i++)lens(x,71,11*i+6,44,W);
    for(int i=0;i<4;i++)bar(x-62,x+62,62+3*i,W);
    box(x-59,70,x+59,119,B);
    disc(x,18,9,B);
    for(int i=0;i<5;i++)pen(x,18,x+dx(10,64+51*i),18+dy(10,64+51*i),3,W);
    for(int i=-1;i<=1;i++)gallery(f,x+i*33,118,13,20,1);
    box(x-75,47,x+75,76,B);rim(x-75,47,x+75,76,W);
    for(int k=0;k<=1;k++)for(int i=-70;i<=70;i+=7)disc(x+i,51+21*k,2,W);
    for(int k=-1;k<=1;k+=2){
        for(int i=0;i<4;i++)pen(x+k*31,58+i*3,x+k*(62-i*8),58+i*3,2,W);
        disc(x+k*11,61,10,W);disc(x+k*11,61,4,B);
        for(int i=0;i<5;i++)disc(x+k*11+dx(6,i*51),61+dy(6,i*51),2,B);
    }
}
static void orchard(Ink f,int x,int y,int r){
    for(int i=0;i<7;i++){
        int a=12+i*18,u=x+dx(r,a),v=y+dy(r,a);
        pen(x,y+10,u,v,3,B);
        disc(u,v,7,B);
        for(int j=0;j<5;j++){
            int k=j*51;
            pen(u,v,u+dx(11,k+a),v+dy(11,k+a),4,B);
        }
        if(i%2==0){disc(u,v+3,5,B);disc(u,v+3,3,W);}
    }
    pen(x,y-1,x,y+23,6,B);stroke(x+2,y+7,x+2,y+21,W);
}
static void glasshouse(Ink f){
    int x=123;
    for(int k=-1;k<=1;k+=2){
        int u=x+k*64;
        oval(u,265,36,43,W);box(u-36,263,u+36,309,W);
        for(int j=1;j<=3;j++)lens(u,265,j*11,41,B);
        for(int j=-3;j<=3;j++)pen(u+j*11,264,u+j*11,304,2,B);
        orchard(f,u+6*k,283,17);
        for(int i=0;i<4;i++)bar(u-35,u+35,259+i*14,B);
        rim(u-36,265,u+36,309,B);
        pen(u,224,u,213,2,W);disc(u,212,3,W);
    }
    oval(x,261,50,69,B);box(x-50,261,x+50,305,B);
    oval(x,261,47,66,W);box(x-47,261,x+47,305,W);
    for(int j=1;j<5;j++){
        lens(x,261,10*j+4,64,B);lens(x,261,10*j+3,64,B);
    }
    for(int i=1;i<6;i++){
        int y=195+i*10,r=47*kas_isqrt((unsigned)(66*66-(261-y)*(261-y)))/66;
        pen(x-r,y,x+r,y,2,B);
    }
    box(x-43,259,x+43,305,W);
    for(int j=-3;j<=3;j++)pen(x+j*13,260,x+j*13,303,2,B);
    for(int k=-1;k<=1;k+=2)orchard(f,x+23*k,283,19);
    box(x-46,252,x+46,259,B);bar(x-46,x+46,255,W);
    box(x-46,299,x+46,307,B);bar(x-49,x+49,303,W);
    gallery(f,x,307,11,25,0);pen(x,258,x,190,2,B);
    box(x-10,188,x+10,199,B);rim(x-10,188,x+10,199,W);
    for(int k=-1;k<=1;k++)box(x+k*5-1,190,x+k*5+1,197,W);
    pen(x,188,x,180,2,W);disc(x,178,3,W);
}
static void terminus(Ink f){
    int x=669;
    /* The train comes out of the left arch towards the viewer. */
    for(int j=-1;j<=1;j+=2){
        int u=x+j*74;
        brick(f,u-18,224,36,87);roof(f,u-20,224,20,22);
        box(u-13,228,u+13,270,B);gallery(f,u,269,8,22,1);
        box(u-20,270,u+20,275,W);bar(u-20,u+20,273,B);
        gallery(f,u,308,11,16,0);
    }
    box(x-54,240,x+54,310,B);
    for(int i=0;i<6;i++)arc(x,251,44+2*i,0,128,1,W);
    for(int k=0;k<17;k++){
        int a=8*k;
        pen(x,251,x+dx(47,a),251+dy(47,a),2,W);
    }
    for(int k=-1;k<=1;k+=2){
        int u=x+43*k;
        pen(u,251,u,307,5,W);pen(u,252,u,307,2,B);
        for(int i=1;i<4;i++)bar(u-8,u+8,235+18*i,W);
    }
    for(int i=0;i<16;i++){
        int u=x+25+i*3,y=245+i*2;
        box(u,241,u+2,y,B);bar(u,u+1,y,W);
    }
    int a=x-11;
    box(a-29,245,a+31,301,B);rim(a-30,244,a+31,301,W);
    for(int k=-1;k<=1;k+=2)box(a+18*k-8,250,a+18*k+8,266,W);
    box(a-10,220,a+10,269,W);box(a-7,220,a+6,268,B);
    box(a-14,221,a+14,226,B);rim(a-14,221,a+14,226,W);
    for(int j=0;j<16;j++){
        int u=a+j*4,y=217-j*6/5-pick(63,j,10),r=5+j/2;
        disc(u,y,r+1,B);disc(u,y,r,W);
        arc(u+1,y+1,r-2,124,216,2,B);
    }
    for(int k=-1;k<=1;k+=2){
        int u=a+k*26;
        box(u-4,286,u+4,304,W);box(u-3,290,u+2,300,B);
        disc(u,281,6,W);disc(u,281,4,B);
    }
    disc(a,271,23,W);disc(a,271,21,B);ring(a,271,17,W);
    for(int i=0;i<12;i++)disc(a+dx(15,21*i),271+dy(15,21*i),1,W);
    disc(a,271,7,W);disc(a,271,5,B);disc(a,271,3,W);
    box(a-35,292,a+35,299,W);bar(a-33,a+33,295,B);
    for(int i=-5;i<=5;i++)pen(a+5*i,299,a+7*i,314,2,W);
}

static void rotunda(Ink f){
    int x=400,y=208;
    /* Barrel-vaulted arches below the circular brass platform. */
    for(int i=0;i<=44;i+=11){
        oval(x,y+59-i,110,36,W);
        oval(x,y+57-i,110,36,B);
    }
    for(int i=-2;i<=2;i++){
        int u=x+40*i,v=y+91-i*i*3;
        gallery(f,u,v,16,17,0);
    }
    for(int i=-5;i<6;i+=2){
        int u=x+i*20,v=y+95-i*i;
        pen(u,v-38,u,v,5,B);pen(u,v-35,u,v,2,W);
    }
    for(int k=0;k<3;k++){
        oval(x,230-k*7,116,37,W);oval(x,228-k*7,116,37,B);
    }
    oval(x,y,116,39,W);oval(x,y,112,36,Felt);lens(x,y,99,32,W);
    for(int i=0;i<36;i++){
        int a=256*i/36;
        stroke(x+dx(80,a),y+dy(26,a),x+dx(111,a),y+dy(35,a),W);
    }
    oval(x,y-3,77,24,B);lens(x,y+1,77,24,W);lens(x,y-4,77,24,W);
    for(int r=18;r<=47;r+=13)lens(x,y,r,r/4,W);
    for(int i=-1;i<=1;i+=2){stroke(x,y-8,x+35*i,y+8,W);stroke(x,y+8,x+35*i,y-8,W);}
    oval(x,y,8,3,W);
    for(int k=-1;k<=1;k+=2){
        int u=x+k*52;
        box(u-7,123,u+7,199,W);box(u-4,123,u+4,199,B);
        box(u-10,191,u+10,201,W);box(u-8,193,u+8,198,B);
        oval(u,202,14,5,W);oval(u,201,11,3,B);
    }
}
static void clockwork(Ink f,int correct){
    int x=400,y=95;
    /* Suspended with two lengths of chain. */
    for(int k=-1;k<=1;k+=2){
        for(int i=0;i<9;i++)lens(x+66*k+k*i*3,54-i*8,5-i%2*2,7,W);
    }
    disc(x,y,87,B);disc(x,y,83,W);disc(x,y,80,B);
    arc(x,y,78,31,163,2,W);arc(x,y,77,194,288,2,W);
    for(int i=0;i<48;i++){
        int a=i*256/48;
        if(i%6==0)bolt(f,x+dx(76,a),y+dy(76,a),4);
        else stroke(x+dx(75,a),y+dy(75,a),x+dx(79,a),y+dy(79,a),W);
    }
    disc(x,y,70,W);disc(x,y,68,B);disc(x,y,65,W);
    for(int i=0;i<60;i++){
        int a=(i*256+30)/60;
        int r=i%5?59:53;
        pen(x+dx(r,a),y+dy(r,a),x+dx(63,a),y+dy(63,a),i%5?1:3,B);
    }
    /* Serifed Roman hours. */
    static const char *const hours[]={"XII","I","II","III","IV","V","VI","VII","VIII","IX","X","XI"};
    for(int i=0;i<12;i++){
        const char *n=hours[i];int len=0;
        for(int j=0;n[j];j++)len+=(n[j]=='I'?5:9);
        int a=64-(i*256+6)/12,u=x+dx(45,a)-len/2,v=y+dy(45,a);
        for(;*n;n++){
            int w=*n=='I'?5:9;
            bar(u,u+w-2,v-6,B);bar(u,u+w-2,v+6,B);
            if(*n=='I')pen(u+2,v-5,u+2,v+5,2,B);
            else{
                pen(u+1,v-5,u+(*n=='V'?4:7),v+6,2,B);
                stroke(u+7,v-5,u+(*n=='V'?4:0),v+6,B);
            }
            u+=w;
        }
    }
    ring(x,y,34,B);ring(x,y,32,B);
    for(int k=0;k<9;k++){
        int a=k*256/9;
        disc(x+dx(27,a),y+dy(27,a),1,B);
    }
    /* Start at the bedside hour. Every accepted bell winds back
     * a quarter hour. A dropped latch restores the original hands. */
    int minutes=2*60+14-15*correct;
    int a=64-(minutes*256+360)/720,b=64-((minutes%60)*256+30)/60;
    for(int k=0;k<2;k++){
        int h=k?b:a,r=k?57:37;
        int u=x+dx(r,h),v=y+dy(r,h);
        kas_line_taper(f,x,y,u,v,k?6:9,2,B);
        disc(x+dx(r-10,h),y+dy(r-10,h),k?3:6,B);
        disc(x+dx(r-10,h),y+dy(r-10,h),k?1:3,W);
        pen(x,y,x-dx(15,h),y-dy(15,h),3,B);
    }
    disc(x,y,8,B);disc(x,y,5,W);disc(x,y,3,B);
}
/* Chamfered enamel name boards. */
static void plaque(Ink f,int x,int y,int w,int h,int c){
    for(int j=-h;j<=h;j++){
        int z=j<0?-j:j;
        int a=w-(z>h-7?z-h+7:0);
        bar(x-a,x+a,y+j,c);
    }
}
static void station(Ink f,int n,int here,int state,int marked){
    static const char *const title[]={"CONCOURSE","LAUNDRY","CINEMA","GLASSHOUSE","TERMINUS"};
    int x=n?(n%2?130:670):400, y=n?(n<3?141:330):288;
    int w=n?118:96;
    plaque(f,x,y,w+5,25,B);plaque(f,x,y,w+2,22,W);
    plaque(f,x,y,w,20,B);plaque(f,x,y,w-4,17,here?W:B);
    text(f,x+(n?17:0),y,title[n],3,here?B:W);
    if(n){
        int a=x-w+19;
        disc(a,y,23,B);disc(a,y,20,W);disc(a,y,18,B);
        if(state==3||here)disc(a,y,16,W);
        char digit[]={(char)('0'+n),0};
        text(f,a,y,digit,3,state==3||here?B:W);
    }
    if(here||state||marked){
        int u=x,b=y+34;
        const char *legend=marked?"RUNG":state==3?"DONE":state==2?"FITTED":state?"TAKEN":"HERE";
        if(here&&state)legend=state==3?"HERE / DONE":state==2?"HERE / FITTED":"HERE / TAKEN";
        int t=kas_text_width(legend,-1,2)/2;
        plaque(f,u,b,t+18,13,B);
        if(here){
            plaque(f,u,b,t+13,11,W);
            text(f,u,b,legend,2,B);
        }else{
            text(f,u,b,legend,2,W);
            if(state==3||marked){
                pen(u-t-13,b,u-t-9,b+5,3,W);
                pen(u-t-9,b+5,u-t-2,b-6,3,W);
            }
        }
    }
}
static void order_strip(Ink f,int stage,int order,int correct){
    int d[4]={0,0,0,0},length=0;
    for(int i=order;i>0&&length<4;i/=10)length++;
    for(int i=length-1;i>=0;i--){d[i]=order%10;order/=10;}
    box(0,383,799,479,B);
    bar(0,799,383,W);bar(0,799,387,W);bar(0,799,473,W);bar(0,799,477,W);
    for(int i=0;i<16;i++){
        int x=i*51+18;
        bolt(f,x,385,3);bolt(f,x,475,3);
    }
    text(f,132,431,"FIRST VISITS",3,W);
    for(int i=0;i<4;i++){
        int x=292+i*72,y=430,yes=i>=4-correct;
        int col=yes?B:W;
        plaque(f,x,y,30,35,W);plaque(f,x,y,28,33,B);plaque(f,x,y,25,30,yes?W:B);
        if(d[i]){
            char digit[]={(char)('0'+d[i]),0};
            text(f,x,y,digit,5,col);
            if(yes){
                pen(x+12,y+19,x+16,y+24,2,B);pen(x+16,y+24,x+21,y+14,2,B);
            }
        }else bar(x-9,x+9,y,W);
        if(i!=3){bar(x+31,x+41,y-3,W);bar(x+31,x+41,y+3,W);}
    }
    if(stage==5){
        text(f,665,418,"RING BACK",3,W);
        pen(579,447,748,447,3,W);
        pen(579,447,594,439,3,W);pen(579,447,594,455,3,W);
    }else text(f,667,431,stage>5?"BELLS RUNG":"OUTWARD",3,W);
}

void draw_bridges(uint8_t *fb){
    Ink f=fb;
    int stage=readout(57,0),here=readout(58,0),taken=readout(59,0);
    int fitted=readout(60,0),done=readout(64,0),order=readout(61,0);
    int correct=stage>5?4:stage==5?readout(62,0):0,seen=0,rung=0;
    for(int i=0,t=order;i<4&&t>0;i++,t/=10){
        int n=t%10;
        if(n<1||n>4)continue;
        seen|=1<<(n-1);
        if(i<correct)rung|=1<<(n-1);
    }
    kas_clear(f,B);
    basin(f);
    for(int n=1;n<=4;n++)bridge(f,n%2?-1:1,n<3?-1:1,seen&(1<<(n-1)));
    rotunda(f);clockwork(f,correct);
    laundry(f);cinema(f);glasshouse(f);terminus(f);
    station(f,0,here==0,0,0);
    for(int n=1;n<=4;n++){
        int bit=1<<(n-1);
        station(f,n,here==n,(done&bit)?3:(fitted&bit)?2:(taken&bit)?1:0,rung&bit);
    }
    order_strip(f,stage,order,correct);
}
