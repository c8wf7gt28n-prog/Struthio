/* The furnishings of Aethelgard. Distances here are measured on the same
 * floor in every cut. Every part has a front, a back and a fixed position.
 * Story changes come from the selected turn, including comparisons. */
#include "section.h"
#include "game.h"
#include "draw.h"

#define B sc_box
#define L sc_line
#define Q sc_quad
#define T sc_tube
#define D sc_disk
#define R sc_ring
enum { X,Y,Z };
static int c(int turn,int radius){ return kas_icos(turn)*radius/1024; }
static int s(int turn,int radius){ return kas_isin(turn)*radius/1024; }

/* Shared foundry patterns. A turned casting can flare out or neck in. */
static void lathe(int x,int y,int z,int low,int high,int rise,int light){
    for(int a=0;a<256;a+=16){
        int u=a+16,shade=light+c(a-48,5);
        Q(x+c(a,low),y+s(a,low),z, x+c(u,low),y+s(u,low),z,
          x+c(u,high),y+s(u,high),z+rise, x+c(a,high),y+s(a,high),z+rise,shade);
    }
    R(x,y,z,Z,low,1,1);
    R(x,y,z+rise,Z,high,1,16);
}
static void rim(int x,int y,int z,int radius,int shade){
    D(x,y,z,Y,radius,shade);
    R(x,y,z,Y,radius,3,0);
    R(x,y,z,Y,radius-2,1,16);
}
static void wheel(int x,int y,int z,int radius,int a){
    R(x,y,z,Y,radius,6,1);
    R(x,y,z,Y,radius,3,16);
    for(int i=0;i<256;i+=32){
        int u=x+c(i+a,radius),v=z+s(i+a,radius);
        L(x,y,z,u,y,v,3,0);L(x,y,z,u,y,v,1,16);
    }
    T(x,y-4,z,Y,8,radius/4,14);
    D(x,y+5,z,Y,radius/6,0);
    D(x,y-5,z,Y,radius/6,0);
}
static void gauge(int x,int y,int z,int radius,int a){
    T(x,y-4,z,Y,8,radius,6);
    for(int side=-1;side<=1;side+=2){
        int u=y+side*5;
        rim(x,u,z,radius,16);
        for(int i=-16;i<=144;i+=16){
            L(x+c(i,radius-3),u,z+s(i,radius-3),x+c(i,radius-6),u,z+s(i,radius-6),1,0);
        }
        L(x,u,z,x+c(a,radius-4),u,z+s(a,radius-4),2,0);
        D(x,u,z,Y,2,0);
    }
}
static void posts(int x,int y,int w,int d,int z,int rad){
    for(int i=0;i<4;i++) {
        int u=x+(i&1)*w,v=y+((i>>1)&1)*d;
        B(u-rad,v-rad,0,u+rad,v+rad,z,7);
        B(u-rad-2,v-rad-2,0,u+rad+2,v+rad+2,5,15);
    }
}
static void bench(int x,int y,int w,int d,int z){
    posts(x+6,y+5,w-12,d-10,z-5,3);
    B(x,y,z-7,x+w,y+d,z,13);
    for(int v=y+10;v<y+d-3;v+=10)L(x,v,z+1,x+w,v,z+1,1,1);
}
static void ladder(int x,int y,int z,int width,int height){
    for(int u=x;u<=x+width;u+=width){
        L(u,y,z,u,y,z+height,5,0);L(u,y,z,u,y,z+height,2,16);
    }
    for(int i=9;i<height;i+=11){
        L(x,y,z+i,x+width,y,z+i,4,0);L(x,y,z+i,x+width,y,z+i,2,16);
    }
}
static void cup(int x,int y,int z){
    T(x,y,z,Z,10,6,16);D(x,y,z+11,Z,5,0);R(x+7,y,z+5,Y,3,2,15);
}
static void hollow(int x,int y,int z,int w,int h,int light){
    B(x,y,z,x+w,y+7,z+h,light);
    B(x+4,y-1,z+4,x+w-4,y+8,z+h-4,2);
}
static void chain(int x,int y,int z,int h){
    for(int a=0;a<h;a+=7)R(x,y,z+a,(a/7)&1,4,2,15);
}
static void grille(int x,int y,int z,int width,int depth,int gap){
    B(x,y,z,x+width,y+depth,z+2,1);
    for(int u=2;u<width;u+=gap)L(x+u,y,z+3,x+u,y+depth,z+3,2,14);
    L(x,y+depth/2,z+4,x+width,y+depth/2,z+4,2,8);
}
static void spigot(int x,int y,int h,int rad){
    T(x,y,0,Z,h,rad,8);
    T(x,y,h-6,Z,6,rad+3,12);
    T(x,y,3,Z,6,rad+3,13);
    D(x,y,h+1,Z,rad-2,0);
}
static void girder(int x,int y,int z,int w,int h){
    for(int u=x;u<=x+w;u+=w){
        B(u-3,y-4,z,u+3,y+4,z+h,9);
        B(u-6,y-7,z,u+6,y+7,z+6,14);
    }
    B(x-6,y-5,z+h-6,x+w+6,y+5,z+h,13);
}

/* B5-02. Blanket pulled over the bench, brass collars on the pipe.
 * The drawing changes when Kas takes up the chair and, later, the key. */
