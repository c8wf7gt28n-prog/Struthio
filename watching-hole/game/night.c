/* The Night Post. A room always has the same camera, props, light source
 * and district stamp. Completing the circuit changes its light, not its
 * contents. All arithmetic here is in 800 by 480 panel coordinates. */
#include "folio.h"
#include "game.h"
#include "draw.h"
#include "font.h"

typedef uint8_t *Page;
enum {
    B=KAS_INK, W=KAS_PAPER, DUST=KAS_PAT(KAS_PAT_CONCRETE,30),
    HATCH=KAS_PAT(KAS_PAT_SHADOW,1), DARK=KAS_PAT(KAS_PAT_GREY,51)
};
#define rect(...)  kas_rect_fill(f,__VA_ARGS__)
#define frame(...) kas_rect(f,__VA_ARGS__)
#define line(...)  kas_line(f,__VA_ARGS__)
#define bar(...)   kas_line_thick(f,__VA_ARGS__)
#define taper(...) kas_line_taper(f,__VA_ARGS__)
#define disc(...)  kas_disc(f,__VA_ARGS__)
#define halo(...)  kas_circle(f,__VA_ARGS__)
#define arc(...)   kas_arc(f,__VA_ARGS__)
#define fill(...)  kas_ellipse_fill(f,__VA_ARGS__)
#define ring(...)  kas_ellipse(f,__VA_ARGS__)
#define paint(p,...) do{const kas_pt vtx[]={__VA_ARGS__};\
    kas_poly_fill(f,vtx,(int)(sizeof vtx/sizeof *vtx),p);}while(0)
#define text(x,y,s,k,c) kas_text(f,x,y,s,-1,k,c,KAS_TEXT_PLAIN,9)

static int dice(int seed,int stream,int n){
    return (int)(kas_hash2(seed,stream)%(unsigned)n);
}
static int cx(int angle,int radius){return kas_icos(angle)*radius/1024;}
static int cy(int angle,int radius){return kas_isin(angle)*radius/1024;}

/* A curved stroke with a tapered counterpart for the fine edge of cloth. */
static void sweep(Page f,int x,int y,int u,int v,int a,int b,int w,int ink){
    int p=x,q=y;
    for(int i=1;i<=24;i++){
        int j=24-i;
        int sx=(j*j*x+2*i*j*u+i*i*a+288)/576;
        int sy=(j*j*y+2*i*j*v+i*i*b+288)/576;
        bar(p,q,sx,sy,w,ink);
        p=sx;q=sy;
    }
}

static void screw(Page f,int x,int y,int r){
    disc(x,y,r+1,B);disc(x-1,y-1,r,W);
    if(r>3)disc(x,y,r-2,DARK);
    line(x-r,y+1,x+r-1,y-2,B);
}

static void plate(Page f,int x,int y,const char *s,int scale,int light){
    int w=kas_text_width(s,-1,scale)+38,h=scale*10+6;
    int fore=light?B:W;
    rect(x-5,y-4,x+w+6,y+h+6,B);
    rect(x,y,x+w,y+h,light?DUST:B);
    frame(x-1,y-1,x+w+1,y+h+1,W);
    frame(x+3,y+3,x+w-3,y+h-3,fore);
    text(x+19,y+3,s,scale,fore);
    screw(f,x+10,y+h/2,3);screw(f,x+w-10,y+h/2,3);
}

/* Roundels of the district postal service. The order follows the signs in
 * world/data/night_motifs.csv. Whichever way Kas turns, the same little
 * casting is riveted over each dispatch valve and brass drawer. */
