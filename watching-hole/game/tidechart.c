/* The Night Ferry. A harbour pilot's plate, engraved afresh from the turn
 * on display. No extra cache of channel rules or dependence on live play. */
#include "game.h"
#include "draw.h"
#include "font.h"
typedef uint8_t *Paper;
enum { B=KAS_INK, W=KAS_PAPER, Grey=KAS_PAT(KAS_PAT_GREY,34),
       Shade=KAS_PAT(KAS_PAT_GREY,47), Glint=KAS_PAT(KAS_PAT_GREY,19) };
#define line(...) kas_line(f,__VA_ARGS__)
#define bar(...) kas_hspan(f,__VA_ARGS__)
#define box(...) kas_rect_fill(f,__VA_ARGS__)
#define rim(...) kas_rect(f,__VA_ARGS__)
#define dot(...) kas_disc(f,__VA_ARGS__)
#define pen(...) kas_line_thick(f,__VA_ARGS__)
#define arc(...) kas_arc(f,__VA_ARGS__)
#define disc(...) kas_ellipse_fill(f,__VA_ARGS__)
#define loop(...) kas_ellipse(f,__VA_ARGS__)
#define ring(...) kas_circle(f,__VA_ARGS__)

static const char *const ports[]={
    "NIGHT FERRY","CHALK QUAY","STEAM COURT","SILT EXCHANGE","WHISPER VAULT",
    "SALT ORCHARD","CARBON STACKS","MIRROR WARD","TERMINAL NINE",
    "BRASS MARKET","PORCELAIN KILNS","WEIR GARDENS","PAPER MILLS",
    "ORCHARD OF KEYS","GLASSWORKS","BELL FOUNDRY","COPPER ROOFS"
};
static int pick(int seed,int n,int count){
    return (int)(kas_hash2(seed,n)%(unsigned)count);
}
static void caption(Paper f,int x,int y,const char *s,int k,int col){
    x-=kas_text_width(s,-1,k)/2;
    y-=4*k;
    if(k==2){x&=~1;y&=~1;}
    kas_text(f,x,y,s,-1,k,col,KAS_TEXT_PLAIN,0);
}
static void number(Paper f,int x,int y,int n,int k,int col){
    char d[3]={(char)('0'+n/10),(char)('0'+n%10),0};
    caption(f,x,y,d,k,col);
}
static void shape(Paper f,int x,int y,int a,int b,int c,int d,int u,int v,int m){
    const kas_pt p[]={{x,y},{a,b},{c,d},{u,v}};
    kas_poly_fill(f,p,4,m);
}
static void label(Paper f,int x,int y,int w,int h,int c){
    box(x-w+5,y-h,x+w-5,y+h,c);
    for(int k=0;k<5;k++){
        bar(x-w+k,x+w-k,y-h+5-k,c);bar(x-w+k,x+w-k,y+h-5+k,c);
    }
    box(x-w,y-h+5,x+w,y+h-5,c);
}
static void check(Paper f,int x,int y,int c){
    pen(x-6,y,x-1,y+5,3,c);pen(x-1,y+5,x+7,y-6,3,c);
}
static void spark(Paper f,int x,int y,int s){
    line(x,y-s,x,y+s,W);bar(x-s+1,x+s-1,y,W);
    if(s>3)dot(x,y,1,W);
}
static void rivet(Paper f,int x,int y){
    dot(x,y,5,B);dot(x,y,4,W);dot(x+1,y+1,3,B);line(x-2,y+2,x+2,y-2,W);
}

/* The same screw steamer is stamped at its actual mooring and engraved
 * at double size in the masthead. Waterline at y, bow to starboard. */