static void bed(int x,int y,int folded){
    bench(x,y,110,43,25);
    T(x-5,y+33,13,X,120,6,7);
    for(int i=0;i<2;i++)T(x+16+70*i,y+33,13,X,6,8,14);
    B(x+1,y+1,25,x+109,y+42,30,15);
    for(int side=0;side<=110;side+=110){
        int h=side?44:59;
        for(int v=0;v<=43;v+=43)T(x+side,y+v,0,Z,h,2,12);
        for(int v=7;v<43;v+=7)L(x+side,y+v,29,x+side,y+v,h-2,2,9);
        T(x+side,y,h,Y,43,2,15);
    }
    B(x+4,y+5,31,x+24,y+37,37,16);
    int a=x+(folded?70:28),b=x+105;
    B(a,y,31,b,y+43,35,5);
    Q(a,y+43,35,b,y+43,35,b-4,y+49,21,a+8,y+49,12,6);
    for(int i=a+3;i<b-2;i+=5)L(i,y+1,36,i,y+43,36,1,12);
    for(int i=0;i<2;i++){
        L(a+4+i*5,y,36,a+4+i*5,y+43,36,2,16);
        L(a+4+i*5,y+43,36,a+11+i*5,y+49,14,2,16);
    }
    B(a,y,36,a+6,y+5,37,1);
}
static void home(int flags){
    int chair=readout(51,0),key=readout(57,0),call=readout(13,0);
    int table=readout(81,0),lock=readout(46,0);
    /* A dark hearth mat separates the blanket from the floorboards. */
    B(84,92,0,213,151,2,3);
    for(int i=92;i<209;i+=9)L(i,148,3,i,151,3,2,15);
    bed(94,98,(flags&KEPT)||chair);
    if((key>=11&&(key&1))||table>=2)bed(94,155,1);
    else if(chair){
        int x=145,y=171;
        bench(x,y,26,24,25);
        girder(x,y,21,26,30);
        L(x,y,40,x+26,y,40,3,12);
        if(chair>=2)for(int i=0;i<4;i++)
            R(x+6+14*(i&1),y+5+14*(i/2),2,Z,9,2,16);
        if(chair>=3){
            B(109,166,1,132,180,3,16);
            for(int i=0;i<6;i++)D(112+i*3,173,4,Z,1,0);
        }
        if(chair>=7){
            L(170,124,37,182,136,37,3,16);
            L(170,136,37,182,124,37,3,16);
        }
        if(chair==12){cup(132,109,36);cup(148,109,36);}
    }
    if(table>=2){
        B(119,103,36,174,197,42,12);
        int laid=readout(83,0);
        for(int i=0;i<4;i++){
            int x=132+28*(i%2),y=124+50*(i/2),item=readout(84,i);
            R(x,y,43,Z,10,2,3);
            if(item<0||!(laid&(1<<item)))continue;
            if(item==0)B(x-8,y-8,43,x+8,y+8,47,4);
            if(item==1){D(x,y-6,43,Z,5,16);L(x,y-6,44,x,y+10,44,3,3);}
            if(item==2){B(x-9,y-5,43,x+9,y+5,47,4);T(x-3,y,47,Z,8,3,14);}
            if(item==3){cup(x,y,43);L(x,y,45,x+48,y,4,2,16);}
        }
    }
    if(lock){
        girder(96,93,0,89,112);
        B(122,89,68,168,98,99,5);
        for(int i=0;i<3;i++){
            int u=132+13*i;
            D(u,99,92,Y,4,i==lock-1?16:3);
            D(u,88,92,Y,4,i==lock-1?16:3);
        }
        int offset=readout(47,0)==1?15:0;
        B(146-offset,87,71,186-offset,100,82,13);
        wheel(136,101,78,10,lock*7);
        wheel(136,86,78,10,lock*7);
    }
    if(call){
        girder(208,126,0,29,68);
        L(224,126,65,224,126,50,2,14);
        if(call>=2)wheel(212,132,63,10,12);
        if(call>=3){lathe(224,126,41,9,6,10,10);T(224,126,36,Z,6,2,14);}
        if(call>=4)L(212,132,71,176,94,105,2,16);
        if(call>=5)for(int i=0;i<3;i++)R(224,126,26-i*7,Z,6+4*i,2,15);
    }
    if(flags&ROOF){
        girder(85,117,0,148,110);
        for(int i=0;i<8;i++) B(87+i*18,100,109,104+i*18,152,113,7+i%2*5);
        wheel(230,129,69,13,0);
    }
}
static void manifold(int flags){
    T(78,133,22,X,164,11,9);
    for(int i=0;i<4;i++){
        int x=92+i*45,z=55+(i&1)*19;
        spigot(x,133,99+(i&1)*21,8);
        T(x,119,z,Y,44,7,6);wheel(x,165,z,17,i==3&&(flags&FLOOD)?24:0);
        gauge(x,133,112+(i&1)*21,13,flags&FLOOD?120:38);
        for(int j=0;j<(i?4-i:4);j++)T(x,133,32+4*j,Z,2,10,16);
    }
    grille(80,178,0,160,20,7);
}
static void gallery(int water){
    for(int i=0;i<3;i++){
        int y=99+i*31;
        B(76,y,1,244,y+29,6,10);
        B(79,y+3,6,241,y+25,7,2);
        if(water)for(int j=0;j<14;j++)L(84+11*j,y+4,8,84+11*j,y+13+j%10,8,1,16);
    }
    grille(121,96,8,79,99,7);
    ladder(86,158,0,25,141);
    T(213,94,16,Y,98,6,7);spigot(213,115,74,6);
    gauge(213,115,82,12,water?33:118);
}
static void listening(int signal){
    int x=118,y=132;
    B(98,107,0,222,159,7,6);
    girder(x,y,6,84,121);
    hollow(x+5,y,8,74,109,14);
    B(x+12,y-4,19,x+72,y+11,108,6);
    for(int i=0;i<2;i++){
        int v=i?y+12:y-5;
        rim(160,v,82,18,signal?15:1);
        for(int j=0;j<3;j++)D(146+j*14,v,36,Y,4,16);
        L(179,v,50,191,v,50,4,16);
        L(126,v,11,194,v,11,3,signal?16:1);
    }
    for(int i=0;i<2;i++){
        int u=87+146*i;
        spigot(u,145,78,7);
        T(u,120,78,Y,58,8,8);R(u,178,78,Y,10,3,16);
        D(u,179,78,Y,6,2);
    }
}
static void bath(int water){
    /* Sunken tiled bed, depth markings, two bent rails, ladder and board. */
    int state=readout(104,0);
    B(72,94,0,248,198,6,12);
    B(78,100,6,242,192,8,water?3:6);
    for(int j=0;j<2;j++){
        int y=94+98*j,x=72+170*j;
        B(72,y,3,248,y+6,19,12);
        B(x,94,3,x+6,198,19,12);
        for(int i=82;i<241;i+=10)L(i,y,20,i,y+6,20,1,2);
        for(int i=104;i<191;i+=10)L(x,i,20,x+6,i,20,1,2);
    }
    if(!water){
        for(int i=79;i<242;i+=12)L(i,100,9,i,192,9,1,2);
        for(int j=101;j<192;j+=12)L(78,j,9,242,j,9,1,2);
        /* The abandoned outlines in the tilework, one with a shortened leg. */
        for(int i=0;i<3;i++){
            int x=125+i*8,y=117+29*i;
            R(x,y,11,Z,5,2,16);
            for(int k=-1;k<=1;k+=2){
                int end=x+65-8*(i==1&&k==1);
                L(x+5,y+2*k,11,x+11,y+8*k,11,2,16);
                L(x+11,y+8*k,11,x+29,y+10*k,11,2,16);
                L(x+29,y+10*k,11,x+30,y+6*k,11,2,16);
                L(x+30,y+6*k,11,end,y+6*k,11,2,16);
                L(end,y+6*k,11,x+38,y,11,1,16);
            }
        }
        int open=state>=4;
        D(97,150,10,Z,17,open?0:11);
        R(97,150,11,Z,17,3,16);
        if(open)rim(97,133,27,16,10);
        else L(89,154,12,101,141,12,2,16);
    }else{
        for(int i=0;i<3;i++){
            int y=115+i*31;
            for(int j=0;j<14;j++)L(80+j*12,y,19,85+j*12,y,19,3,16);
        }
        R(115,171,19,Z,13,6,16);
    }
    for(int i=0;i<5;i++)B(211+6*i,136,8,217+6*i,155,10+i*3,10);
    for(int y=136;y<=155;y+=19){
        L(216,y,12,216,y,29,3,1);L(216,y,29,241,y,49,4,2);L(241,y,49,241,y,9,3,1);
        L(216,y,29,241,y,49,2,16);
    }
    for(int i=0;i<2;i++){
        int x=state==5?84:220+i*10,y=state==5?125+i*16:181;
        B(x,y,9,x+7,y+12,23,5);
        L(x,y+6,24,x+7,y+6,24,2,16);
    }
    ladder(92,124,8,24,95);
    spigot(225,109,61,4);gauge(225,109,72,14,water?43:112);
    B(85,120,91,124,157,96,7);
    B(98,131,96,159,149,100,16);
    L(153,131,101,153,149,101,2,0);
    for(int x=88;x<=120;x+=32){
        L(x,124,96,x,124,125,3,14);
        L(x,124,125,x,154,125,3,14);
        L(x,154,125,x,154,96,3,14);
    }
    B(145,129,100,156,151,103,5);
    Q(145,151,103,156,151,103,156,153,89,145,153,86,9);
    L(147,129,104,147,151,104,2,16);
}
static void archive(int flags){
    B(80,122,0,240,163,13,6);
    for(int i=0;i<5;i++){
        int x=83+i*31;
        B(x,125,13,x+29,159,134,4);
        for(int j=0;j<6;j++){
            int z=15+19*j,out=(flags&RECORD)&&i==2&&j==2?25:0;
            B(x+2,123+out,z,x+27,160+out,z+16,8+(j+i)%3);
            for(int k=0;k<2;k++){
                int y=out+(k?161:122);
                L(x+8,y,z+6,x+21,y,z+6,3,0);L(x+11,y,z+11,x+18,y,z+11,3,16);
            }
            if(out)B(x+4,155,z+16,x+25,181,z+17,16);
        }
    }
    chain(81,121,7,141);chain(239,157,7,141);
    T(84,120,127,Y,42,12,8);
}
static void seat(int x,int y,int z,int marked){
    T(x,y,z,Z,18,5,6);
    T(x,y,z,Z,4,11,12);
    B(x-13,y-11,z+18,x+13,y+11,z+23,marked?16:7);
    B(x-13,y+9,z+22,x+13,y+14,z+48,marked?16:9);
    for(int i=-1;i<=1;i+=2){
        int a=x+i*11;
        L(a,y-6,z+21,a,y-6,z+31,3,6);
        L(a,y-8,z+31,a,y+10,z+31,4,13);
    }
    B(x-6,y+8,z+39,x+6,y+15,z+44,marked?0:16);
}
static void theater(int flags){
    B(80,148,0,240,187,12,7);
    int state=readout(104,0);
    if(state>=4&&state<=5){
        D(155,123,1,Z,18,0);R(155,123,2,Z,18,4,16);
        rim(155,106,18,17,9);
    }
    for(int i=0;i<4;i++){
        seat(91+46*i,112,0,i==2);
        if(i!=1&&i!=2)seat(91+46*i,162,12,0);
    }
    /* Twin reels and perforated film return, in the gap between seats. */
    bench(127,142,66,42,58);
    B(144,145,58,176,176,89,6);
    for(int i=0;i<2;i++){
        int u=141+i*38;
        L(u,160,110,160,160,75,5,11);
        T(u,155,110,Y,10,18,3);
        for(int j=154;j<=166;j+=12){
            rim(u,j,110,18,13);
            for(int k=0;k<6;k++)D(u+c(k*43,10),j,110+s(k*43,10),Y,4,1);
            D(u,j,110,Y,2,0);
        }
    }
    L(139,161,127,180,161,127,2,16);
    T(160,119,75,Y,28,10,12);
    rim(160,118,75,11,(flags&EYE)?16:1);
    for(int i=0;i<4;i++)L(148,177,67+4*i,172,177,67+4*i,2,0);
}
static void aperture(int flags){
    int count=readout(12,0);
    B(84,103,0,236,157,8,7);
    girder(103,130,8,114,134);
    hollow(109,127,9,102,124,13);
    for(int i=0;i<2;i++){
        int y=i?137:124;
        Q(117,y,16,203,y,16,203,y,125,117,y,125,0);
        for(int j=0;j<3;j++) B(107,y-3,27+37*j,118,y+3,41+37*j,9);
        for(int j=0;j<5;j++){
            int x=124+j*18;
            rim(x,y,106,8,(count&(1<<j))?16:4);
            L(x-2,y,105,x+2,y,107,1,0);
        }
        R(160,y,59,Y,25,3,13);
        R(160,y,59,Y,19,2,10);
        if(flags&MIRROR)D(160,y,59,Y,17,16);
        else wheel(160,y+i*8-4,59,15,count*4);
    }
    grille(118,159,0,84,34,5);
}
/* Split stairs. The two flights are bolted to the same central platform. */
static void brass_landing(void){
    bench(140,116,40,60,68);
    for(int side=-1;side<=1;side+=2){
        int x=160+side*20;
        for(int j=0;j<10;j++){
            int u=x+j*7*side,h=62-j*6;
            B(u,117,h-6,u+side*7,175,h,9+j%2*4);
            if(j%3==0)for(int y=119;y<=173;y+=54)T(u,y,h,Z,37,2,13);
        }
        for(int y=119;y<=173;y+=54){
            L(x,y,100,x+70*side,y,40,5,2);
            L(x,y,100,x+70*side,y,40,2,16);
            L(x,y,55,x+63*side,y,0,6,5);
        }
    }
    for(int y=119;y<=173;y+=54)T(140,y,100,X,40,2,16);
}
static void porcelain(int x,int y,int z){
    T(x,y,z,Z,23,7,16);
    T(x,y,z+4,Z,4,8,5);
    T(x,y,z+17,Z,4,8,5);
    D(x,y,z+24,Z,4,0);
}
static void loft(int flags){
    bench(91,103,137,70,43);
    girder(98,112,43,122,66);
    for(int j=0;j<3;j++){
        int x=119+j*40;
        L(x,111,104,x,111,86,5,0);
        for(int z=80;z<100;z+=6)T(x,111,z,Z,4,9,14);
        T(x,111,44,Z,37,4,11);
    }
    B(97,125,43,222,189,50,4);
    for(int j=0;j<9;j++){
        int x=110+(j%5)*24,y=140+j/5*29;
        R(x,y,51,Z,11,2,16);
        if(j<8||!(flags&FUSE))porcelain(x,y,51);
    }
    L(202,168,52,216,168,52,3,16);
    for(int i=0;i<3;i++)B(102,145,13+i*9,215,171,20+i*9,7);
}
static void sluice(int flags){
    girder(83,137,0,154,124);
    T(77,137,96,X,165,5,11);
    for(int i=0;i<3;i++){
        int x=94+51*i,h=i==2&&(flags&CLEARED)?35:0;
        grille(x,102,0,32,83,6);
        B(x,133,5+h,x+30,141,65+h,5);
        B(x,130,58+h,x+30,144,66+h,14);
        for(int j=0;j<4;j++)B(x+3+j*7,131,10+h,x+5+j*7,143,56+h,10);
        T(x+15,137,60+h,Z,68-h,3,13);
        D(x+15,137,128,Z,6,16);
    }
    T(160,125,96,Y,45,5,6);
    wheel(160,173,96,28,flags&CLEARED?20:0);
}
static void paper_lift(int flags){
    int z=(flags&LIFT)?23:3;
    posts(110,110,94,77,138,4);
    B(101,102,z,213,195,z+7,13);
    B(101,102,133,213,195,141,6);
    for(int y=110;y<=187;y+=77){
        for(int i=0;i<5;i++){
            int x=111+i*18;
            for(int j=0;j<3;j++){
                if((flags&LIFT)&&i>=2&&y==187)continue;
                int h=z+6+j*32;
                L(x,y,h,x+18,y,h+32,3,13);
                L(x+18,y,h,x,y,h+32,2,8);
            }
        }
        B(108,y-2,z+100,206,y+2,z+105,11);
    }
    for(int x=110;x<=204;x+=94)L(x,110,z+55,x,187,z+55,4,12);
    B(126,121,z+7,176,149,z+44,5);B(132,125,z+44,171,144,z+47,16);
    L(152,126,z+48,152,143,z+48,2,1);
    for(int x=87;x<=232;x+=145){
        wheel(x,144,127,15,z*2);
        T(x,144,124,X,x==87?23:-28,4,9);
        chain(x,144,86-z,40+z);
        B(x-8,132,30-z,x+8,156,86-z,5);
        B(x-9,131,44-z,x+9,157,48-z,15);
    }
}
static void kitchen(int flags){
    bench(104,113,112,54,39);
    seat(132,184,0,0);
    if(flags&KITCHEN)seat(184,184,0,1);
    /* Enamel kettle, dark rim, crooked spout, hanging spoons. */
    T(157,135,39,Z,4,19,2);
    lathe(157,135,43,15,17,8,10);
    lathe(157,135,51,17,10,14,10);
    T(157,135,65,Z,3,12,14);T(157,135,68,Z,4,4,4);
    R(157,135,65,Y,19,4,1);
    L(170,135,47,180,135,58,8,14);L(180,135,58,184,135,68,6,14);
    cup(124,151,39);cup(197,150,39);
    /* Disconnected Bakelite receiver. */
    T(185,120,45,X,22,4,3);
    T(184,120,44,Y,8,6,2);T(208,120,44,Y,8,6,2);
    girder(86,106,0,143,110);
    for(int j=0;j<6;j++){
        int x=100+j*20,h=69+(j%3)*6;
        L(x,106,104,x,106,h,3,13);rim(x,106,h,6,16);
    }
}
static void workshop(int flags){
    bench(85,113,140,72,42);
    T(124,133,43,Z,45,5,8);
    T(124,110,87,Y,45,7,12);
    wheel(124,110,87,31,5);
    T(124,137,87,Y,26,28,7);
    rim(124,164,87,27,11);
    R(124,164,87,Y,17,2,3);
    rim(124,165,87,8,0);
    spigot(232,122,113,4);
    T(189,122,112,X,44,4,10);
    L(189,122,112,189,122,92,4,12);
    lathe(189,122,80,18,8,14,8);
    D(189,122,80,Z,17,16);
    B(166,139,42,212,177,46,1);
    if(!(flags&LENS)){
        D(189,158,47,Z,15,16);D(194,155,48,Z,13,2);
    }
}
static void spiral(int seen){
    int count=seen?21:22;
    spigot(160,146,147,7);
    for(int i=0;i<count;i++){
        int a=12*i,h=6+6*i,u=160+c(a,54),v=146+s(a,54);
        Q(160,146,h,u,v,h,160+c(a+12,54),146+s(a+12,54),h,160,146,h,10+5*(i&1));
        L(160,146,h,u,v,h,2,2);
        L(u,v,h,160+c(a+12,54),146+s(a+12,54),h,4,7);
        if(!(i&1))L(u,v,h,u,v,h+32,3,14);
        L(u,v,h+32,160+c(a+12,54),146+s(a+12,54),h+38,4,3);
        L(u,v,h+32,160+c(a+12,54),146+s(a+12,54),h+38,2,16);
    }
}
static void service(int flags){
    B(107,115,0,201,151,128,4);
    for(int y=110;y<=153;y+=43){
        hollow(112,y,12,84,106,13);
        int outside=y<120?y-4:y+11;
        for(int i=0;i<6;i++)L(126,outside,85+i*4,182,outside,85+i*4,2,12);
        for(int z=32;z<=60;z+=28)B(143,y-4,z,165,y+10,z+7,14);
        if(flags&LIFT)porcelain(154,y+3,39);
        rim(128,outside,68,6,(flags&LIFT)?16:4);
        for(int i=0;i<2;i++){
            R(174+i*9,outside,48,Y,4,2,16);
            L(178+i*9,outside,48,178+i*9,outside,i?38:42,2,16);
        }
        L(170,outside,48,170,outside,42,2,16);
        L(170,outside,42,178,outside,42,2,16);
    }
    for(int i=0;i<3;i++)T(97+i*28,130,122,Z,27,6,7);
    ladder(213,132,0,26,141);
    grille(101,166,0,102,23,6);
}
static void district(int r);
void section_fixture(int r){
    int flags=readout(2,0),water=readout(91,r);
    switch(r){
    case 0:home(flags);break;
    case 1:manifold(flags);break;
    case 2:gallery(water);break;
    case 3:listening(flags&SIGNAL);break;
    case 4:bath(water);break;
    case 5:archive(flags);break;
    case 6:theater(flags);break;
    case 7:aperture(flags);break;
    case 8:brass_landing();break;
    case 9:loft(flags);break;
    case 10:sluice(flags);break;
    case 11:paper_lift(flags);break;
    case 12:kitchen(flags);break;
    case 13:workshop(flags);break;
    case 14:spiral(readout(30,r)>1);break;
    case 15:service(flags);break;
    default:if(r>=16&&r<512)district(r);break;
    }
}