static void emblem(Page f,int x,int y,int d){
    disc(x,y,43,B);disc(x,y,40,W);disc(x,y,38,B);
    halo(x,y,34,W);
    switch(d){
    case 0: /* Gull */
        for(int i=-1;i<=1;i+=2){
            sweep(f,x,y+8,x+12*i,y-17,x+26*i,y-9,4,W);
            taper(x+3*i,y,x+23*i,y-15,7,1,W);
        }
        for(int i=0;i<3;i++)line(x-16+3*i,y+13+3*i,x+16-3*i,y+13+3*i,W);
        break;
    case 1: /* Steam cloud */
        disc(x-13,y+3,11,W);disc(x,y-5,15,W);disc(x+14,y+3,11,W);
        rect(x-15,y+3,x+15,y+13,W);
        for(int i=-1;i<=1;i++)bar(x+i*11,y+19,x+i*11-3,y+24,2,W);
        break;
    case 2: /* Pike */
        fill(x-4,y,22,10,W);
        paint(W,{x+8,y},{x+25,y-13},{x+22,y},{x+25,y+13});
        paint(W,{x-9,y-6},{x+10,y-17},{x+8,y-7});
        disc(x-17,y-1,2,B);arc(x-16,y,7,-44,44,2,B);
        break;
    case 3: /* Shell */
        for(int i=0;i<9;i++){
            int a=98+i*24;
            int r=3+i*2;
            arc(x,y,r,a,a+38,3,W);
        }
        arc(x,y,23,70,320,2,W);break;
    case 4: /* Leaf */
        paint(W,{x-15,y+15},{x-12,y-7},{x-4,y-14},{x+20,y-20},
              {x+15,y+4},{x+9,y+11});
        bar(x-12,y+13,x+13,y-13,2,B);
        bar(x-11,y+4,x,y+1,2,B);
        bar(x-13,y+14,x-19,y+20,2,W);break;
    case 5: /* Sun */
        disc(x,y,13,W);
        for(int a=0;a<256;a+=16)
            bar(x+cx(a,18),y+cy(a,18),x+cx(a,27),y+cy(a,27),3,W);
        break;
    case 6: /* Moon */
        disc(x-1,y,22,W);disc(x+8,y-7,19,B);
        bar(x+12,y-5,x+12,y+5,2,W);bar(x+7,y,x+17,y,2,W);break;
    case 7: /* Star */
    {
        kas_pt pts[10];
        for(int i=0;i<10;i++){
            int a=i*256/10-64,r=i&1?12:27;
            pts[i].x=x+cx(a,r);pts[i].y=y+cy(a,r);
        }
        kas_poly_fill(f,pts,10,W);break;
    }
    case 8: /* Pear */
        fill(x,y-5,10,14,W);fill(x,y+8,16,14,W);
        bar(x,y-14,x-4,y-24,3,W);
        taper(x+6,y-18,x+18,y-19,8,1,W);break;
    case 9: /* Molar */
        disc(x-7,y-8,12,W);disc(x+7,y-8,12,W);
        taper(x-9,y-1,x-9,y+21,15,5,W);
        taper(x+9,y-1,x+9,y+21,15,5,W);
        bar(x-7,y+2,x+7,y+2,8,W);
        break;
    case 10: /* Rose */
        for(int i=0;i<6;i++)disc(x+cx(i*256/6,15),y+cy(i*256/6,15),10,W);
        disc(x,y,14,B);disc(x,y,10,W);disc(x,y,5,B);break;
    case 11: /* Hare */
        fill(x-4,y+8,15,10,W);disc(x+11,y,9,W);disc(x-20,y+3,5,W);
        disc(x+14,y,2,B);
        taper(x+11,y-7,x+6,y-23,5,3,W);
        taper(x+8,y-5,x-10,y-19,6,3,W);
        bar(x+8,y+15,x+19,y+18,3,W);break;
    case 12: /* Fox */
        paint(W,{x-20,y-21},{x-8,y-11},{x+8,y-11},{x+20,y-21},
              {x+16,y-1},{x+23,y+3},{x,y+22},{x-23,y+3},{x-16,y-1});
        disc(x,y+15,3,B);
        for(int i=-1;i<=1;i+=2)bar(x+6*i,y+3,x+13*i,y,3,B);
        break;
    case 13: /* Swan */
        paint(W,{x-23,y-5},{x+11,y+5},{x+19,y+12},{x-3,y+17},{x-13,y+13});
        sweep(f,x+14,y+10,x-4,y-23,x+14,y-17,5,W);
        taper(x+14,y-17,x+21,y-14,7,1,W);
        line(x-12,y+21,x+14,y+21,W);break;
    case 14: /* Fist */
        for(int i=0;i<4;i++)rect(x-16+i*9,y-14-(i==1?4:0),x-10+i*9,y-2,W);
        rect(x-14,y,x+17,y+13,W);
        bar(x-19,y+2,x-3,y-2,8,W);
        line(x-11,y+6,x+3,y+2,B);
        rect(x-10,y+12,x+13,y+21,W);break;
    case 15: /* Wren */
        fill(x,y+2,16,12,W);disc(x+9,y-7,9,W);disc(x+11,y-9,2,B);
        taper(x+17,y-7,x+25,y-4,6,1,W);
        taper(x-14,y+2,x-21,y-19,9,3,W);
        arc(x-5,y-2,8,18,91,2,B);
        bar(x,y+9,x-3,y+21,2,W);bar(x+4,y+9,x+7,y+21,2,W);break;
    }
}

static void drape(Page f,int x,int sign,int height,int seed){
    /* Pinched fabric. Each seam terminates at the same brass band. */
    int a=x+sign*33;
    for(int i=9;i>=0;i--){
        int u=x+sign*(56+i*14),v=x+sign*(10+i*6);
        int t=dice(seed,i,17);
        sweep(f,u,-4,u-sign*t,height/2,v,height,23,B);
        sweep(f,u+sign*4,-4,u-sign*t,height/2,v,height,3,W);
        sweep(f,v,height,v+sign*t,height+51,u,530,31,B);
        sweep(f,v+sign*3,height,v+sign*(t+2),height+88,u,527,2,W);
    }
    bar(a-42,height-7,a+46,height+4,21,B);
    bar(a-42,height-11,a+46,height,4,W);
    screw(f,a+11*sign,height,11);
    bar(a+25*sign,height+8,a+41*sign,height+64,5,B);
    bar(a+25*sign,height+9,a+41*sign,height+65,2,W);
    for(int i=0;i<8;i++)taper(a+41*sign,height+65,a+32*sign+i*3,height+107,4,1,i&1?B:W);
}