static void boat(Paper f,int x,int y,int k,int hull,int trim){
    shape(f,x-38*k,y-13*k,x+39*k,y-13*k,x+29*k,y,x-31*k,y,hull);
    shape(f,x+16*k,y-13*k,x+39*k,y-17*k,x+39*k,y-13*k,x+16*k,y-10*k,hull);
    pen(x-29*k,y-2*k,x+27*k,y-2*k,k,trim);
    for(int i=-4;i<5;i++)dot(x+i*7*k,y-9*k,k,trim);
    box(x-24*k,y-22*k,x+20*k,y-14*k,hull);
    box(x-27*k,y-23*k,x+22*k,y-21*k,hull);
    for(int i=-4;i<=3;i++)box(x+i*5*k,y-20*k,x+(i*5+2)*k,y-16*k,trim);
    box(x-15*k,y-35*k,x-7*k,y-23*k,hull);
    box(x-17*k,y-36*k,x-5*k,y-34*k,hull);
    box(x-15*k,y-31*k,x-7*k,y-29*k,trim);
    box(x+2*k,y-31*k,x+14*k,y-22*k,hull);
    for(int i=0;i<2;i++)box(x+(4+5*i)*k,y-29*k,x+(6+5*i)*k,y-25*k,trim);
    box(x,y-32*k,x+16*k,y-31*k,hull);
    pen(x+21*k,y-39*k,x+21*k,y-14*k,k+1,hull);
    line(x+21*k,y-36*k,x+35*k,y-16*k,hull);
    line(x+21*k,y-36*k,x+6*k,y-31*k,hull);
    shape(f,x+21*k,y-39*k,x+10*k,y-37*k,x+12*k,y-34*k,x+21*k,y-35*k,hull);
    for(int i=0;i<6;i++){
        int cx=x-(11+4*i)*k,cy=y-(39+i)*k+(k==2?5:0);
        dot(cx,cy,k*(2+i%2),hull);
        if(k==2)dot(cx,cy-1,k,Grey);
    }
}
static void balance(Paper f,int x,int y){
    pen(x,y,x,y-36,4,W);
    for(int i=0;i<4;i++)box(x-10+2*i,y-2*i-2,x+10-2*i,y-2*i-1,(i&1)?B:W);
    for(int i=-1;i<=1;i+=2){
        int a=x+i*21,b=y-33+i*4;
        pen(x,y-33,a,b,3,W);dot(a,b,3,W);
        line(a,b,a-10,b+17,W);line(a,b,a+10,b+17,W);line(a,b,a,b+16,W);
        disc(a,b+17,10,6,W);box(a-10,b+11,a+10,b+15,B);bar(a-11,a+11,b+15,W);
    }
    dot(x,y-33,5,W);dot(x,y-33,3,B);dot(x,y-33,1,W);
}
static void tower(Paper f,int x,int y,int h,int w){
    box(x-w,y-h,x+w,y,W);box(x-w+2,y-h+2,x+w-2,y,B);
    box(x-w+3,y-h+2,x-1,y,Grey);
    box(x-w-2,y-h-2,x+w+2,y-h,W);
    for(int i=4;i<h;i+=5)line(x-w+2,y-i,x-1,y-i-2,W);
    bar(x-w-2,x+w+2,y,W);
}
static void tree(Paper f,int x,int y,int keys){
    pen(x,y-25,x-1,y,5,W);line(x-1,y,x+1,y-25,B);
    for(int i=-1;i<=1;i++){
        int u=x+i*22,v=y-32+i*i*6;
        pen(x,y-13,u,v,3,W);
        for(int j=-1;j<=1;j+=2)pen(u-i*6,v+4,u+j*7,v-5,2,W);
        if(keys){
            int a=u+i*4,b=v-3;
            line(a,b,a,b+6,W);
            arc(a,b+8,5,0,128,2,W);box(a-6,b+8,a+6,b+18,W);
            dot(a,b+12,2,B);box(a-1,b+13,a+1,b+16,B);
        }else{
            for(int j=0;j<8;j++){
                int a=u+pick(j,i,15)-7,b=v+pick(i,j,11)-6;
                dot(a,b,7,W);dot(a,b+1,6,Shade);
            }
            for(int j=0;j<3;j++)dot(u+j*6-6,v+5-(j&1)*5,3,W);
        }
    }
}
static void whistle(Paper f,int x,int y){
    box(x-25,y-5,x+25,y,W);box(x-20,y-8,x+20,y-7,Grey);
    pen(x-8,y-9,x-8,y-23,4,W);
    arc(x-23,y-18,8,0,256,3,W);
    pen(x-23,y-25,x-6,y-25,6,W);
    pen(x-23,y-25,x-6,y-25,2,B);
    shape(f,x-8,y-28,x+17,y-41,x+17,y-7,x-8,y-22,W);
    for(int j=0;j<3;j++)line(x-5,y-24+j,x+16,y-24+j*4,B);
    disc(x+18,y-24,10,19,W);disc(x+18,y-24,7,16,B);
    disc(x+16,y-24,4,11,Shade);
    for(int i=-1;i<=1;i++)pen(x+31,y-24+i*7,x+37,y-24+i*10,2,W);
}
static void station(Paper f,int x,int y){
    for(int i=-1;i<=1;i+=2){
        int a=x+i*22;
        tower(f,a,y,28,8);
        for(int j=0;j<4;j++)box(a-5,y-6*j-6,a+5,y-6*j-4,B);
        for(int j=0;j<3;j++)box(a-5+j*4,y-26,a-4+j*4,y-1,W);
    }
    box(x-16,y-27,x+16,y,W);box(x-13,y-25,x+13,y,B);
    arc(x,y-27,15,0,128,3,W);dot(x,y-27,14,B);
    dot(x,y-28,11,W);pen(x,y-28,x+6,y-33,2,B);pen(x,y-28,x-6,y-31,2,B);
    for(int i=-1;i<=1;i++)box(x+8*i-2,y-13,x+8*i+2,y,W);
}
static void mill(Paper f,int x,int y){
    for(int i=0;i<12;i++){
        int u=kas_icos(i*256/12),v=kas_isin(i*256/12);
        pen(x,y-21,x+18*u/1024,y-21+18*v/1024,2,W);
        dot(x+21*u/1024,y-21+21*v/1024,3,W);
    }
    arc(x,y-21,18,0,256,3,W);
    dot(x,y-21,6,W);dot(x,y-21,3,B);
    for(int i=-1;i<=1;i+=2)pen(x,y-19,x+i*14,y,3,W);
}
/* Silhouettes measured from a shared quay line. */
static void port(Paper f,int x,int y,int id){
    switch(id){
    case 1: /* crane */
        tower(f,x-16,y,26,8);
        for(int i=0;i<3;i++)box(x-21,y-8*i-6,x-11,y-8*i-4,B);
        pen(x-29,y-26,x+24,y-32,3,W);pen(x-13,y-26,x-13,y-41,3,W);
        line(x-28,y-26,x-13,y-41,W);line(x-13,y-41,x+24,y-32,W);
        pen(x+21,y-32,x+21,y-15,2,W);
        arc(x+16,y-10,7,132,350,3,W);
        box(x-27,y-5,x-5,y,W);
        break;
    case 2: /* steam */
        tower(f,x-21,y,32,5);tower(f,x-6,y,24,4);
        for(int i=0;i<7;i++)dot(x-21+i*5,y-39-(i&1)*2,2+i%3,Grey);
        dot(x+10,y-18,20,W);dot(x+10,y-18,17,B);dot(x+10,y-18,14,W);
        for(int i=0;i<9;i++){
            int a=i*24-32;
            dot(x+10+kas_icos(a)*12/1024,y-18-kas_isin(a)*12/1024,1,B);
        }
        pen(x+10,y-18,x+17,y-25,2,B);dot(x+10,y-18,3,B);break;
    case 3:balance(f,x,y);break;
    case 4:whistle(f,x,y);break;
    case 5:tree(f,x,y,0);break;
    case 6: /* coal */
        for(int i=0;i<3;i++){
            int u=x+i*20-21;
            tower(f,u,y,39-i*7,6);
            box(u-6,y-35+i*7,u+6,y-33+i*7,B);
            box(u-6,y-31+i*7,u+6,y-28+i*7,W);
        }
        pen(x-32,y-2,x+31,y-23,7,B);pen(x-32,y-2,x+31,y-23,3,W);
        for(int i=0;i<12;i++)line(x+i*5-29,y-6-i*5/3,x+i*5-29,y-i*5/3,W);
        break;
    case 7: /* mirrors */
        for(int i=-1;i<=1;i++){
            int a=x+20*i,b=y-21+6*i*i;
            if(i<1)pen(a,b,a+20,y-18,2,W);
            disc(a,b,12,18,B);loop(a,b,11,17,W);loop(a,b,9,15,W);
            pen(a-6,b+3,a+3,b-10,2,W);line(a-5,b+9,a+6,b-6,W);
            pen(a-9,y,a+9,y,2,W);
        }
        spark(f,x,y-40,4);break;
    case 8:station(f,x,y);break;
    case 9: /* awning */
        box(x-25,y-26,x+25,y,W);box(x-22,y-23,x+22,y,B);
        box(x-30,y-10,x+30,y-6,W);box(x-20,y-5,x+20,y,Grey);
        for(int i=0;i<7;i++){
            int u=x+i*9-27,v=x+i*6-18,col=i%2?Grey:W;
            dot(u,y-24,4,col);
            shape(f,u-4,y-24,v-3,y-39,v+3,y-39,u+4,y-24,col);
        }
        for(int i=0;i<6;i++)dot(x-17+7*i,y-12,3,W);
        bar(x-24,x+24,y-40,W);break;
    case 10: /* bottle kilns */
        for(int i=0;i<3;i++){
            int u=x+((i==0)?-20:(i==1?20:0)),h=i<2?29:43;
            disc(u,y-9,13,13,B);
            disc(u,y-9,11,11,W);shape(f,u-11,y-10,u-4,y-h,u+5,y-h,u+12,y-10,W);
            box(u-6,y-h,u+6,y-h+2,W);
            for(int j=0;j<h-14;j+=4)bar(u-3-j/4,u+3+j/4,y-h+4+j,B);
            dot(u,y-6,6,B);box(u-6,y-6,u+6,y+1,B);pen(u-2,y,u,y-6,2,W);
        }break;
    case 11: /* weir */
        for(int i=-1;i<=1;i+=2)tower(f,x+i*26,y,36,6);
        pen(x-25,y-32,x+25,y-32,3,W);arc(x,y-17,19,0,128,3,W);
        for(int i=-17;i<=17;i+=3){
            int h=pick(i,21,14);
            line(x+i,y-22+h/3,x+i,y-5-(i&1)*2,W);
            dot(x+i,y-2-h/3,2,W);dot(x+i,y,2,Grey);
        }
        pen(x-18,y-24,x+18,y-24,2,W);
        for(int i=0;i<10;i++)dot(x+pick(i,1,32)-16,y-38+pick(i,2,9),2+i%3,Grey);
        break;
    case 12:mill(f,x,y);break;
    case 13:tree(f,x,y,1);break;
    case 14: /* glass */
        for(int i=2;i>=0;i--){
            int u=x+(i==2?-14:i==1?18:4),v=y-(i==2?24:i==1?12:16),r=i==2?16:i==1?9:14;
            dot(u,v,r+1,W);dot(u,v,r-1,B);
            arc(u,v,r-4,80,134,2,W);arc(u,v,r-3,196,220,1,W);
            dot(u+1,v-r+5,1,W);
        }
        spark(f,x+19,y-36,6);spark(f,x+26,y-28,3);break;
    case 15: /* hanging bell */
        pen(x-22,y-39,x+22,y-39,3,W);ring(x,y-35,6,W);
        dot(x,y-6,6,W);dot(x,y-22,14,W);
        shape(f,x-14,y-23,x+14,y-23,x+18,y-7,x-18,y-7,W);
        for(int i=-1;i<=1;i+=2){
            line(x+10*i,y-26,x+i*13,y-8,B);pen(x+i*22,y-16,x+i*29,y-18,2,W);
            pen(x+i*23,y-10,x+i*29,y-7,2,W);
        }
        shape(f,x-9,y-27,x+1,y-30,x-1,y-13,x-11,y-13,Shade);
        bar(x-16,x+16,y-12,B);bar(x-17,x+17,y-10,B);pen(x-21,y-7,x+21,y-7,3,W);
        break;
    case 16: /* onion domes */
        for(int i=0;i<3;i++){
            int u=x+(i==0?-20:i==1?20:0),h=i<2?13:23;
            box(u-9,y-h,u+9,y,W);
            for(int j=-1;j<=1;j++)box(u+5*j-1,y-h+3,u+5*j+1,y-1,B);
            line(u,y-h-22,u,y-h,W);
            disc(u,y-h-5,11,8,W);
            shape(f,u-10,y-h-9,u,y-h-19,u+10,y-h-9,u,y-h-6,W);
            for(int j=-1;j<=1;j+=2)arc(u-j*4,y-h-6,9,j<0?88:0,j<0?144:43,1,B);
            bar(u-11,u+11,y-h,B);
        }break;
    }
}