/* The sixteen trades. Each street shares its own district's fabrication
 * patterns, but the load, spacing and number of parts depend on the site. */
static void cargo(int x,int y,int n){
    int h=98+5*(n%7),l=29+(n*7)%30;
    spigot(x-33,y,h,9);
    B(x-45,y-8,h-12,x+54,y+8,h,14);
    L(x-33,y,h-53,x+31,y,h-10,7,6);
    L(x-33,y,h-53,x+31,y,h-10,2,16);
    wheel(x-34,y+13,h-30,18,n);
    T(x-34,y,h-30,Y,11,5,8);
    for(int j=0;j<=n%2;j++){
        int u=x+42-j*35,b=h-l+j*11;
        wheel(u,y,h,10,n);
        chain(u,y,b,h-b);
        R(u,y,b-8,Y,9,5,1);R(u,y,b-8,Y,9,2,16);
        B(u-12,y-11,b-37,u+12,y+11,b-17,10);
        for(int i=-1;i<2;i+=2)B(u+i*8-1,y-12,b-38,u+i*8+1,y+12,b-16,3);
    }
}
static void press(int x,int y,int n){
    int gap=9+n%5*6;
    bench(x-56,y-21,112,42,31);
    girder(x-46,y,31,92,85);
    B(x-42,y-19,31+gap,x+42,y+19,42+gap,9);
    T(x,y,40+gap,Z,76-gap,10,7);
    for(int i=0;i<3;i++)T(x,y,73+i*10,Z,4,13,13);
    gauge(x,y,123,20,n*5);
    for(int side=-1;side<=1;side+=2){
        T(x+34*side,y-18,40+gap,Y,36,9,10);
        if(n&1)gauge(x+37*side,y+7,90,10,n);
    }
    B(x-38,y-17,31,x+37,y+17,34,15);
}
static void scales(int x,int y,int n){
    int tilt=(n*17)%41-20;
    T(x,y,0,Z,9,27,10);T(x,y,9,Z,114,6,11);
    L(x-41,y,103-tilt,x+41,y,103+tilt,7,2);
    L(x-41,y,103-tilt,x+41,y,103+tilt,3,16);
    gauge(x,y+8,106,16,64+tilt);
    for(int sign=-1;sign<=1;sign+=2){
        int u=x+sign*41,z=103+sign*tilt;
        for(int i=0;i<3;i++)L(u,y,z,u+c(i*85,21),y+s(i*85,21),z-49,2,16);
        lathe(u,y,z-57,10,21,8,10);
        T(u,y,z-57,Z,2,10,5);
        for(int j=0;j<1+(sign*tilt<0?3:n%2);j++)T(u,y,z-54+7*j,Z,6,9,13);
    }
}
static void listening_tubes(int x,int y,int n){
    int count=n==23?3:2+n%2;
    T(x-44,y+12,13,X,88,7,9);
    for(int i=0;i<count;i++){
        int u=x+(2*i-count+1)*21,z=64+(i*32+n*11)%56;
        spigot(u,y+12,z,6);
        T(u,y-26,z,Y,41,7,10);
        for(int k=0;k<4;k++)T(u,y-20+5*k,z,Y,4,9,12);
        T(u,y-29,z,Y,8,16,10);
        rim(u,y-30,z,16,1);
        R(u,y-31,z,Y,8,1,9);R(u,y-31,z,Y,4,2,6);
        if(i!=1)wheel(u,y+24,42,11,n);
    }
}
/* The same trunk supports a salt orchard and a locksmith's crop. */
static void tree(int x,int y,int n,int keys){
    B(x-50,y-24,0,x+50,y+24,19,12);
    B(x-47,y-21,19,x+47,y+21,20,keys?2:5);
    for(int i=0;i<14;i++){
        int u=x+(i*19+n)%76-38,v=y+(i*23)%32-16;
        L(u,v,21,u+6,v,21,2,keys?9:16);
    }
    int dx=(n%9)-4;
    L(x,y,20,x+dx,y+5,72,12,1);
    L(x,y,20,x+dx,y+5,72,6,13);
    for(int i=0;i<6;i++){
        int a=i*44+n*5,w=34+(n+i*5)%21;
        int u=x+c(a,w),v=y+s(a,33),h=92+(i*9+n*3)%38;
        int p=(u+x+2*dx)/2,q=(v+y)/2;
        L(x+dx,y+5,64,p,q,h-16,7,3);
        L(x+dx,y+5,64,p,q,h-16,3,13);
        L(p,q,h-16,u,v,h,5,2);L(p,q,h-16,u,v,h,2,16);
        L(p,q,h-16,p-6,q,h+10,3,10);
        if(keys){
            chain(u,v,h-22,22);
            R(u,v,h-26,Y,6,3,14);
            B(u-8,v-4,h-42,u+8,v+4,h-27,12);
            D(u,v-5,h-32,Y,2,1);D(u,v+5,h-32,Y,2,1);
        }else{
            for(int j=0;j<4;j++){
                int t=a+64*j;
                Q(u,v,h,u+c(t,8),v+s(t,7),h+4,u+c(t,13),v+s(t,9),h+18,u,v,h+14,15-j*2);
            }
        }
    }
}
static void coal(int x,int y,int n){
    int h=99+n%4*12;
    posts(x-40,y-21,80,42,h-15,4);
    lathe(x,y,h-65,12,38,42,8);
    T(x,y,h-23,Z,20,38,9);
    D(x,y,h-2,Z,36,0);
    for(int i=0;i<18;i++){
        int a=i*73+n,b=10+i;
        B(x+c(a,b)-5,y+s(a,b)-4,h-4,x+c(a,b)+5,y+s(a,b)+4,h+(i*7)%11,2+i%4);
    }
    T(x,y,h-76,Z,12,12,12);
    wheel(x,y+26, h-61,13,n);
    T(x,y,h-61,Y,24,4,10);
    Q(x-15,y,h-76,x+15,y,h-76,x+15,y+38,7,x-15,y+38,7,8);
    for(int i=-15;i<=15;i+=30)L(x+i,y,h-72,x+i,y+38,11,6,14);
}
static void mirrors(int x,int y,int n){
    for(int i=0;i<3;i++){
        int u=x+(i-1)*37,v=y+(i==1?-14:10),h=95+(n*3+23*i)%37;
        hollow(u-18,v,4,36,h,15);
        B(u-19,v-5,0,u+19,v+10,7,13);
        for(int w=v-3;w<=v+10;w+=13){
            L(u-10,w,h-25,u+10,w,h-9,2,16);
            L(u-10,w,h-33,u+10,w,h-17,1,16);
            if(i==1){
                D(u,w,h-52,Y,9,6);
                Q(u-8,w,h-67,u+8,w,h-67,u+11,w,18,u-11,w,18,5);
            }
        }
        if(i==1)R(u,v+3,h+11,Y,9,4,12);
    }
}
static void signal_box(int x,int y,int n){
    for(int u=x-36;u<=x+36;u+=72){
        int h=u>x?83:111;
        spigot(u,y,h,5);
        B(u-15,y-10,h-50,u+15,y+10,h+25,5);
        for(int i=0;i<3;i++){
            int z=h+12-i*24;
            T(u,y-17,z,Y,34,10,9);
            for(int v=y-18;v<=y+18;v+=36)rim(u,v,z,10,(i==(n+(u>x))%3)?16:1);
        }
    }
    for(int u=x-51;u<=x+51;u+=17)B(u,y+14,0,u+4,y+43,3,5);
    for(int v=y+19;v<=y+41;v+=22)B(x-56,v,4,x+56,v+3,8,13);
    if(n&1)ladder(x-14,y,0,27,106);
}
static void stall(int x,int y,int n){
    int h=95+6*(n%5);
    bench(x-53,y-24,106,48,39);
    posts(x-49,y-20,98,40,h-10,2);
    for(int i=0;i<8;i++){
        int u=x-56+i*14,shade=i%2?15:3;
        for(int side=-1;side<=1;side+=2){
            int v=y+side*31;
            Q(u,y,h+11,u+14,y,h+11,u+14,v,h-10,u,v,h-10,shade);
            Q(u,v,h-10,u+14,v,h-10,u+13,v,h-20,u+1,v,h-20,shade);
        }
        T(u+7,y+(i%3-1)*8,39,Z,3+(n+i*7)%15,6,12);
    }
    T(x,y,54,Y,3,15,11);rim(x,y+3,54,14,15);
}
static void firebox(int x,int y,int n,int glass){
    int w=40+n%4*4;
    B(x-w,y-28,0,x+w,y+28,79,7);
    B(x-w-2,y-30,72,x+w+2,y+30,82,12);
    if(glass){
        int radius=23+n%3*3;
        lathe(x,y,82,15,radius,14,9);
        lathe(x,y,96,radius,10,19,9);
        T(x,y,115,Z,19,9,9);
        T(x,y,133,Z,5,12,12);
        D(x,y,139,Z,8,0);
        for(int i=-1;i<=1;i+=2)L(x+8*i,y+radius,95,x+6*i,y+11,114,2,16);
    }else for(int i=0;i<2;i++){
        int u=x-20+40*i,z=112+(n+i*17)%31;
        T(u,y,82,Z,z-82,12,7);T(u,y,z-7,Z,7,15,12);D(u,y,z+1,Z,10,1);
    }
    T(x,y-34,43,Y,68,30,9);
    for(int i=-1;i<=1;i+=2){
        int v=y+35*i;
        rim(x,v,43,30,2);R(x,v,43,Y,21,2,13);
        if(glass){
            D(x,v,43,Y,18,11);
            L(x-36,v,20,x,v,42,3,13);
            rim(x+6,v,47,9,16);
        }else{
            for(int j=0;j<4;j++)L(x-13,v,33+j*6,x+13,v,33+j*6,3,15);
            L(x+24,v,43,x+43,v,43,6,12);
        }
    }
}
static void garden(int x,int y,int n){
    girder(x-48,y,0,96,108);
    for(int j=0;j<2;j++){
        int u=x-43+j*44,z=4+(j+n)%3*10;
        B(u,y-5,z,u+42,y+5,z+67,6);
        T(u+21,y,z+66,Z,57-z,4,13);
        for(int i=0;i<5;i++)B(u+4+i*8,y-6,z,u+7+i*8,y+6,z+66,12);
    }
    for(int side=-1;side<=1;side+=2){
        int u=x+side*50;
        for(int j=0;j<9;j++){
            int v=y+s(j*23+n,10)+8,h=22+j*12,p=u+s(j*32+n,10);
            L(u,v,h-15,p,v,h,4,4);
            for(int a=0;a<256;a+=51)D(p+s(a,5),v,h+c(a,5),Y,4,16);
            D(p,v,h,Y,3,1);
        }
    }
}
static void sheets(int x,int y,int n){
    for(int j=0;j<2;j++){
        int v=y-25+j*50,h=84+(j*23+n*7)%39;
        girder(x-49,v,0,98,h);
        for(int i=0;i<3;i++){
            int u=x-43+i*30,z=h-52-(n+i*7+j*3)%24,v2=v+(i-1)*13;
            Q(u,v,h-8,u+26,v,h-8,u+26,v2,z+5,u,v2,z,15-i*2);
            for(int a=0;a<=20;a+=20)L(u+3+a,v,h-2,u+3+a,v,h-13,3,5);
            L(u,v2,z,u+26,v2,z+5,2,3);
            L(u,v,h-8,u,v2,z,1,1);
        }
    }
}
static void belfry(int x,int y,int n){
    int count=n%2?1:2;
    girder(x-51,y,0,102,141);
    for(int j=0;j<count;j++){
        int u=x+(2*j-count+1)*24,h=91-(j*14+n%7*4),r=count==1?37:21;
        chain(u,y,h+22,112-h);
        T(u,y,h+14,Z,10,7,11);
        lathe(u,y,h,r*2/3,7,15,8);
        lathe(u,y,h-32,r*5/6,r*2/3,32,10);
        lathe(u,y,h-42,r,r*5/6,10,10);
        T(u,y,h-44,Z,5,r,11);
        T(u,y,h-57,Z,13,4,4);T(u,y,h-61,Z,7,8,13);
    }
    L(x+46,y+7,133,x+44,y+14,25,3,12);
    R(x+44,y+14,18,Y,7,3,15);
}
static void rooftops(int x,int y,int n){
    int h=56+n%4*8;
    posts(x-44,y-23,88,46,h-10,3);
    for(int u=x-54;u<x+54;u+=12)for(int side=-1;side<=1;side+=2){
        Q(u,y,h+21,u+12,y,h+21,u+12,y+side*31,h-11,u,y+side*31,h-11,6+(u%5));
        L(u,y,h+21,u,y+side*31,h-11,2,15);
    }
    T(x-55,y+32,h-12,X,113,5,13);
    spigot(x+51,y+32,h-12,5);
    T(x,y,h+19,Z,43,3,13);
    int a=c(n*19,33),b=s(n*19,33),z=h+53;
    L(x-a,y-b,z,x+a,y+b,z,4,15);
    for(int side=-1;side<=1;side+=2){
        L(x+a*2/3,y+b*2/3,z+side*10,x+a,y+b,z,3,14);
        L(x-a,y-b,z+side*10,x-a/2,y-b/2,z,4,11);
    }
}