static void clockface(Page f,int x,int y,int r,int seed,int gauge){
    disc(x,y,r+5,B);
    halo(x,y,r+3,W);halo(x,y,r,W);
    disc(x,y,r-5,DUST);halo(x,y,r-9,B);
    int n=gauge?36:60;
    for(int i=0;i<n;i++){
        int a=i*256/n;
        if(gauge&&a>=36&&a<96)continue;
        int j=i%(gauge?3:5)==0;
        int a1=r-10,a2=r-12-(j?r/7:0);
        bar(x+cx(a,a1),y+cy(a,a1),x+cx(a,a2),y+cy(a,a2),1+j,B);
    }
    int a=dice(seed,17,256);
    if(gauge&&a>32&&a<96)a+=80;
    taper(x-cx(a,r/6),y-cy(a,r/6),x+cx(a,r*2/3),y+cy(a,r*2/3),5,1,B);
    if(!gauge)taper(x,y,x+cx(a*7,r/2),y+cy(a*7,r/2),7,2,B);
    disc(x,y,r/10,B);disc(x,y,r/20,W);
}

/* Specular bands travel round the brass of the instruments. */
static void bezel(Page f,int x,int y,int r){
    disc(x,y,r+6,B);
    halo(x,y,r+3,W);
    arc(x-1,y-1,r+1,67,157,3,W);
    arc(x,y,r,203,248,2,W);
    arc(x,y,r,9,35,2,W);
    arc(x,y,r-2,111,168,2,W);
    arc(x,y,r-3,25,54,1,W);
    for(int i=0;i<11;i++){
        int a=71+i*5;
        line(x+cx(a,r-5),y-cy(a,r-5),x+cx(a,r),y-cy(a,r),i%3?W:B);
    }
    halo(x,y,r-6,W);
}

/* A fan of keys over the paper feed. The slip names the order of floors,
 * never the answer. Match delivery_order in game/night_shift.h. */
static void sorting_dial(Page f,int d,int solved,int seed){
    static const char* const order[]={
        "DISPATCH  >  PUMPWORKS  >  LODGINGS",
        "PUMPWORKS  >  LODGINGS  >  DISPATCH",
        "LODGINGS  >  DISPATCH  >  PUMPWORKS",
        "LODGINGS  >  PUMPWORKS  >  DISPATCH",
        "DISPATCH  >  LODGINGS  >  PUMPWORKS",
        "PUMPWORKS  >  DISPATCH  >  LODGINGS"
    };
    /* The bank of three porcelain plungers sits on the near side of
     * the machine, leaving the lever, feed slot and casting in view. */
    int c=109;
    bezel(f,c,155,90);
    rect(c-95,155,c+95,493,B);
    for(int i=-1;i<=1;i+=2){
        int p=c+i*93;
        for(int k=0;k<4;k++)bar(p-4*k*i,155,p-4*k*i,481,k==1?3:1,W);
        for(int j=0;j<10;j++){
            int a=p-6*i,b=160+dice(seed,j,302);
            line(a,b,a+i*6,b-5,B);
        }
        for(int j=0;j<5;j++){
            int u=p-i*24,v=180+j*68;
            screw(f,u,v,6);
            for(int k=0;k<7;k++)line(u-3,v+15+k*5,u+3,v+11+k*5,W);
        }
    }
    for(int i=0;i<49;i++){
        int t=i*128/48,r=i%4?75:69;
        bar(c+cx(t,r),155-cy(t,r),c+cx(t,81),155-cy(t,81),i%4?1:3,W);
    }
    for(int k=0;k<3;k++){
        int y=157+k*118;
        bezel(f,c,y,55);
        disc(c,y,45,solved?DUST:B);
        int fg=solved?B:W;
        halo(c,y,40,fg);
        arc(c,y-1,38,61,142,2,fg);
        for(int j=0;j<=k;j++){
            int a=c+(2*j-k)*11;
            disc(a,y-13,7,fg);halo(a,y-13,9,fg);
        }
        char digit[]={(char)('1'+k),0};
        text(c-8,y,digit,3,fg);
        line(c-24,y+13,c-15,y+13,fg);
        line(c+24,y+13,c+15,y+13,fg);
    }
    plate(f,c-77,446,solved?"LINE OPEN":"NIGHT POST",2,solved);
    /* A broad perforated tail on the narrow leader coming out of the
     * slot. Slightly asymmetric edges echo the angled body of the press. */
    paint(B,{213,358},{735,358},{757,450},{189,450});
    paint(DUST,{216,361},{731,361},{752,443},{194,443});
    kas_line_dash(f,206,431,747,431,5,3,B);
    for(int i=0;i<45;i++)disc(203+i*12,444,dice(seed,i,3)+2,B);
    paint(B,{720,445},{743,413},{754,447});
    paint(HATCH,{720,445},{717,414},{741,414});
    line(720,445,717,414,B);line(717,414,741,414,B);
    text(471-kas_text_width(order[d%6],-1,2)/2,389,order[d%6],2,B);
    for(int j=0;j<3;j++)line(252-j*7,372+j*2,688+j*7,372+j*2,B);

}

/* Clipped coupons fold halfway through the punched line. On return,
 * only the narrow stub and the old brass clip remain. */