static void channel(Paper f,int x,int y,int a,int b,int open){
    pen(x,y,a,b,19,B);
    if(open<0)return;
    if(open)pen(x,y,a,b,5,W);
    else{
        int dx=a-x,dy=b-y,n=(dx+dy)/11;
        for(int i=0;i<=n;i++)dot(x+dx*i/n,y+dy*i/n,3,W);
    }
}
static int xx(int p){return 68+122*((p-1)%4);}
static int yy(int p){return 64+116*((p-1)/4);}
static void landing(Paper f,int n,int here,int seen,int heard){
    int x=xx(n),y=yy(n);
    /* Keep the track outside a signal's mark. A white hull goes dark
     * against the white enamel of the current stop. */
    dot(x,y-2,39,B);
    if(here){
        label(f,x,y-3,46,47,B);label(f,x,y-3,44,45,W);
        label(f,x,y-3,42,43,B);label(f,x,y-3,39,40,W);
        boat(f,x,y+8,1,B,W);
    }else{
        port(f,x,y+4,n);
        bar(x-31,x+31,y+6,W);
        for(int j=0;j<16;j++){
            int a=pick(n,j,61)-30,b=pick(j,n*3,4)+7;
            bar(x+a,x+a+3,y+b,W);
        }
    }
    int tag=n==4?1:n==11?2:n==15?4:0;
    label(f,x,y+26,33,17,here?W:B);
    label(f,x,y+26,30,15,W);
    if(!(tag||n==8)||here)label(f,x,y+26,28,13,B);
    int col=(tag||n==8)&&!here?B:W;
    number(f,x-(!tag?0:8),y+26,n,3,col);
    if(tag){
        if(heard&tag)check(f,x+17,y+26,col);
        else{ring(x+17,y+26,5,col);ring(x+17,y+26,6,col);}
    }
    if(seen&&!here){
        dot(x+36,y+26,10,B);check(f,x+36,y+26,W);
    }
}
static void pilots_chart(Paper f,int here,int seen,int heard,int tide){
    for(int j=0;j<920;j++){
        int x=12+pick(223,j,464),y=12+pick(84,j,456);
        int count=pick(29,j,15);
        if(count<2){
            for(int i=0;i<2;i++)arc(x+i*8,y,5,161,223,1,W);
        }else if(count<5)bar(x,x+1+pick(17,j,10),y,W);
        else kas_px(f,x,y,W);
    }
    for(int i=0;i<12;i++){
        int x=44+pick(i,328,386),y=25+pick(i,204,439);
        for(int j=0;j<7;j++){
            int u=x+pick(i+1,j,28)-14,v=y+j*2;
            bar(u-8,u+pick(18,j,11),v,tide?Grey:Shade);
        }
    }
    for(int p=1;p<=16;p++){
        int x=xx(p),y=yy(p);
        if(p%4)channel(f,x,y,xx(p+1),y,readout(77,101*p+1));
        if(p<=12)channel(f,x,y,x,yy(p+4),readout(77,101*p+4));
    }
    for(int p=1;p<=16;p++)landing(f,p,here==p,seen&(1<<(p-1)),heard);
}