/* Sight lines repeat the objects in the inspection text. As the camera
 * rounds the corner, it becomes possible to see underneath the bench. */
static void tokens(int x,int y,int z,int n){
    for(int i=0;i<4;i++){
        int u=x-10+20*(i&1),v=y-11+22*(i/2);
        T(u,v,z,Z,4,7,13);
        if(n&1)D(u,v,z+5,Z,3,0);
        else L(u-3,v,z+5,u+3,v,z+5,2,0);
    }
}
static void tool_head(int x,int y,int z,int d){
    /* A long shaft reads at both panel sizes. A hook, lit fork, scooped
     * head or jaw projects beyond it by one hand's breadth. */
    L(x,y,z,x+6,y,z+46,5,2);
    L(x,y,z,x+6,y,z+46,2,16);
    if(d==0){
        R(x+11,y,z+44,Y,7,3,16);
    }else if(d==2||d==5||d==6||d==9||d==14){
        B(x-3,y-3,z+37,x+16,y+3,z+52,10);
    }else if(d<5||d==7||d==8){
        L(x-2,y,z+43,x+14,y,z+43,4,13);
        for(int i=0;i<=16;i+=8)L(x-2+i,y,z+43,x-2+i,y,z+56,3,14);
    }else{
        L(x+6,y,z+40,x+8,y,z+60,3,12);
    }
}
static void locker(int x,int y,int z){
    B(x-23,y-20,z,x+23,y+20,z+36,7);
    B(x-24,y-21,z+32,x+24,y+21,z+39,13);
    for(int side=-1;side<=1;side+=2){
        B(x+side*14-2,y-22,z+2,x+side*14+2,y+22,z+39,4);
        B(x-4,y+side*23,z+20,x+4,y+side*24,z+31,15);
    }
}
static void worksite(int x,int y,int shot,int d){
    switch(shot){
    case 0:case 11:case 15:
        for(int i=0;i<=(shot==15);i++)L(78,178+i*12,2,244,178+i*12,2,4,i?4:16);
        locker(x,y,0);
        if(shot==11)tokens(x,y,40,d);
        if(shot==15)wheel(x,y+25,26,12,5);
        break;
    case 1:case 4:case 13:case 26:
        for(int i=0;i<5;i++){
            int w=i&1?23:17;
            B(x-21,y-12,i*13,x-21+w,y+12,i*13+12,7);
            B(x-20+w,y-12,i*13,x+22,y+12,i*13+12,9);
            rim(x+(i&1?12:-12),y+13,i*13+6,4,13);
        }
        if(shot==26)B(x-12,y-15,32,x+11,y-13,59,16);
        if(shot==13)spigot(x,y+28,80,5);
        if(shot==1)tokens(x,y,65,d);
        break;
    case 3:case 9:case 19:
        girder(x-22,y,0,44,111);
        chain(x,y,shot==19?77:90,shot==19?30:16);
        tool_head(x-6,y,shot==19?31:44,d);
        if(shot==3)bench(x-25,y-21,50,41,30);
        break;
    case 5:case 10:case 14:case 29:
        bench(x-24,y-33,48,66,35);
        B(x-22,y-31,35,x+22,y+31,39,shot==14?2:12);
        tool_head(x-3,y,40,d);
        if(shot==14){
            posts(x-20,y-28,40,56,99,1);
            for(int side=-1;side<=1;side+=2)L(x-21,y+side*28,98,x+21,y+side*28,98,3,16);
        }
        if(shot==10)B(x-8,y-6,57,x+5,y+6,74,16);
        break;
    case 7:case 18:case 25:
        if(shot==7){
            T(x,y,0,Z,37,19,10);D(x,y,38,Z,16,1);
            rim(x,y+23,18,18,14);
        }else if(shot==18){
            bench(x-24,y-23,48,46,32);
            B(x-21,y-20,32,x+21,y+20,35,5);
            tokens(x,y,36,d);
        }else{
            spigot(x,y-16,86,4);
            T(x,y-16,83,Y,28,3,11);
            lathe(x,y+12,67,16,7,15,9);
            T(x,y+12,59,Z,9,8,16);
            tokens(x,y,1,d);
        }
        break;
    case 8:case 12:case 17:case 21:case 27:
        grille(x-23,y-28,0,46,56,6);
        if(shot==27)grille(x-23,y-28,123,46,56,6);
        if(shot==12)locker(x,y-11,4);
        if(shot==17)grille(x-23,y-29,11,46,27,5);
        if(shot==8)tokens(x,y,4,d);
        else tool_head(x-3,y+12,4,d);
        break;
    case 20:
        spigot(x,y,54,6);
        R(x,y,73,Y,29,5,2);
        R(x,y,73,Y,29,2,16);
        for(int j=0;j<5;j++){
            int a=j*51+d;
            Q(x,y,73,x+c(a,24),y,73+s(a,24),x+c(a+21,24),y,73+s(a+21,24),
              x+c(a+21,7),y,73+s(a+21,7),14);
        }
        T(x,y-5,73,Y,10,7,9);
        break;
    case 22:case 23:
        locker(x,y,0);
        if(shot==22)locker(x,y,40);
        else B(x-13,y+23,1,x+13,y+44,3,13);
        break;
    case 24:
        bench(x-25,y-21,50,42,38);
        B(x-21,y-14,38,x+21,y+14,43,16);
        L(x,y-14,44,x,y+14,44,2,0);
        for(int i=0;i<4;i++)L(x-16,y-10+i*5,44,x-4,y-10+i*5,44,1,2);
        tool_head(x+8,y,44,d);
        break;
    case 28:
        B(x-25,y-27,16,x+25,y+27,25,11);
        tokens(x,y,25,d);
        for(int j=0;j<3;j++)wheel(x-15+(j%2)*30,y-27+(j/2)*54,10,10,0);
        L(x-20,y-24,24,x-20,y-40,51,3,12);
        L(x+20,y-24,24,x+20,y-40,51,3,12);
        L(x-20,y-40,51,x+20,y-40,51,3,12);
        break;
    default:
        girder(x-22,y,0,44,94);
        if(shot==2)chain(x+12,y,8,84);
        else if(shot==16)B(x-18,y-4,34,x+18,y+4,87,5);
        else if(shot==6)ladder(x-13,y,0,26,90);
        else rim(x+14,y,44,5,13);
        break;
    }
}
static void wharf(int x,int y){
    for(int i=0;i<5;i++)B(x-26,y-37+i*15,21,x+26,y-23+i*15,26,9+(i%2)*4);
    for(int i=0;i<4;i++)spigot(x-22+44*(i&1),y-32+64*(i/2),44,5);
    ladder(x-11,y+38,0,22,47);
    girder(x-23,y-17,26,46,72);
    R(x,y-17,68,Y,21,11,2);R(x,y-17,68,Y,21,8,16);
    for(int i=0;i<256;i+=64)L(x+c(i,17),y-17,68+s(i,17),x+c(i,25),y-17,68+s(i,25),4,0);
}
/* A street desk can be operated here or from the corresponding exchange.
 * Both ends use the same ticket, dial position and delivered state. */