static void ticket(Page f,int x,int y,int k,int n,int taken,const char *code,int seed){
    int w=132*k,h=(taken?37:81)*k,p=x+w/2;
    rect(x-5,y-5,x+w+6,y+h+6,B);
    rect(x,y,x+w,y+h,DUST);
    frame(x+3*k,y+3*k,x+w-3*k,y+h-3*k,B);
    for(int u=6;u<130;u+=6){
        int q=u*k;
        disc(x+q,y+h,(2*k)-dice(u,seed,k),B);
    }
    for(int u=10;u<34;u+=8){
        disc(x,y+u*k,2*k,B);disc(x+w,y+u*k,2*k,B);
    }
    int size=2*k;
    const char *msg=taken?"TAKEN":code;
    text(p-kas_text_width(msg,-1,size)/2,y+9*k,msg,size,B);
    for(int j=-1;j<=1;j+=2){
        int a=p+j*49*k;
        disc(a,y+18*k,3*k,B);
        line(a,y+6*k,a,y+12*k,B);line(a,y+24*k,a,y+29*k,B);
    }
    if(!taken){
        kas_line_dash(f,x+3*k,y+34*k,x+w-3*k,y+34*k,4*k,2*k,B);
        disc(x,y+34*k,6*k,B);disc(x+w,y+34*k,6*k,B);
        for(int i=0;i<n;i++){
            int a=p+(2*i+1-n)*18*k,b=y+55*k;
            disc(a,b,11*k,B);halo(a,b,13*k,B);
            arc(a,b,10*k,48,129,k,W);
        }
    }
    bar(p-12*k,y,p+12*k,y,9*k,B);
    bar(p-11*k,y-k,p+11*k,y-k,k,W);
    screw(f,p,y,3*k);
}

/* Hanging objects use an inward axis, so a matching set of props can
 * frame either side of the view without mirroring their highlights. */
static void cord(Page f,int x,int y,int s,int t){
    bar(x-s*t,-5,x,y,6,B);
    bar(x-s*t-1,-5,x-1,y,2,W);
    for(int j=4;j<y;j+=13){
        int p=x-s*t+s*t*j/y;
        line(p-2,j,p+2,j+2,B);
    }
}
static void hook(Page f,int x,int y,int s,int r){
    for(int p=-r;p<=y;p+=4*r){
        fill(x,p,r+3,2*r+2,B);
        ring(x,p,r,2*r,W);
        arc(x,p-r,r,48,118,2,W);
        fill(x,p,r-2,2*r-2,B);
        bar(x,p+r,x,p+3*r,6,B);
        bar(x-1,p+r,x-1,p+3*r,2,W);
    }
    bar(x,y-r,x,y+19,12,B);
    bar(x-4,y-r,x-4,y+19,3,W);
    disc(x,y+13,10,B);halo(x,y+13,9,W);
    for(int i=0;i<2;i++){
        int u=x+s*(i?3:0),t=i?W:B;
        sweep(f,u,y+20,u-51*s,y+61,u+11*s,y+76,i?3:17,t);
        sweep(f,u+11*s,y+76,u+44*s,y+78,u+26*s,y+34,i?2:10,t);
    }
    taper(x+s*31,y+50,x+s*25,y+27,8,1,B);
    taper(x+s*34,y+50,x+s*27,y+31,2,1,W);
}
static void key(Page f,int x,int y,int s,int seed){
    cord(f,x,y,s,6+dice(seed,57,43));
    for(int i=0;i<3;i++){
        int p=x+cx(64+i*85,14),q=y+cy(64+i*85,14);
        disc(p,q,17,B);halo(p,q,14,W);halo(p-1,q-1,10,W);
    }
    int v=y+108,z=x+s*22;
    bar(x,y+20,x,v+8,14,B);
    bar(x-3,y+20,x-3,v+8,4,W);
    bar(x-8*s,y+32,x+9*s,y+32,8,B);
    bar(x-8*s,y+30,x+9*s,y+30,2,W);
    for(int i=0;i<3;i++){
        int h=v-23+i*9;
        bar(x,h,z,h,10,B);
        bar(x,h,z-s*(i==1?8:1),h,3,W);
    }
    disc(x,y,8,B);disc(x-1,y-1,4,W);
}
static void timepiece(Page f,int x,int y,int r,int seed,int gauge){
    cord(f,x,y-r-13,1,28-dice(seed,181,58));
    bezel(f,x,y-r-11,10);
    bezel(f,x,y,r);
    clockface(f,x,y,r-12,seed,gauge);
    for(int i=0;i<8;i++)screw(f,x+cx(32*i,r-9),y+cy(32*i,r-9),3);
    arc(x,y,r-5,212,261,2,W);
}
/* The hinged cage around an oil lamp. The hanger has a double cord. */
static void lamp(Page f,int x,int y,int s,int seed,int lit){
    int r=25+dice(seed,84,19);
    cord(f,x,y,s,9+dice(seed,77,35));
    cord(f,x+6,y,-s,21+dice(seed,78,46));
    fill(x,y+r,r-4,r+12,B);ring(x-1,y+r,r-6,r+10,W);
    fill(x,y+r,r-11,r+5,lit?DUST:HATCH);
    rect(x-r,y+2*r,x+r,y+2*r+6,B);
    bar(x-r+7,y+2*r+4,x+r-7,y+2*r+4,2,W);
    for(int i=-1;i<=1;i++){
        sweep(f,x+i*8,y,x+i*(r+7),y+r,x+i*12,y+2*r,4,B);
        if(i)sweep(f,x+i*8+2,y,x+i*(r+7)+2,y+r,x+i*12+2,y+2*r,1,W);
    }
    bar(x-r+5,y+r,x+r-5,y+r,3,B);
    paint(B,{x-r-13,y},{x-12,y-r/2},{x+11,y-r/2},{x+r+13,y},{x+r+13,y+4},{x-r-13,y+4});
    taper(x-12,y-r/2+1,x-r-9,y,4,1,W);
    bar(x-r-9,y+2,x+r+9,y+2,2,W);
    screw(f,x,y-r/2,7);
    if(lit)for(int i=-1;i<=1;i+=2){
        taper(x+i*(r+1),y+r,x+i*(r+23),y+r,3,1,W);
        taper(x+i*(r+2),y+2*r+7,x+i*(r+19),y+2*r+28,2,1,W);
    }
}