/* Pilot's table. A crescent, bridge lights and the launch sit above
 * the water level marked by the broad name board. */
static void masthead(Paper f,int here,int tide){
    for(int i=0;i<145;i++){
        int x=517+pick(i,448,263),y=49+pick(i,457,71);
        if(i%15==0)spark(f,x,y,3);else kas_px(f,x,y,W);
    }
    dot(725,74,25,W);dot(716,66,24,B);
    for(int i=0;i<8;i++){
        int x=526+32*i;
        int h=pick(i,439,19)+7;
        box(x,126-h,x+31,131,Shade);
        for(int j=0;j<6;j++){
            int u=x+5*j;
            for(int k=0;k<h/6;k++)if(pick(x+j,k,3)==0)box(u,125-6*k,u+1,126-6*k,W);
        }
        bar(x,x+31,125-h,Grey);
    }
    for(int i=0;i<2;i++){
        int x=i==0?531:769;
        int y=i==0?116:125;
        shape(f,x-8,y,x-4,y-36,x+5,y-36,x+9,y,W);
        for(int j=0;j<3;j++)box(x-5-j,y-32+j*11,x+5+j,y-29+j*11,B);
        box(x-8,y-41,x+8,y-37,W);
        bar(x-5,x+5,y-44,W);line(x,y-44,x,y-48,W);
    }
    box(514,128,786,155,B);
    boat(f,652,134,2,W,B);
    for(int i=0;i<128;i++){
        int x=518+pick(i,290,259),y=136+pick(i,531,17);
        int w=pick(i,283,10);
        bar(x,x+w,y,tide?Glint:Grey);
    }
    bar(517,786,134,W);
    caption(f,650,26,"NIGHT FERRY",3,W);
    for(int k=-1;k<=1;k+=2){
        bar(650+k*108,650+k*128,26,W);spark(f,650+k*118,26,6);
    }
    label(f,650,174,136,18,W);
    number(f,544,174,here,3,B);box(566,160,567,188,B);
    caption(f,676,174,ports[here],2,B);
}
static void keymark(Paper f,int x,int y,int id,int set){
    number(f,x,y,id,2,W);
    box(x+20,y-8,x+37,y+9,W);box(x+22,y-6,x+35,y+7,B);
    if(set)check(f,x+29,y,W);
}
static void tides(Paper f,int stage,int high,int mins,int heard){
    for(int j=0;j<3;j++)for(int i=0;i<6;i++)
        arc(528+8*i,high?219+5*j:229+5*j,5,161,223,2,W);
    int y=high?218:211,sg=high?-1:1;
    pen(548,y,548,y+sg*14,3,W);
    for(int k=-1;k<=1;k+=2)pen(548,y+sg*14,548+k*6,y+sg*8,3,W);
    caption(f,676,216,high?"HIGH TIDE":"LOW TIDE",3,W);
    char next[]="TURNS IN 00 MIN";
    next[9]=(char)('0'+mins/10);next[10]=(char)('0'+mins%10);
    caption(f,676,244,next,2,W);
    bar(519,780,265,W);bar(519,780,268,W);
    caption(f,649,289,"SIGNALS",2,W);
    caption(f,609,320,"HORN",2,W);caption(f,753,320,"WEIR",2,W);
    caption(f,609,347,"BELL",2,W);caption(f,753,347,"PIER",2,W);
    keymark(f,537,320,4,heard&1);keymark(f,674,320,11,heard&2);
    keymark(f,537,347,15,heard&4);keymark(f,674,347,8,stage>=7);
    bar(519,780,370,W);bar(519,780,373,W);
    channel(f,526,399,569,399,1);caption(f,604,398,"OPEN",2,W);
    channel(f,650,399,694,399,0);caption(f,741,398,"CLOSED",2,W);
    check(f,541,438,W);caption(f,605,438,"VISITED",2,W);
    label(f,674,438,19,13,W);
    shape(f,659,439,689,439,684,446,663,446,B);
    box(665,434,682,439,B);box(668,429,673,434,B);
    for(int i=0;i<4;i++)box(666+i*4,435,667+i*4,437,W);
    caption(f,735,438,"FERRY",2,W);
}
static void border(Paper f,int left,int right){
    rim(left,4,right,475,W);
    rim(left+4,8,right-4,471,W);
    for(int y=4;y<475;y+=16){
        line(left,y,left+4,y+4,W);line(right,y,right-4,y+4,W);
    }
    for(int x=left;x<right-5;x+=16){
        line(x,4,x+4,8,W);line(x,475,x+4,471,W);
    }
    for(int i=0;i<4;i++)rivet(f,(i&1)?left+4:right-4,(i&2)?8:471);
}
void draw_tidechart(uint8_t *fb){
    Paper f=fb;
    int stage=readout(67,0),here=readout(68,0),seen=readout(69,0);
    int high=readout(70,0),heard=readout(71,0),mins=readout(76,0);
    if(here<0||here>16)here=0;
    kas_clear(f,B);
    pilots_chart(f,here,seen,heard,high);
    masthead(f,here,high);
    tides(f,stage,high,mins,heard);
    border(f,4,496);border(f,504,795);
}