static void post(int x,int y,int d){
    int done=readout(45,d),progress=readout(44,d);
    B(x-22,y-19,0,x+22,y+19,91,7);
    B(x-24,y-21,86,x+24,y+21,96,13);
    for(int i=0;i<3;i++){
        int u=x-14+i*14;
        T(u,y,96,Z,26,5,10);
        T(u,y,119,Z,7,6,readout(41,d*3+i)?14:5);
    }
    for(int k=-1;k<=1;k+=2){
        int v=y+k*20;
        rim(x,v,58,20,3);
        for(int i=0;i<3;i++)rim(x-13+i*13,v,82,5,done||i<progress?16:3);
        wheel(x,v+k*4,58,15,progress*10);
        B(x-17,v-2,22,x+17,v+2,34,13);
        B(x-14,v-3,26,x+14,v+3,30,1);
        if(done)B(x-12,v,27,x+12,v+k*17,29,16);
    }
}
static void district(int r){
    int d=(r-16)/31,n=(r-16)%31,shot=(n+11*d)%31;
    int side=((n+d)&1)?1:-1,x=160-29*side,u=160+63*side;
    int y=146+((n*7+3*d)%19)-9,v=147+((n*17+3*d)%23)-11;
    switch(d){
    case 0:cargo(x,y,n);break;
    case 1:press(x,y,n);break;
    case 2:scales(x,y,n);break;
    case 3:listening_tubes(x,y,n);break;
    case 4:tree(x,y,n,0);break;
    case 5:coal(x,y,n);break;
    case 6:mirrors(x,y,n);break;
    case 7:signal_box(x,y,n);break;
    case 8:stall(x,y,n);break;
    case 9:firebox(x,y,n,0);break;
    case 10:garden(x,y,n);break;
    case 11:sheets(x,y,n);break;
    case 12:tree(x,y,n,1);break;
    case 13:firebox(x,y,n,1);break;
    case 14:belfry(x,y,n);break;
    case 15:rooftops(x,y,n);break;
    }
    if(n==0)post(u,v,d);
    else if(n==23)wharf(u,v);
    else if(n==1||n==16){
        bench(u-24,v-24,48,48,37);
        if(d==7)seat(u,v+34,0,1);
        else if(d==9||d==15)cup(u,v,37);
        else if(d==3){D(u,v,38,Z,20,0);D(u,v,39,Z,7,16);}
        else tokens(u,v,37,d);
    }else worksite(u,v,shot,d);
    /* The clean square of stone is still there after the plate is taken. */
    if(n==5||n==21||n==30){
        B(x-20,195,1,x+20,218,7,4);
        if(readout(2,0)&HOME){
            int a=d*3+(n==5?0:n==21?1:2);
            T(x+29,202,0,Z,49,7,9);
            T(x+29,202,46,Z,6,9,12);
            D(x+29,202,53,Z,6,1);
            if(!readout(41,a)){
                B(x+22,200,51,x+36,204,73,16);
                D(x+29,199,65,Y,3,1);D(x+29,205,65,Y,3,1);
            }
        }
        if(!(readout(31,r)&FOUND)){
            B(x-17,197,7,x+17,216,10,16);
            for(int j=0;j<4;j++)D(x-13+26*(j&1),201+11*(j/2),11,Z,2,0);
            for(int j=0;j<3;j++)L(x-7,202+j*4,11,x+7,202+j*4,11,1,1);
        }
    }
}