/* Wet, torn folds at the bottom of the mail chute. */
static void parcel(Page f,int x,int y,int s,int seed){
    int h=80+dice(seed,193,46),w=h*8/5;
    int skew=8+dice(seed,42,32),a=x-s*w/2,b=x+s*w/2;
    for(int j=3;j>=0;j--){
        int l=a+s*(j?dice(seed,j,45)-24:0),t=y+j*12;
        paint(B,{l-s*4,t-6},{b+s*6,t-6-skew},{b+s*6,t+h-skew+5},{l-s*4,t+h+5});
        paint(j?HATCH:DUST,{l,t},{b,t-skew},{b,t+h-skew},{l,t+h});
        bar(l,t,b,t-skew,2,W);
        line(l,t+h,b,t+h-skew,B);
    }
    int u=x+s*5,v=y+h*3/5-skew/2;
    bar(a,y+h,u,v-6,2,B);bar(b,y+h-skew,u,v-6,2,B);
    bar(a,y,u,v,4,B);bar(b,y-skew,u,v,4,B);
    for(int j=0;j<10;j++){
        int q=dice(j,seed,10);
        line(b-q*s,y-skew+2+j,b-s*(5+6*j),y-skew+3+j,B);
    }
    for(int j=0;j<15;j++)
        disc(u+cx(17*j,13),v+cy(17*j,13),3+dice(seed,j,5),B);
    disc(u,v,14,B);arc(u,v,13,34,231,2,W);
    text(u-5,v-9,"K",2,W);
}

static void rack(Page f,int x,int y,int s,int seed){
    /* A broken toothed wheel just inside the camera. */
    int r=90+dice(seed,7,77),n=19+dice(seed,39,9);
    int turn=dice(seed,34,256);
    for(int k=0;k<6;k++){
        int t=k*256/6+turn;
        bar(x,y,x+cx(t,r-12),y+cy(t,r-12),23,B);
        taper(x-s*4,y-4,x+cx(t,r-12)-s*4,y+cy(t,r-12)-4,3,1,W);
    }
    for(int k=0;k<n;k++){
        int t=k*256/n+turn;
        bar(x+cx(t,r-12),y+cy(t,r-12),x+cx(t,r+7),y+cy(t,r+7),19,B);
        if(k%4!=0)line(x+cx(t-1,r+13),y+cy(t-1,r+13),x+cx(t+2,r+13),y+cy(t+2,r+13),W);
    }
    arc(x,y,r-11,0,256,24,B);
    arc(x,y,r-16,0,256,2,W);
    for(int k=0;k<16;k++){
        int t=k*16+turn;
        if(k%3)arc(x,y,r-2,t,t+dice(seed,k,19),2,W);
        screw(f,x+cx(t,r-10),y+cy(t,r-10),4);
    }
    bezel(f,x,y,31);screw(f,x,y,15);
}

static void frond(Page f,int x,int y,int s,int seed){
    for(int k=0;k<3;k++){
        int p=x+s*(78+dice(seed,k,104)),q=y+125+dice(seed,27+k,170);
        int bend=dice(seed,13+k,76);
        int mid=x+bend*s;
        sweep(f,x,y,mid,q+34,p,q,10,B);sweep(f,x-3,y,mid-3,q+34,p-3,q,2,W);
        for(int i=14;i>=2;i--){
            int j=15-i;
            int u=(x*i*i+2*mid*i*j+p*j*j)/225;
            int v=(y*i*i+2*(q+34)*i*j+q*j*j)/225;
            int t=(i&1)?1:-1;
            int h=28+dice(i+81*k,seed,47);
            int a=u+s*(i*3*t+13),b=v+h-(t>0?i:0);
            sweep(f,u,v,a+s*3,b-18,a,b,9,B);
            taper(u,v,a,b,16,1,B);
            taper(u+3*s,v,a,b,3,1,W);
            taper(u+6*s,v,a+3*s,b-10,2,1,W);
        }
    }
}

/* Each fixture family carries between the empty shot, an inspection
 * and Kas returning. Even the position of the broken tooth is stable. */
enum Feature {HANG,CLOCK,LOCK,GEAR,FOLD,PARCEL,FERN,GLASS};
static int fixture(int deck,int site){
    static const uint8_t role[3][32]={
        {HANG,HANG,GLASS,PARCEL,GLASS,PARCEL,PARCEL,HANG,
         FOLD,GEAR,PARCEL,GLASS,CLOCK,CLOCK,LOCK,HANG,
         PARCEL,GLASS,PARCEL,LOCK,GEAR,PARCEL,GLASS,CLOCK,
         HANG,GLASS,PARCEL,LOCK,FOLD,GEAR,HANG,PARCEL},
        {GEAR,HANG,CLOCK,GEAR,GLASS,CLOCK,HANG,HANG,
         GEAR,GEAR,GEAR,CLOCK,GLASS,HANG,HANG,CLOCK,
         GEAR,GLASS,HANG,GLASS,CLOCK,HANG,GLASS,HANG,
         GLASS,CLOCK,HANG,GEAR,HANG,GEAR,GEAR,CLOCK},
        {LOCK,CLOCK,GLASS,FOLD,FERN,FOLD,FOLD,FERN,
         GLASS,LOCK,CLOCK,PARCEL,FOLD,LOCK,PARCEL,PARCEL,
         FOLD,GLASS,PARCEL,FOLD,FERN,LOCK,CLOCK,FERN,
         FOLD,GLASS,HANG,FERN,FOLD,FERN,GLASS,GLASS}
    };
    return role[deck][site];
}
static void near_field(Page f,int deck,int site,int s,int seed,int lit,int view){
    int side=s>0?0:799;
    int x=side+s*(49+dice(seed,68,63));
    int y=132+dice(seed,122,126);
    switch(fixture(deck,site)){
    case HANG:hook(f,x,y,s,5+dice(seed,42,5));break;
    case CLOCK:timepiece(f,side+s*(73+dice(seed,123,56)),y+37,55+dice(seed,99,25),seed,deck==1);break;
    case LOCK:key(f,x,y,s,seed);break;
    case GEAR:rack(f,side+s*dice(seed,36,58),442+dice(seed,41,48),s,seed);break;
    case FOLD:drape(f,side-s*(67+dice(seed,87,43)),s,140+dice(seed,15,144),seed);break;
    case PARCEL:parcel(f,side+s*(95+dice(seed,156,66)),389+dice(seed,42,58),s,seed);break;
    case FERN:frond(f,side-s*52,-33,s,seed);break;
    default:lamp(f,x,y-17,s,seed,lit);break;
    }
    if(view==0&&site&&dice(seed,108,3)==0) {
        x=799-side-s*(55+dice(seed,189,67));
        if(deck==1)hook(f,x,120+dice(seed,112,60),-s,6);
        else lamp(f,x,y-38,-s,seed,lit);
    }
}

/* A spill from a newly live circuit. The few specks in a dark room are
 * a subset of the dust we see once the post comes back on. */
static void light(Page f,int seed,int side,int solved,int backdrop){
    int origin=61+dice(seed,53,219),travel=129+dice(seed,43,248);
    if(solved)for(int y=0;y<480;y++){
        int w=41+y/8,m=origin+y*travel/480;
        for(int i=-w;i<=w;i++){
            if((i>0&&i<13)||(i<-w/2&&i>-w/2-7))continue;
            int x=side>0?m+i:799-m-i;
            if(kas_pat_ink(KAS_PAT(KAS_PAT_GREY,(i>0?7:4)),x,y))kas_px(f,x,y,W);
        }
    }
    int n=solved?154:(backdrop?52:22);
    for(int i=0;i<n;i++){
        int y=dice(seed,i+101,470);
        int u=origin+y*travel/480+dice(i,seed,153)-76;
        int x=side>0?u:799-u;
        if(i%21==0){
            line(x-3,y,x+3,y,W);
            line(x,y-4,x,y+4,W);
        }else disc(x,y,dice(seed,i,2),W);
    }
}

static void address(Page f,int seed,int mark,int solved,const char *code){
    /* Cast enamel tag and a glass indicator wired to this circuit. */
    int x=178,y=32;
    bar(15,32,180,32,52,B);
    plate(f,14,14,code,3,0);
    disc(x,y,20,B);
    halo(x,y,17,W);halo(x,y,14,W);
    if(solved){
        disc(x,y,11,W);
        for(int i=0;i<8;i++){
            bar(x+cx(i*32,19),y+cy(i*32,19),x+cx(i*32,25),y+cy(i*32,25),5,B);
            bar(x+cx(i*32,19),y+cy(i*32,19),x+cx(i*32,25),y+cy(i*32,25),2,W);
        }
    }else arc(x,y,10,52,119,2,W);
    if(mark){
        bar(31,68,85,110,16,B);bar(38,116,73,61,16,B);
        for(int i=0;i<5;i++){
            taper(27,64+i*2,90-i,109+i*2,3,1,W);
            taper(36+i*2,117-i,70+i*2,61,3,1,W);
        }
        for(int i=0;i<95;i++){
            int k=dice(seed,i,59);
            int b=(i&1)?65+k*2/3:116-k;
            line(30+k,b,32+k,b+1,i%3?B:W);
        }
    }
}

/* Photographs actually show the district upstairs. The four punched
 * corners, a strip of torn paper or a crossing thread vary by site.
 * Sample straight from the packed original to avoid a second framebuffer. */
static void postcard(Page f,int district,int seed,int side,int frame_no){
    /* Pair a view of the street entrance with photographs taken farther
       along the same district's route. */
    int plate_id=(frame_no&1 ? 121 : 44)+district;
    const uint8_t *src=plates_buf()+plate_id*KAS_FB_BYTES;
    int style=dice(seed,401,3);
    int w=326+2*dice(seed,377,66),h=w*3/5;
    int lean=(dice(seed,121,8)+5)*(dice(seed,399,2)?1:-1);
    int x=side>0?78:722-w;
    int y=394-h-dice(seed,382,21);
    int b=style==2?18:12;
    int cut=13+dice(seed,387,16);
    /* One full view, four quarters and three study prints per album. */
    static const int poses[8][3]={
        {0,0,798},{7,7,483},{292,7,494},{8,185,473},
        {301,177,487},{70,46,662},{166,95,447},{191,78,594}
    };
    int index=(frame_no+district)%8;
    int width=poses[index][2]-dice(seed,389,25);
    int left=poses[index][0],top=poses[index][1];
    int a=(h/2+b)*lean/100,t=(w/2+b)*lean/100;
    paint(B,{x-b+a-4,y-b-t-4},{x+w+b+a+8,y-b+t-4},{x+w+b-a+8,y+h+b+t+12},{x-b-a-4,y+h+b-t+12});
    for(int j=-b;j<=h+b;j++){
        int q=(j-h/2)*lean/100;
        int trim=0;
        if(style==1){
            if(j<cut-b)trim=cut-b-j;
            if(j>h+b-cut)trim=cut+j-h-b;
        }
        int l=-b+trim,r=w+b-trim;
        for(int i=l;i<=r;i++){
            int u=x+i-q,v=y+j+(i-w/2)*lean/100;
            int c=W;
            if((unsigned)i<(unsigned)w&&(unsigned)j<(unsigned)h){
                int px=left+i*width/w,py=top+j*width/w;
                int v0=kas_px_get(src,px,py);
                int v1=kas_px_get(src,px+1,py);
                int v2=kas_px_get(src,px,py+1);
                c=(v0+v1+v2)>=2;
            }else if(i==-2||j==-2||i==w+1||j==h+1)c=B;
            else if(style==0&&(j<-b+3||j>h+b-3))c=((i+20)/5)&1;
            else if(style==2&&(j==-9||i==-9||j==h+8||i==w+8))c=B;
            kas_px(f,u,v,c);
        }
    }
    for(int k=0;k<2;k++){
        int i=k?w+b+2:-b-2;
        int u=x+i+(h/2+b)*lean/100,v=y-b+(i-w/2)*lean/100;
        int a=x+i-(h/2+b)*lean/100,z=v+h+2*b;
        if(style!=1)bar(u,v,a,z,3,B);
    }
    screw(f,x+w/2+h*lean/200,y-1,9);
    if(style==2){
        int u=x+w+h*lean/200;
        int v=y+w*lean/200;
        bar(u-33,v-23,u+23,v+36,8,B);
        bar(u-32,v-24,u+25,v+36,3,W);
    }
}

/* In the order of world/data/night_sites.csv. Each three-shot sequence
 * connects the wider room, its evidence and her reaction. Zero leaves
 * the camera with that district's house style. One looks upstairs. */
static const uint8_t cuts[3][32][3]={
    {
        {0,0,0},{89,22,25},{20,26,24},{22,89,25},
        {66,26,101},{21,90,24},{142,22,23},{20,17,25},
        {22,1,86},{141,141,24},{26,20,101},{47,91,88},
        {20,27,23},{138,138,24},{22,89,25},{137,137,104},
        {21,26,24},{92,80,101},{143,143,23},{1,66,25},
        {144,80,52},{55,139,24},{22,20,142},{140,140,101},
        {89,17,25},{92,26,101},{142,20,24},{144,144,23},
        {37,42,41},{27,138,24},{55,17,25},{21,26,86}
    },{
        {0,77,104},{60,28,102},{29,82,32},{145,145,31},
        {45,147,91},{151,151,32},{28,93,102},{61,81,148},
        {70,29,74},{94,34,33},{30,34,74},{146,146,32},
        {44,26,102},{150,150,96},{54,75,31},{148,148,102},
        {29,17,32},{30,28,31},{61,35,96},{45,43,40},
        {47,29,91},{95,77,102},{152,152,32},{22,83,96},
        {54,28,102},{140,21,32},{149,149,104},{151,93,31},
        {60,61,102},{49,34,33},{70,45,74},{30,65,96}
    },{
        {0,69,104},{153,153,39},{154,154,86},{155,155,39},
        {156,42,41},{37,160,86},{50,43,40},{36,1,86},
        {38,17,39},{36,18,19},{36,42,103},{37,92,101},
        {158,158,86},{97,79,104},{37,42,103},{36,17,39},
        {55,99,39},{37,38,41},{38,42,41},{36,42,39},
        {50,99,40},{37,159,86},{42,17,39},{37,43,40},
        {98,93,102},{36,38,160},{157,157,104},{50,43,40},
        {55,17,99},{37,38,100},{36,42,86},{38,26,103}
    }
};
/* Each family pairs an empty room with the same vantage as Kas walks
 * through it. Inspection moves to the nearby object. The fixed cradles
 * for her face allow a closer crop without cutting through her eyes. */
static void painting(Page f,int d,int deck,int site,int view,int seed,int mirror,int dial){
    const int base=20+deck*8;
    if(dial){
        folio(f,27,0,0,800,0);
        return;
    }
    int family=(site+2*d+deck+site/8)%3;
    int rel=view==1?6+((site+d+site/8)&1):family+(view?3:0);
    int t=seed+view*9553;
    int pull=(site/3+site+d+deck)%4;
    int width=800-55*pull-dice(t,140,52);
    int ax=100+dice(t,130,601),ay=60+dice(t,131,361);
    if(view==1){
        width=769-83*pull-dice(t,139,69);
        /* Macro studies of the clock, pulley, stair, well, or bedstead.
         * Keep the feature at its actual location in the matching wide. */
        static const int focus[3][3][2]={
            {{569,140},{416,93},{192,152}},
            {{546,141},{200,112},{624,296}},
            {{251,303},{359,175},{217,225}}
        };
        if(site&&(site+d+site/5)%4==0){
            rel=family;
            width=414+dice(t,22,102);
            ax=focus[deck][family][0]*2-400+dice(t,241,81)-40;
            ay=focus[deck][family][1]*2-240+dice(t,298,81)-40;
            if(ax<0)ax=0;
            if(ay<0)ay=0;
            if(ax>800)ax=800;
            if(ay>480)ay=480;
        }
    }else if(view==2){
        static const int face[3][3][2]={
            {{468,145},{455,143},{425,140}},
            {{318,143},{326,205},{317,133}},
            {{381,150},{520,219},{358,151}}
        };
        ax=face[deck][family][0]+dice(t,44,249)-124;
        ay=face[deck][family][1]+dice(t,43,158)-79;
        width=791-97*pull-dice(t,151,47);
        if(deck==2&&family==1)width=799-dice(t,151,105);
    }
    if(!site&&d==0)width=800;
    int image=cuts[deck][site][view];
    if(image){
        if(image==1)image=44+d;
        /* The focus stays on the motif as the aperture changes per round. */
        int tight=view==1?177:(view==2?104:112);
        width=800-dice(t,610,tight+1);
        ax=224+dice(t,612,353);ay=132+dice(t,613,217);
    }else image=base+rel;
    /* On the second look move toward the object in that very painting,
       e.g. the spoon on the left pan, the railcar, or the ledger key.
       A close portrait in a detail slot keeps the wider framing. */
    if(image>=137 && image<=160 && view==1 && cuts[deck][site][0]==image){
        static const int16_t motif[24][2]={
            {500,265},{208,389},{530,263},{406,140},
            {399,221},{532,332},{279,326},{345,402},
            {191,155},{384,221},{453,217},{376,197},
            {232,242},{327,241},{478,371},{582,274},
            {409,177},{410,309},{429,346},{412,305},
            {324,219},{297,263},{575,226},{504,190}
        };
        const int16_t *at=motif[image-137];
        width=446+dice(t,619,83);
        int x=at[0]-width/2+dice(t,620,47)-23;
        int y=at[1]-width*3/10+dice(t,621,39)-19;
        folio(f,image,x,y,width,mirror);
        return;
    }
    int x=(800-width)*ax/800,y=(800-width)*ay/800;
    folio(f,image,x,y,width,mirror);
}

void draw_night(Page f,int district,int deck,int site,int view,int mark,int stamp,int claimed,int solved){
    if((unsigned)district>=16||(unsigned)deck>=3||(unsigned)site>=32||(unsigned)view>=3){
        kas_clear(f,B);
        return;
    }
    int seed=1201+district*96+deck*32+site;
    int addr=1+deck*32+site, n=district+1;
    const char code[]={'N',(char)('0'+n/10),(char)('0'+n%10),'-',
                       (char)('0'+addr/10),(char)('0'+addr%10),0};
    /* Address and image seed belong to the physical position. Use the
       same rotation as world/tools/validate_world.py for the scene, its
       foreground and the objects in the close-up. Stair stays at zero. */
    if(site)site=1+(site-1+11*district+7*deck)%31;
    int original=cuts[deck][site][view];
    int dial=view==1&&!site&&!deck;
    int mirror=((site/3+district/2+deck+site/8)&1);
    int s=(dice(seed,16,2)?1:-1)*(view==2?-1:1);
    painting(f,district,deck,site,view,seed,mirror,dial);
    if(dial)sorting_dial(f,district,solved,seed);
    else{
        if(view==2)s=(mirror?-1:1)*(deck==1?-1:1);
        light(f,seed,view==2?s:-s,solved,!view);
        static const int cards[3][8]={
            {2,4,6,10,16,19,26,31},{8,16,19,25,-1,-1,-1,-1},{7,14,23,30,-1,-1,-1,-1}
        };
        int card=-1;
        for(int j=0;j<8;j++)if(cards[deck][j]==site)card=j;
        if(view==1&&card>=0)postcard(f,district,seed,s,card+(deck?deck*3:0));
        else if(site&&original<137&&!(view==2&&deck==2&&(site+2*district+deck+site/8)%3==2))near_field(f,deck,site,s,seed,solved,view);
        if(!site)plate(f,mirror?34:613,412,deck==0?"EXCHANGE":"STAIRS",2,solved);
    }
    /* The district crest is unique to this postal round. */
    bar(746,-3,746,31,7,B);bar(745,-3,745,31,2,W);
    emblem(f,746,52,district);
    arc(746,52,39,85,151,3,W);
    arc(746,52,36,212,261,2,W);
    address(f,seed,mark,solved,code);
    if(stamp){
        int k=view==1?2:1;
        int left=s<0;
        if(deck>=1&&view==2)left=(((site+2*district+deck+site/8)%3)!=2)^mirror;
        int x=left?32:768-132*k;
        ticket(f,x,450-81*k,k,stamp,claimed,code,seed);
    }
}
