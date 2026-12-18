/* Four cuts through the same room. All dimensions are world coordinates,
 * measured in units of roughly two centimetres. Projection, engraving,
 * occlusion, reflections and shadow transfer use only integer arithmetic.
 * Packed depth has 11 bits of distance and 5 bits of paper coverage.
 * Like the main screen this is scratch, never part of a stored turn. */
#include "section.h"
#include "draw.h"
#include "font.h"
#include "game.h"

enum { WIDTH=800, HEIGHT=480, SX=400, SY=169, BASE=160 };
typedef struct { int x,y,z; } Point;
static uint16_t depth[HEIGHT][WIDTH];
static int sprite_plane;
/* For the assembly of a scene the empty framebuffer doubles as a matte.
 * An exposed figure clears its own bits. Props painted afterwards can
 * cover those bits if and only if they win the same depth test. */
static uint8_t *matte;
static int pen;
static void mark_pen(int x,int y){
    if(!pen)return;
    unsigned bit=128u>>(x&7);
    uint8_t *dst=matte+100*y+(x>>3);
    if(pen>0)*dst&=(uint8_t)~bit;
    else *dst|=(uint8_t)bit;
}
/* The cached readings belong to this render only. Room, clock, visitors and
 * lens all come from the current() cursor, including while rewinding. */
typedef struct {
    int active,minute,sky,wet,sun,drive,moths,salt,basin,drain,tree;
    int guest,cups,act,hour,beamx,beamy,rain,wick,pollen,fruit,picked,notes;
} SectionLight;
static SectionLight day;
static int survey_wall,survey_mm,lit_stand,room_lux;
static void time_of_day(int r){
    day.active=readout(120,0)==1;
    if(!day.active)return;
    day.minute=readout(3,0)%1440;day.hour=day.minute/60;
    day.sky=readout(121,0);day.wet=readout(122,r);
    day.sun=readout(123,r);day.drive=readout(124,r);
    day.moths=readout(125,r);day.salt=readout(126,r);
    day.basin=readout(127,r);day.drain=readout(128,r);
    day.tree=readout(129,r);day.rain=readout(130,r);day.fruit=readout(133,r);
    day.wick=readout(135,r);day.pollen=readout(136,r);day.picked=readout(137,r);
    day.notes=readout(139,r);day.guest=readout(152,r);day.cups=readout(153,r);
    day.act=readout(170,r);
    day.beamx=day.sun==1?8:day.sun==3?-7:day.sun==0?4:4-(day.hour-9);
    day.beamy=day.sun==1?-3:day.sun==2?4:day.sun==3?2:6;
}
static int angle,seed,illum,water,fog,travel,mark,age,shade,lamp,tracks;
static int lo(int a,int b){return a<b?a:b;}
static int hi(int a,int b){return a>b?a:b;}
static int cap(int s){return hi(0,lo(s,16));}
static int pos(int k){return k<0?-k:k;}
static int roll(int st,int n){return kas_hash2(seed,st)%(unsigned)n;}
static int sine(int a,int r){return (kas_isin(a)*r+16384*1024+512)/1024-16384;}
static int cosine(int a,int r){return sine(a+64,r);}
static Point pr(int x,int y,int z)
{
    /* camera NE, SE, SW, NW. East is +x, north is -y. */
    int u=angle==0?320-y:angle==1?x:angle==2?y:320-x;
    int v=angle==0?x:angle==1?y:angle==2?320-x:320-y;
    Point p={SX+((u-v)*9+3604)/8-450,SY+((u+v)*7+16008)/16-1000-z,
             (u+v)*2+z+BASE};
    return p;
}
static void put(int x,int y,int d,int s)
{
    if((unsigned)x>=WIDTH||(unsigned)y>=HEIGHT||d<1)return;
    if(sprite_plane)d=sprite_plane-y;
    uint16_t *p=&depth[y][x];
    if((*p>>5)<=d){*p=(uint16_t)((lo(d,2047)<<5)|cap(s));mark_pen(x,y);}
}
static void pencil(Point a,Point b,int width,int val)
{
    int dx=b.x-a.x,dy=b.y-a.y,dz=b.z-a.z;
    int count=hi(hi(pos(dx),pos(dy)),1);
    int x=a.x*256+128,y=a.y*256+128,z=a.z*256+128;
    int sx=dx*256/count,sy=dy*256/count,sz=dz*256/count;
    /* Sub-pixel bias keeps engraving on its own face. */
    for(int i=0;i<=count;i++,x+=sx,y+=sy,z+=sz){
        int u=x/256,v=y/256,d=z/256;
        if(width<=1){put(u,v,d+2,val);continue;}
        int r=width/2;
        for(int j=-r;j<=r;j++)for(int k=-r;k<=r;k++){
            if(j*j+k*k<=r*r+r/2)put(u+j,v+k,d+2,val);
        }
    }
}
void sc_line(int x,int y,int z,int X,int Y,int Z,int width,int val)
{
    pencil(pr(x,y,z),pr(X,Y,Z),width,val);
}
static void facet(const Point p[],int count,int val)
{
    int y0=HEIGHT,y1=-1;
    for(int i=0;i<count;i++){
        y0=lo(y0,p[i].y);y1=hi(y1,p[i].y);
    }
    y0=hi(0,y0);y1=lo(HEIGHT-1,y1);val=cap(val);
    for(int y=y0;y<=y1;y++){
        int x0=4096,x1=-4096,z0=0,z1=0;
        for(int i=0,j=count-1;i<count;j=i++){
            Point a=p[j],b=p[i];
            if(y<lo(a.y,b.y)||y>hi(a.y,b.y)||b.y==a.y)continue;
            int k=(y-a.y)*4096/(b.y-a.y);
            int x=a.x+((b.x-a.x)*k+4096000+2048)/4096-1000;
            int z=a.z+(b.z-a.z)*k/4096;
            if(x<x0){x0=x;z0=z;}
            if(x>x1){x1=x;z1=z;}
        }
        if(x0>x1||x0>=WIDTH||x1<0)continue;
        int dz=x1==x0?0:(z1-z0)*1024/(x1-x0),z=z0*1024+512;
        if(x0<0){z-=x0*dz;x0=0;}
        x1=lo(WIDTH-1,x1);
        for(int x=x0;x<=x1;x++,z+=dz){
            int d=sprite_plane?sprite_plane-y:z/1024;
            if(d>0&&(depth[y][x]>>5)<=d){
                depth[y][x]=(uint16_t)((lo(2047,d)<<5)|val);
                mark_pen(x,y);
            }
        }
    }
}
void sc_quad(int x,int y,int z,int X,int Y,int Z,
             int a,int b,int c,int A,int B,int C,int val)
{
    const Point p[]={pr(x,y,z),pr(X,Y,Z),pr(a,b,c),pr(A,B,C)};
    facet(p,4,val);
}
void sc_box(int x,int y,int z,int X,int Y,int Z,int val)
{
    int a=angle<=1?hi(x,X):lo(x,X),b=angle==1||angle==2?hi(y,Y):lo(y,Y);
    int c=hi(z,Z),h=lo(z,Z),A=x+X-a,B=y+Y-b;
    sc_quad(a,b,h,a,b,c,A,b,c,A,b,h,val-(b>B?4:1));
    sc_quad(a,b,h,a,b,c,a,B,c,a,B,h,val-(a>A?6:3));
    sc_quad(a,b,c,a,B,c,A,B,c,A,b,c,val>0?val+3:0);
    if(pos(x-X)+pos(y-Y)+pos(z-Z)<12)return;
    int ink=val>11?1:0;
    sc_line(a,b,c,a,B,c,1,ink);
    sc_line(a,b,c,A,b,c,1,ink);
    sc_line(a,b,c,a,b,h,1,ink);
    sc_line(A,B,c,A,b,c,1,val>13?4:15);
    sc_line(A,B,c,a,B,c,1,val>13?3:14);
    sc_line(A,b,c,A,b,h,1,val>13?1:13);
    sc_line(a,B,c,a,B,h,1,val>13?1:10);
}
static Point edge(int x,int y,int z,int axis,int r,int t)
{
    int a=cosine(t,r),b=sine(t,r);
    return pr(x+(axis?a:0),y+(axis==0?a:axis==2?b:0),z+(axis==2?0:b));
}
void sc_ring(int x,int y,int z,int axis,int r,int width,int val)
{
    int step=r>19?4:r>5?8:16;
    Point a=edge(x,y,z,axis,r,0);
    for(int t=step;t<=256;t+=step){
        Point b=edge(x,y,z,axis,r,t);
        pencil(a,b,width,val);a=b;
    }
}
void sc_disk(int x,int y,int z,int axis,int r,int val)
{
    int step=r>20?8:16,n=0;
    Point p[32];
    for(int t=0;t<256;t+=step)p[n++]=edge(x,y,z,axis,r,t);
    facet(p,n,val);
}
void sc_tube(int x,int y,int z,int axis,int length,int r,int val)
{
    int X=x+(axis==0?length:0),Y=y+(axis==1?length:0),Z=z+(axis==2?length:0);
    int step=r>14?8:r>4?16:32;
    Point a=edge(x,y,z,axis,r,0),b=edge(X,Y,Z,axis,r,0);
    for(int t=step;t<=256;t+=step){
        Point c=edge(x,y,z,axis,r,t),d=edge(X,Y,Z,axis,r,t);
        int q=t-step/2;
        int light=axis==2?-cosine(q,4)-sine(q,3):sine(q,6)-cosine(q,3);
        const Point p[]={a,b,d,c};
        facet(p,4,val==0?0:val+light+(light>=6?3:-1));
        a=c;b=d;
    }
    int other=pr(x,y,z).z<pr(X,Y,Z).z;
    int u=other?X:x,v=other?Y:y,w=other?Z:z;
    sc_disk(u,v,w,axis,r,val==0?0:val+(axis==2?4:-1));
    if(r>3){
        sc_ring(u,v,w,axis,r,1,0);
        if(r>6)sc_ring(u,v,w,axis,r-1,1,14);
    }
}

/* Four continuous elevations, numbered N E S W. t is distance along
 * the wall clockwise from its left corner, h its relief into the room. */
static int wx(int w,int t,int h){
    return w==0?t:w==1?320-h:w==2?320-t:h;
}
static int wy(int w,int t,int h){
    return w==0?h:w==1?t:w==2?320-h:320-t;
}
#define ON(t,h,z) wx(w,(t),(h)),wy(w,(t),(h)),(z)
#define beam(t,h,z,T,H,Z,v) sc_box(ON(t,h,z),ON(T,H,Z),v)
#define rib(t,h,z,T,H,Z,g,v) sc_line(ON(t,h,z),ON(T,H,Z),g,v)
#define rim(t,h,z,r,g,v) sc_ring(ON(t,h,z),1-((w)&1),r,g,v)
#define face(t,h,z,r,v) sc_disk(ON(t,h,z),1-((w)&1),r,v)
#define pole(t,h,z,l,r,v) sc_tube(ON(t,h,z),2,l,r,v)
static void arch(int w,int t,int h,int z,int r,int width,int value){
    for(int i=0;i<128;i+=8)
        rib(t+cosine(i,r),h,z+sine(i,r),t+cosine(i+8,r),h,z+sine(i+8,r),width,value);
}

/* Recessed glass. Either leaded panes and a skyline, a rose window or
 * shuttered louvres. The sights are keyed to the aperture, not the eye. */
static void window(int w,int t,int style,int n){
    int round=style==2 || (style==0&&roll(n,3)==1);
    int high=style==1?115:85;
    int foot=round?69:28;
    int inside=style==3?8:14;
    if(day.active){
        int sky=day.sun==0?1:day.sun==1?12:day.sun==2?16:7;
        inside=hi(1,sky-day.sky-(style==3?2:0));
    }
    if(round){
        face(t,3,74,42,0);
        rim(t,4,74,40,3,14);
        rim(t,4,74,37,1,16);
        face(t,5,74,35,inside);
        for(int a=0;a<256;a+=16){
            rib(t+cosine(a,13),7,74+sine(a,13),
                t+cosine(a,35),7,74+sine(a,35),2,0);
            face(t+cosine(a,40),7,74+sine(a,40),2,0);
            rim(t+cosine(a,40),8,74+sine(a,40),1,1,15);
        }
        if(style==2){
            for(int i=0;i<256;i+=32){
                int y=t+cosine(i,23),z=74+sine(i,23);
                rim(y,8,z,9,1,1);
                face(y,8,z,4,5);
            }
            rim(t,8,74,12,3,0);
            face(t,8,74,8,2);
            rim(t,9,74,5,1,14);
        }else{
            face(t,8,74,21,0);
            for(int i=0;i<5;i++)
                rib(t-16,9,61+6*i,t+16,9,61+6*i,3,7);
        }
        return;
    }
    beam(t-37,1,foot-4,t+37,3,high+3,0);
    beam(t-33,2,foot,t+33,5,high,inside+3);
    if(style!=1){
        face(t,4,high,36,1);
        face(t,5,high,32,inside);
        for(int i=0;i<=128;i+=16)
            rib(t,8,high,t+cosine(i,33),8,high+sine(i,33),2,0);
        arch(w,t,9,high,22,1,0);
        arch(w,t,10,high,37,4,0);
        arch(w,t,11,high,37,1,15);
        arch(w,t,10,high,34,1,0);
        beam(t-4,11,high+31,t+4,14,high+41,14);
    }else{
        beam(t-39,3,high,t+39,11,high+6,7);
        for(int i=-31;i<=31;i+=8)
            rib(t+i,8,foot,t+i,8,high,1,5);
    }
    if(style==3&&roll(n+2,3)==0){
        for(int i=31;i<=high;i+=6){
            rib(t-32,8,i,t+32,8,i,4,2);
            rib(t-32,9,i+1,t+32,9,i+1,1,14);
        }
    }else{
        /* Two receding rows of drowned tenements, aerials and lit rooms. */
        for(int k=0;k<2;k++){
            for(int i=-31;i<31;){
                int width=lo(31-i,6+roll(n+i+k*61,9));
                int h=foot+8+roll(n*2+i+k,20)+(k?0:17);
                rib(t+i,7+k,foot,t+i,7+k,h+roll(n+9+i,12),1,k?0:5);
                sc_quad(ON(t+i,7+k,foot),ON(t+i,7+k,h),
                        ON(t+i+width,7+k,h),ON(t+i+width,7+k,foot),k?0:6);
                for(int j=2;j<width-1;j+=4){
                    for(int z=foot+3;z<h-2;z+=6)
                        if(day.active?roll(n+z+22*(i+j)+day.hour,9)<(day.sun==0?7:day.sun==3?5:2):roll(n+z+22*(i+j),4))
                            rib(t+i+j,8+k,z,t+i+j,8+k,z+2,1,k?15:10);
                }
                i+=width;
            }
        }
        if(day.active)for(int i=0;i<day.sky*12;i++){
            int x=t-30+roll(n+i*113,57);
            int h=foot+((roll(n+i*13,87)+day.minute*(i%2+2))%(high-foot-9));
            rib(x,9,h,x+day.sky,9,h+3+roll(i+58,7),1,16);
        }
        for(int i=foot+5;i<high;i+=18)rib(t-33,10,i,t+33,10,i,1,0);
    }
    for(int i=-32;i<=32;i+=16)rib(t+i,10,foot,t+i,10,high,2,0);
    rib(t-34,10,high,t+34,10,high,3,0);
    for(int i=-36;i<=36;i+=72){
        rib(t+i,10,foot,t+i,10,high,4,0);
        rib(t+i,11,foot,t+i,11,high,1,15);
    }
    beam(t-39,2,foot-7,t+39,14,foot-2,11);
}

/* A lock gate, a rolling shutter, a glazed double door or timber boards. */
static void gate(int w,int t,int style,int n){
    int curved=style==2||style==3;
    int hinge=roll(n+25,2)?-1:1;
    int top=curved?83:110;
    beam(t-38,0,-1,t+38,3,top+2,0);
    if(curved){
        face(t,4,top,36,0);
        for(int j=-28;j<=28;j+=7)
            rib(t+j,6,top,t+j,6,top+(int)kas_isqrt(1024-j*j),1,14);
        for(int r=33;r<=40;r+=4)arch(w,t,8,top,r,2,r==33?12:1);
        for(int a=0;a<=128;a+=8)
            rib(t+cosine(a,35),10,top+sine(a,35),
                t+cosine(a,40),10,top+sine(a,40),2,15);
    }
    if(style==1){
        for(int i=6;i<top;i+=6){
            rib(t-32,4,i,t+32,4,i,4,4);
            rib(t-32,5,i+1,t+32,5,i+1,1,13);
        }
        beam(t-22,5,32,t+22,8,62,2);
        for(int i=-16;i<=16;i+=8)rib(t+i,9,36,t+i,9,58,2,15);
        for(int i=0;i<2;i++)rib(t-18,10,41+i*10,t+18,10,41+i*10,3,1);
        beam(t-12,5,10,t+12,10,16,11);
    }else if(style==0){
        beam(t-30,3,1,t+30,5,top-3,6);
        for(int j=-1;j<=1;j+=2){
            rib(t+j*26,7,7,t+j*26,7,top-12,3,0);
            rib(t+j*22,7,7,t+j*22,7,top-12,1,13);
            for(int k=12;k<102;k+=9)
                face(t+j*26,8,k,1,15);
        }
        for(int k=12;k<97;k+=42)
            beam(t-30,6,k,t+32,9,k+6,7);
        face(t,9,78,15,0);
        rim(t,10,78,14,2,15);
        for(int i=-9;i<=9;i+=5)
            rib(t+i,11,70,t+i,11,87,2,11);
        rim(t,14,37,15,5,0);
        rim(t,15,37,15,2,15);
        for(int a=0;a<256;a+=32)
            rib(t,16,37,t+cosine(a,14),16,37+sine(a,14),2,1);
        face(t,17,37,5,12);
        face(t,18,37,3,0);
    }else{
        for(int j=-28;j<30;j+=8)beam(t+j-4,3,3,t+j+3,5,top-1,5+roll(n+j,4));
        for(int j=-1;j<=1;j+=2){
            int u=t+j*16;
            beam(u-12,5,9,u+12,8,32,4);
            beam(u-9,8,12,u+9,9,29,1);
            beam(u-12,5,47,u+12,8,top-6,9);
            beam(u-10,8,50,u+10,9,top-8,1);
            for(int i=-7;i<=8;i+=6)rib(u+i,10,52,u+i,10,top-10,2,12);
            rib(u-11,11,63,u+11,11,63,2,1);
        }
        rib(t,9,2,t,9,top,4,0);
        rib(t+1,10,2,t+1,10,top,1,10);
        face(t+hinge*6,12,40,4,0);
        face(t+hinge*6,14,40,2,16);
    }
    for(int i=-1;i<=1;i+=2){
        int a=t+i*36;
        beam(a-4,2,1,a+4,11,top+2,7);
        for(int k=20;k<=top;k+=42)beam(a-5,10,k,a+5,13,k+8,9);
    }
    beam(t-42,2,top,t+42,14,top+6,9);
    beam(t-38,1,-2,t+38,19,4,13);
    beam(t-35,1,3,t+35,13,7,8);
    int z=curved?119:114;
    beam(t-16,6,z,t+16,13,z+11,2);
    for(int i=-11;i<=11;i+=4)rib(t+i,14,z+2,t+i,14,z+9,1,15);
}

static void niche(int w,int t,int style,int n){
    int family=(style+roll(n+23,3))%4;
    if(family==0){
        /* Insulated risers and valve stems. */
        for(int j=0;j<3;j++){
            int k=t-26+j*26,r=j==1?11:7;
            pole(k,13,0,142,r,6+j*2);
            for(int z=8+j*11;z<142;z+=47)pole(k,13,z,5,r+3,10);
        }
        face(t,26,73,19,0);face(t,27,73,16,16);
        for(int a=-20;a<=150;a+=17)
            rib(t+cosine(a,12),28,73+sine(a,12),
                t+cosine(a,15),28,73+sine(a,15),1,0);
        int hand=roll(n+39,126);
        if(day.active)hand=day.drive==0?123:day.drive==1?68-roll(n,11):day.drive==2?16+sine(day.minute*7+n,12):101;
        rib(t,29,73,t+cosine(hand,12),29,73+sine(hand,12),2,0);
        face(t,30,73,3,0);
    }else if(family==1){
        /* Hollow electrical case with switches, a braided cable, and vents. */
        beam(t-33,3,31,t+33,18,105,7);
        beam(t-30,18,36,t+30,19,102,3);
        for(int j=-25;j<=25;j+=25){
            int k=t+j;
            for(int z=103;z<131;z+=5)
                rib(k,9,z,k+3,9,z+6,3,0);
            beam(k-5,19,46,k+5,20,69,10);
            rib(k,21,48,k,21,66,2,0);
            beam(k-6,21,51+roll(k,10),k+6,25,60,9);
            face(k,23,86,6,15);
            int hot=day.active&&day.drive&&((j+25)/25<day.drive);
            face(k,24,86,4,hot?16:0);
            if(hot)rim(k,25,86,7,1,0);
        }
        for(int i=0;i<4;i++)
            rib(t-20,9,32,t-20+i*13,9,1,2,0);
    }else if(family==2){
        /* Wall lamp and pale torn notices on a dark backing. */
        beam(t-30,2,37,t+30,7,101,2);
        for(int i=0;i<5;i++){
            int x=t-27+roll(n+i,34),z=42+roll(n*2+i,38),a=8+i*2;
            beam(x,a,z,x+16,a+1,z+22,16);
            for(int k=0;k<5;k++)rib(x+3,a+2,z+5+3*k,x+7+roll(x+k,8),a+2,z+5+3*k,1,1);
        }
        beam(t-8,3,112,t+8,13,117,3);
        pole(t,16,99,16,7,illum?16:7);
        pole(t,16,111,5,12,8);
    }else{
        /* Apothecary shelves and books. */
        beam(t-36,2,6,t+36,6,114,0);
        for(int z=9;z<114;z+=26){
            beam(t-36,3,z,t+36,21,z+4,8);
            int j=-34;
            while(j<30){
                int k=t+j,h=9+roll(n+k+z,13),width=4+roll(n*j+z,5);
                if(roll(k-z,4)!=1){
                    beam(k,8,z+4,k+width-1,17,z+4+h,6+roll(k+z,8));
                    rib(k,18,z+h,k+width-1,18,z+h,1,0);
                }else{
                    pole(k+3,14,z+4,h-3,3,13);
                    pole(k+3,14,z+1+h,4,2,6);
                }
                j+=width+1;
            }
        }
        for(int j=-36;j<=36;j+=72)beam(t+j-3,3,2,t+j+2,21,120,8);
        beam(t-41,2,114,t+41,22,119,11);
    }
}

/* The same openings are used by the wall builder and the projector,
 * including the two walls hidden by the camera cut. */
enum { ALCOVE, GATEWAY, GLAZING };
static int bay_kind(int w,int i){
    int n=1000+500*w,pivot=roll(n+2,3);
    int door=survey_wall>=0?((survey_wall>>w)&1):((w&1)==roll(454,2));
    int sight=door?(pivot+1)%3:pivot;
    if(door&&i==pivot)return GATEWAY;
    if(i==sight||(!door&&i==(sight+1)%3&&roll(n+1,4)!=1))return GLAZING;
    return ALCOVE;
}
static void wall(int w,int style){
    int n=1000+500*w,grain=roll(n+1,4),stone=style==2||style==3;
    beam(-3,-7,-12,323,0,146,1);
    /* Aged ceramic, concrete, iron plate or timber with recessed joints. */
    int dx=stone?32:style==1?64:80,dz=style==2?16:style==3?64:32;
    for(int z=0;z<145;z+=dz){
        int start=style==2&&z%32?-16:0;
        for(int i=start;i<320;i+=dx){
            int a=hi(i,0),b=lo(320,i+dx),v=roll(n+17*i+z,4)+(stone?8:5);
            int Z=lo(145,z+dz);
            sc_quad(ON(a,1,z),ON(a,1,Z),ON(b,1,Z),ON(b,1,z),v);
            rib(a,2,z,b,2,z,1,0);
            rib(a,2,z,a,2,Z,1,1);
            rib(a,2,z+1,b,2,z+1,1,v+5);
            if(!stone)for(int j=1;j<6;j++)rib(a+3*j,2,z+3,a+3*j,2,z+5,1,1);
        }
    }
    for(int i=0;i<120+age*38;i++){
        int t=roll(n+i*3,320),z=roll(n+i*3+1,136),h=roll(n+i*3+2,10+8*age);
        rib(t,3,z,t,3,hi(2,z-h),1,i%7==2?14:stone?5:1);
    }
    for(int z=0;z<=23;z+=20)beam(1,0,z,319,7,z+5,6);
    for(int i=0;i<3;i++){
        int t=64+i*96,bay=bay_kind(w,i);
        if(bay==GATEWAY)gate(w,t,style,n+i*77);
        else if(bay==GLAZING)window(w,t,style,n+i*77);
        else niche(w,t,style,n+i*77);
    }
    for(int i=0;i<=3;i++){
        int t=16+96*i;
        if(stone){
            pole(t,7,9,124,7,10);
            for(int k=-4;k<6;k+=4)rib(t+k,14,16,t+k,14,127,1,5);
        }else{
            beam(t-6,3,2,t+6,14,138,5);
            beam(t-3,11,6,t+3,17,138,9);
            for(int z=21;z<130;z+=25)face(t,18,z,2,16);
        }
        for(int z=0;z<=1;z++){
            int a=z?128:1;
            beam(t-10,0,a,t+10,19,a+10,7);
            beam(t-12,1,a+5,t+12,21,a+8,11);
        }
    }
    beam(-2,0,135,322,12,145,7);
    beam(-5,-7,145,325,15,150,10);
    for(int i=4;i<=315;i+=8)rib(i,13,137,i,13,142,2,0);
    if(!stone){
        for(int i=0;i<2;i++)
            sc_tube(ON(6,18,125+7*i),w&1,(w<2?1:-1)*308,3,8);
    }
    /* Mineral efflorescence grows in layers from the roof joints. */
    if(day.active)for(int i=0;i<day.salt*2;i++){
        int root=18+roll(408+w*7+i,278);
        for(int j=-4;j<=4;j++){
            int height=2+roll(root+j,16)+day.salt*(4-pos(j));
            rib(root+j,19,136,root+j/2,19,136-height,1,2);
            rib(root+j,20,136,root+j/2,20,138-height,1,j%2?16:9);
        }
        if(day.rain&&day.wet){
            int z=(roll(w*58+i,53)+day.minute*(11+i))%83;
            rib(root,24,13+z,root,24,16+z,1,16);
        }
    }
    /* Cords carried between piers. */
    for(int k=0;k<grain+1;k++){
        int first=roll(n+35+k,3)*96+16;
        int sag=9+roll(n+55+k,26);
        for(int j=0;j<96;j+=6){
            int d=j*(96-j)*sag/2304,e=(j+6)*(90-j)*sag/2304;
            rib(first+j,23,137-d,first+j+6,23,137-e,2,0);
            rib(first+j,24,138-d,first+j+6,24,138-e,1,9);
        }
    }
}

static void floorboards(int style){
    sc_box(0,0,-20,320,320,0,2);
    int steel=style==0,plank=style==3,dx=steel?64:plank?80:32,dy=steel?40:plank?16:32;
    for(int y=0;y<320;y+=dy){
        int stagger=plank&&y%32?dx/2:0;
        for(int x=-stagger;x<320;x+=dx){
            int a=hi(x,0),b=lo(320,x+dx),v=8+roll(20000+x*31+y,4);
            if(style==2&&((x+y)/32)%2)v-=5;
            sc_quad(a,y,0,b,y,0,b,y+dy,0,a,y+dy,0,v);
            sc_line(a,y,0,b,y,0,1,0);
            sc_line(a,y,0,a,y+dy,0,1,0);
            sc_line(a,y+2,0,b,y+2,0,1,v+4);
            if(plank||steel)for(int i=-1;i<=1;i+=2){
                int t=i<0?a+3:b-3;
                sc_disk(t,y+5,1,2,1,1);
                if(steel)sc_disk(t,y+dy-5,1,2,1,1);
            }
        }
    }
    for(int i=0;i<170+age*22;i++){
        int x=roll(i*3+58,317),y=roll(i*3+59,317);
        sc_line(x,y,0,lo(320,x+roll(i*3+60,plank?33:12)),y,0,1,i%2?4:13);
    }
    for(int w=0;w<4;w++){
        for(int h=28;h<38;h+=4)rib(24,h,1,296,h,1,h==32?3:1,h==32?1:14);
        beam(0,-5,-23,320,4,-19,4);
        beam(0,-4,-4,320,4,2,8);
        for(int i=0;i<320;i+=16){
            rib(i,-1,-18,i+10,-1,-5,3,3);
            face(i+8,-2,-11,2,13);
        }
    }
}
static int style_of(int r){
    static const uint8_t material[2][16]={
        {3,0,0,2,2,3,3,0,1,2,0,1,3,1,2,0},
        {3,0,1,3,2,1,2,0,3,2,2,3,3,2,0,1}
    };
    return material[r>=16][r<16?r:(r-16)/31];
}

/* Her travelling step. The runners leave scratches at every stop. The
 * tin light has a carry loop independent of the recessed house light. */
static int stool_x(void){return travel==0?51:travel==1?157:269;}
static void step(void){
    int x=stool_x(),y=249;
    for(int i=-1;i<=1;i+=2){
        for(int j=-1;j<=1;j+=2){
            int a=x+i*17,b=y+j*11;
            sc_box(a-2,b-2,0,a+2,b+2,22,7);
            sc_box(a-3,b-3,0,a+3,b+3,4,12);
        }
        sc_box(x-21,y+i*11-2,12,x+21,y+i*11+2,24,8);
        sc_line(x-20,y+i*14,15,x+20,y+i*14,15,1,2);
        sc_line(x+i*18,y-11,8,x+i*18,y+11,8,3,13);
    }
    sc_box(x-23,y-16,21,x+23,y+16,27,10);
    for(int k=-12;k<=12;k+=6)sc_line(x-22,y+k,27,x+22,y+k,27,1,7);
    if(lamp){
        sc_tube(x,y,27,2,4,10,6);
        sc_tube(x,y,31,2,16,7,14);
        for(int i=0;i<256;i+=64){
            int a=x+cosine(i,8),b=y+sine(i,8);
            sc_line(a,b,31,a,b,47,2,1);
        }
        sc_tube(x,y,47,2,4,9,8);sc_tube(x,y,50,2,4,5,7);
        sc_ring(x,y,57,1,5,2,0);sc_ring(x,y,57,1,5,1,16);
    }
    for(int j=-1;j<=1;j+=2){
        int end=travel<2?x+15:241,start=travel?61:33;
        int v=y+j*13;
        sc_line(start,v,1,end,v,1,1,1);sc_line(start+1,v+1,1,end-6,v+1,1,1,14);
    }
}

static void footprints(int x,int y){
    int sign=x>160?1:-1;
    for(int k=0;k<8;k++){
        int X=x+(k%2==0?6:-6),Y=y-15-14*k;
        if(Y<38){X+=sign*(Y-38);Y=38+(k%2==0?6:-6);}
        sc_disk(X,Y,2,2,3,1);sc_disk(X,Y-4,2,2,2,1);
        sc_line(X-1,Y-2,3,X+1,Y-3,3,1,16);
    }
}

/* The fixed light is carried on a service trunk. Its square collar
 * gives her four faces to chalk above the tide line. */
static void standard(void){
    int x=244,y=45;
    sc_tube(x,y,0,2,7,17,8);
    sc_tube(x,y,6,2,109,6,10);
    sc_box(x-13,y-13,20,x+13,y+13,60,4);
    sc_box(x-11,y-11,60,x+11,y+11,65,9);
    for(int i=0;i<age;i++){
        int h=23+i*3;
        sc_line(x-11,y-14,h,x+10,y-14,h,1,14);
        sc_line(x-11,y+14,h,x+10,y+14,h,1,14);
        sc_line(x-14,y-11,h,x-14,y+10,h,1,14);
        sc_line(x+14,y-11,h,x+14,y+10,h,1,14);
    }
    if(mark)for(int i=-1;i<=1;i+=2){
        int a=x+i*14,b=y+i*14;
        for(int k=-1;k<=1;k+=2){
            sc_line(a,y-8*k,37,a,y+8*k,54,3,16);
            sc_line(x-8*k,b,37,x+8*k,b,54,3,16);
        }
    }
    sc_tube(x,y,106,2,10,9,7);
    sc_tube(x,y,112,0,-39,4,9);
    sc_line(x,y,80,x-27,y,111,3,0);
    sc_line(x,y,82,x-27,y,113,1,16);
    x-=36;
    sc_tube(x,y,96,2,21,5,10);
    sc_tube(x,y,93,2,7,10,5);
    sc_tube(x,y,89,2,6,15,7);
    sc_tube(x,y,84,2,6,19,6);
    if(shade==1){
        sc_tube(x,y,73,2,14,20,1);
        sc_ring(x,y,73,2,20,1,15);
    }else{
        sc_tube(x,y,68,2,16,9,illum?16:4);
        sc_tube(x,y,65,2,4,7,8);
        for(int t=0;t<256;t+=32){
            int a=x+cosine(t,10),b=y+sine(t,10);
            sc_line(a,b,69,a,b,84,1,0);
        }
        if(shade==2){
            sc_line(x+23,y,112,x+23,y,83,2,2);
            sc_tube(x+23,y,78,2,9,4,8);
            sc_tube(x+23,y,67,2,12,7,16);
            sc_tube(x+23,y,64,2,4,4,15);
        }
    }
}

static void cage(int open){
    int x=72,y=49;
    sc_box(x-30,y-22,-1,x+30,y+22,3,1);
    for(int i=-24;i<=24;i+=6)sc_line(x+i,y-19,4,x+i,y+19,4,2,9);
    if(!open)return;
    sc_box(x-31,y-23,3,x+31,y+23,6,8);
    sc_box(x-29,y-21,6,x+29,y+21,7,0);
    sc_box(x-31,y-23,101,x+31,y+23,108,9);
    for(int i=-1;i<=1;i+=2){
        int a=x+28*i;
        for(int j=-20;j<=20;j+=8){
            sc_line(a,y+j,4,a,y+j,101,3,2);
            sc_line(a,y+j,4,a,y+j,101,1,14);
        }
        sc_line(a,y-21,6,a,y+21,101,3,1);
        sc_line(a,y+21,6,a,y-21,101,3,1);
        sc_tube(x+21*i,y,109,2,40,2,8);
    }
    for(int i=-24;i<=24;i+=8)
        sc_tube(x+i,y-21,6,2,96,1,12);
    for(int i=0;i<2;i++){
        sc_line(x-28,y-21,49+i*9,x+28,y-21,49+i*9,3,10);
    }
}
/* Kas in profile, looking towards the fixture. A sprite drawn into
 * the depth field at each height, including the strands of her hair. */
static void kasandra(int x,int y){
    Point a=pr(x,y,0);
    int side=x<160?1:-1;
    int s=(angle==1||angle==3?1:-1)*(angle<2?1:-1)*side;
    int front=(angle<2)==(x<160);
    int lift=water==2?5:0;
    int z=a.z;
#define AT(u,h) ((Point){a.x+s*(u),a.y-(h),z+(h)})
#define stroke(a,b,c,d,g,v) pencil(AT(a,b),AT(c,d),g,v)
#define cloth(x1,y1,x2,y2,x3,y3,x4,y4,v) do{ \
    const Point q_[]={AT(x1,y1),AT(x2,y2),AT(x3,y3),AT(x4,y4)};facet(q_,4,v); \
}while(0)
    sc_disk(x,y,2,2,13,0);
    sprite_plane=a.z+a.y+2;
    int rear=-8-lift;
    for(int i=0;i<=1;i++){
        int k=i?6:rear,b=i?3:-4;
        stroke(b,42,k,22,10,0);
        stroke(k,22,k-1,4,8,0);
        stroke(k-2,3,k+6,3,5,0);
        stroke(k-5,5,k+4,5,1,14);
        stroke(k-4,1,k+8,1,1,15);
        stroke(b-4,42,k-4,23,1,13);
        stroke(k-3,21,k-4,7,1,15);
        stroke(b-2,37,k-1,24,2,4);
        stroke(k+2,8,k+2,20,1,6);
        stroke(b+4,37,k+3,25,1,13);
        stroke(k-4,19,k+1,22,1,11);
        stroke(k-4,10,k+1,13,1,5);
    }
    /* Heavy cuffs, worn seam, crumpled jersey. */
    z+=4;
    stroke(-5,66,-8,48,10,0);stroke(6,64,8,45,9,0);
    stroke(-10,43,8,42,6,0);stroke(-10,63,8,64,8,0);
    cloth(-11,62,8,68,10,41,-10,44,14);
    stroke(-9,53,7,41,4,0);stroke(-11,46,-1,43,3,1);
    stroke(3,65,8,50,4,3);stroke(-6,61,8,49,2,1);
    stroke(-9,48,4,42,1,16);stroke(-11,42,9,40,1,16);
    stroke(8,47,1,44,1,1);stroke(-6,58,5,51,1,16);
    stroke(-9,57,-9,49,2,6);
    /* Sleeve, wrist and curled fingers. */
    z+=4;
    int elbow=front?-9:-5,hand=front?7:10;
    stroke(-5,63,elbow,50,11,0);stroke(elbow,50,hand,46,8,0);
    stroke(-5,63,elbow-1,52,8,16);stroke(elbow-1,52,hand-2,48,5,13);
    stroke(-2,60,elbow-3,54,2,0);
    stroke(-2,57,elbow-2,52,1,0);stroke(elbow+4,51,elbow+2,46,2,1);
    stroke(elbow+6,51,elbow+4,46,1,1);
    stroke(hand,47,hand+6,44,5,0);stroke(hand,47,hand+5,45,3,16);
    stroke(hand+2,49,hand+5,48,1,14);
    /* Hair mass and neck. */
    z+=5;
    stroke(0,78,-4,68,18,0);stroke(-5,71,-9,62,10,0);
    stroke(-2,81,5,79,11,0);
    if(front){
        cloth(0,81,8,79,7,70,3,67,15);
        stroke(3,77,9,76,1,1);stroke(5,75,7,75,1,0);
        stroke(8,75,10,72,1,15);stroke(6,70,9,70,1,0);
        stroke(2,69,5,67,1,0);stroke(-1,69,3,65,2,7);
    }
    for(int k=0;k<9;k++){
        int X=-11+k*2,Y=83-kas_isqrt((unsigned)((k-4)*(k-4)));
        int end=60+roll(711+k,10),bend=roll(733+k,4);
        int f=front&&k>=6?1:0;
        int value=k%3==0?12:16;
        if(f){
            stroke(0,84,X+2,82,1,value);stroke(X+2,82,X+4,79,1,value);
        }else{
            stroke(0,85,X,Y,1,value);
            stroke(X,Y,X-3,74+bend,1,value);
            stroke(X-3,74+bend,X-1,70,1,value);
            stroke(X-1,70,X-4,end+2,1,value);
            stroke(X-4,end+2,X-3,end,1,value);
        }
    }
    stroke(-5,84,3,86,1,16);stroke(4,85,9,81,1,16);
#undef AT
#undef stroke
#undef cloth
    sprite_plane=0;
}

/* Recover world coordinates from a visible sample. Reproject the object
 * onto the deck to get contact shadows without storing a second view. */
static Point world(int x,int y,int d){
    int z=((d-BASE)*7-(y-SY)*32+39019)/39-1000,n=(d-BASE-z)/2;
    int u=(9*n+(x-SX)*8+18009)/18-1000,v=n-u;
    int a=angle==0?v:angle==1?u:angle==2?320-v:320-u;
    int b=angle==0?320-u:angle==1?v:angle==2?u:320-v;
    return (Point){a,b,z};
}
enum { RAY_RISE=5 };
static uint8_t shadow[160][160];
static void contact(void){
    for(int j=0;j<160;j++)for(int i=0;i<160;i++)shadow[j][i]=0;
    for(int y=0;y<HEIGHT;y++)for(int x=0;x<WIDTH;x++){
        int d=depth[y][x]>>5;
        if(!d)continue;
        Point p=world(x,y,d);
        if(p.z<5||p.x<31||p.y<31||p.x>289||p.y>289)continue;
        int a=(p.x+p.z*(day.active?day.beamx:5)/RAY_RISE)/2;
        int b=(p.y+p.z*(day.active?day.beamy:3)/RAY_RISE)/2;
        if((unsigned)a>158||(unsigned)b>158)continue;
        /* A low, hard contact softens away from the deck. Resolve
         * overlapping feet by maximum opacity, independent of draw order. */
        int opacity=hi(5,14-p.z/10);
        for(int k=0;k<2;k++)for(int m=0;m<2;m++)
            shadow[b+k][a+m]=(uint8_t)hi(shadow[b+k][a+m],opacity);
    }
}
static int square(int x){return x*x;}
/* True submerged surfaces share the ripple field. The image of each
 * column follows the foot of the object standing in the water. */
static int ripple(int x,int y,int level,int wash,int shadowed,Point waterline){
    /* Fixed scatter, travelling waves. Only the phase follows the clock.
     * The two wakes share the service-post footing in all four cuts. */
    int a=waterline.x,b=waterline.y;
    int phase=day.active?day.minute:0;
    int u=a-244,v=b-45;
    int radius=hi(pos(u),pos(v))+lo(pos(u),pos(v))*3/8;
    int wind=sine(3*a+5*b+phase*4,5)+sine(7*a-b-phase*3,3);
    int ring=radius<95?sine(9*radius-phase*7,hi(0,7-radius/14)):0;
    unsigned h=kas_hash2(x/12,y),streak=kas_hash2(x/28,y);
    int X=hi(0,lo(WIDTH-1,x+wind/2+(int)(h%3)-1));
    int Y=hi(0,lo(HEIGHT-1,y-3+(wind+ring)/4));
    /* Follow this ray back to the first surface breaking the water,
     * then turn around that contact rather than a global horizon. */
    int top=hi(Y-70,0);
    for(int j=Y;j>=top;j-=3){
        int d=depth[j][X]>>5;
        if(!d)break;
        if((d-BASE)*7-(j-SY)*32>39*(level+3)){
            Y=hi(0,j-(Y-j)*2/3);break;
        }
    }
    int bounce=depth[Y][X]&31;
    int value=(wash+2*bounce)/4;
    if(level==8)value=(wash+value)/2;
    if(shadowed)value=value*(26-shadowed)/26;
    if(h%13<2)value=lo(16,value+6);
    if(streak%9<2)value/=3;
    if(streak%43==0||wind+ring>=10)value=16;
    /* The standing lamp throws a single broken path down the flooded
     * deck. Only points between the reflected bulb and the eye glint. */
    if((shade==2||(shade!=1&&illum))&&y>SY){
        Point bulb=pr(208,45,level);
        int t=y-bulb.y;
        if(t>0&&t<122&&pos(x-bulb.x+wind*2)<10+t/5)
            value+=hi(0,9-t/15+wind/2);
    }
    if(wind+ring< -8)value/=3;
    return value;
}
static void night_pose(int r,int x,int y);
#include "living_ink.inc"
#include "engravings.inc"
static void engrave(uint8_t *fb){
    int level=survey_mm>=0?(survey_mm+10)/20:water==1?8:water==2?17:0;
    int on=shade==1?0:shade==2?1:illum;
    contact();
    for(int y=0;y<HEIGHT;y++){
        for(int i=0;i<100;i++){
            band[y&1][i]=fb[100*y+i];
            fb[100*y+i]=255;
        }
        for(int x=0;x<WIDTH;x++){
            if(panel)paper[y&1][x]=0;
            int d=depth[y][x]>>5;
            if(!d)continue;
            int value=depth[y][x]&31;
            Point p=world(x,y,d);
            int a=p.x,b=p.y,z=p.z;
            int dist=lo(lo(a,320-a),lo(b,320-b));
            int pool=lamp?hi(0,16-(square(a-stool_x())+square(b-249)+square(z-38))/320):0;
            if(on&&value>0&&z<=84){
                int glow=hi(0,10-(square(a-208)+square(b-45))/(760+10*(84-z)));
                if(glow>0)value=lo(16,value+glow*(shade==2?3:2)/4);
            }
            if(room_lux>=0&&value>0&&value<15){
                if(lit_stand){
                    int d2=square(a-44)+square(b-91)+square(z-90);
                    value=lo(16,value+52000/(4100+d2));
                }
                if(room_lux<18)value=hi(1,value-1);
                if(room_lux>64)value=lo(16,value+1);
            }
            int wet=level&&z>=-1&&z<level&&dist>4;
            int under=dist>0?shadow[b/2][a/2]:0;
            if(wet){
                Point surface=world(x,y,d+(level-z)*39/7);
                value=ripple(x,y,level,value,under,surface);
            }
            if(z>=-1&&z<=4&&dist>3&&!wet){
                if(day.active)value=wet_stone(a,b,value);
                if(under)value=value*(16-under)/16;
                if(dist<27)value=value*hi(3,dist)/27;
            }
            if(dist<=24&&z>4){
                int foot=lo(z-6,144-z);
                int shadow_side=lo(a,320-a)<lo(b,320-b);
                if(foot<22&&z<145)value-=hi(0,(23-foot)/6);
                if(shadow_side&&value<14)value-=2;
                if(z>142)value-=5;
            }
            if(day.active)value=ambient(a,b,z,dist,value,on);
            if(!on){
                /* Keep the engraved highlights as thin shafts of moonlight. */
                if(value<13)value=value*7/13;
                else if(dist>22)value=value*14/16;
                else value-=3;
            }
            if(pool&&value>0)value+=(pool*(16-lo(16,value)))/22;
            int actor=actor_at(band[y&1],x);
            value=plate_tone(value,x,y,p,d,dist,wet,on,actor);
            if(panel)paper[y&1][x]=(uint8_t)(value|(actor?32:0));
            else{
                /* Stagger the rows of woven cloth. Horizontal strokes for
                 * water, and a stable, fine ordered screen everywhere else. */
                int base=screen4[y&3][x&3];
                if(wet)base=screen4[(y+(x>>4))&3][(x>>1)&3];
                else if(actor)base=screen4[y&3][(x+(y>>1))&3];
                if(value>base)kas_px(fb,x,y,KAS_PAPER);
            }
        }
        if(panel&&(y&1))panel_line(y);
    }
}

static void vapor(uint8_t *fb){
    if(!fog)return;
    /* Veils behind the figure open and close in distinct curls. */
    for(int k=0;k<fog*2;k++){
        int a=roll(k+760,2)?67:255,b=207-roll(k+764,158);
        Point o=pr(a,b,12);
        for(int h=0;h<123;h++){
            int r=6+h/4,dx=sine(h*2+k*47,10)+h/5,dy=h;
            if(day.active)dx+=sine(day.minute*8+h,h/9);
            int y=o.y-dy;
            if(y<0||y>=HEIGHT)continue;
            for(int j=-r;j<=r;j++){
                int x=o.x+dx+j;
                if(x<0||x>=WIDTH||(depth[y][x]>>5)>o.z+h+3)continue;
                int strength=(r-pos(j))*(125-h)*32/(r*125);
                if((int)(kas_hash2(x,y)%100)<strength)haze_dot(fb,x,y);
            }
            for(int i=0;i<2;i++){
                int x=o.x+dx+sine(h*3+110*i,r);
                if(x>=0&&x<WIDTH&&(depth[y][x]>>5)<=o.z+h&&h%11<8)
                    haze_dot(fb,x,y);
            }
        }
    }
}

static void legend(uint8_t *fb,int r){
    const wh_room_def *room=&current()->room[r];
    static const char *const cam[]={"NE","SE","SW","NW"};
    kas_text(fb,22,17,room->code,7,3,0,KAS_TEXT_STENCIL,4);
    int scale=kas_text_width(room->name,23,2)>228?1:2;
    kas_text(fb,22,48,room->name,23,scale,0,KAS_TEXT_PLAIN,4);
    kas_line(fb,22,74,133,74,0);kas_line(fb,22,76,56,76,0);
    kas_text(fb,694,25,cam[angle],-1,2,0,KAS_TEXT_PLAIN,2);
    int x=750,y=35;
    kas_circle(fb,x,y,21,0);
    for(int k=0;k<256;k+=16)
        kas_line(fb,x+cosine(k,21),y+sine(k,21),x+cosine(k,24),y+sine(k,24),0);
    int t=32-angle*64;
    const kas_pt arrow[]={{x+cosine(t,19),y+sine(t,19)},
        {x+cosine(t+64,5),y+sine(t+64,5)},{x+cosine(t+128,14),y+sine(t+128,14)},
        {x+cosine(t-64,5),y+sine(t-64,5)}};
    kas_poly(fb,arrow,4,0);
    const kas_pt barb[]={arrow[0],arrow[1],arrow[3]};
    kas_poly_fill(fb,barb,3,0);
}
#include "survey_ink.inc"
#include "deep_section.inc"
#include "occupied.inc"
#include "inner_room.inc"
#include "cat.inc"
#include "patina.inc"
static void night_pose(int r,int x,int y){
    int j=readout(298,0);
    if(j==5)dozing(r,x,readout(308,r)&2);
    else if(j==6&&readout(283,0)==r)resident(188,261,1,2,0);
    else if(j==1||j==7)resident(134,101,-1,7,0);
    else if(j==2)resident(154,245,-1,4,0);
    else if(j==3)resident(82,96,-1,7,0);
    else if(j==4){
        /* Match the free bay selected by rounds_brace. Kneel to fix
         * the first shoe, then work on the lap joint at chest height. */
        int mid=(survey_wall&2)&&roll(1502,3)==0?216:80;
        int stage=readout(333,0);
        if(stage==1)resident(251,mid==80?mid+35:mid-35,1,2,0);
        else resident(stage==2?263:258,mid+12,1,9,0);
    }
    else if(j==8)resident(x,y,x<160?1:-1,3,0);
    else kasandra(x,y);
}
void draw_section(uint8_t *fb,int r,int camera){
    int mapped=readout(230,0)==1,deep=r>=512;
    if((unsigned)r>=2048||(deep&&!mapped))return;
    angle=camera&3;seed=r*831+175;
    int lived=readout(280,0);
    lit_stand=lived&&(readout(308,r)&4);
    room_lux=lived?readout(311,r):-1;
    survey_wall=mapped?readout(253,r):-1;
    survey_mm=mapped?readout(241,r):-1;
    tin_sky=0;
    if(deep){
        int t=readout(3,0)%1440;
        day=(SectionLight){.active=1,.minute=t,.hour=t/60,.wet=readout(243,r),
            .sun=readout(246,r)>46?2:1,.drive=readout(245,r)>52?2:1,
            .salt=readout(258,r),.beamx=4,.beamy=5};
        illum=readout(246,r)>13;water=day.wet>=3?2:day.wet==2;
        fog=readout(244,r)>181&&day.wet>1;travel=mark=age=shade=lamp=0;
        tracks=readout(252,r)>0;
    }else{
    time_of_day(r);
    illum=readout(90,r);water=readout(91,r);
    fog=readout(92,r);travel=readout(93,r);
    mark=readout(94,r);age=readout(95,r);
    shade=readout(96,r);lamp=readout(97,r);tracks=readout(98,r);
    if(mapped){
        day.wet=readout(243,r);water=day.wet>=3?2:day.wet==2;
        day.salt=hi(day.salt,readout(258,r));
    }
    }
    for(int y=0;y<HEIGHT;y++)for(int x=0;x<WIDTH;x++)depth[y][x]=0;
    kas_clear(fb,KAS_INK);matte=fb;pen=0;
    int style=deep?readout(248,r)%4:style_of(r),x=roll(202,2)?48:272,y=144+roll(203,39);
    floorboards(style);
    wall((angle+2)&3,style);wall((angle+3)&3,style);
    if(deep){deep_fixtures(r);standard();}
    else{
    section_fixture(r);step();
    standard();
    int bath=readout(104,0);
    int porthole=(r==4||r==6)&&(bath==4||bath==5);
    cage(readout(109,r)>=0&&!porthole);
    }
    if(mapped)survey_ink(r);
    if(lived)occupied(r);
    if(lived&&readout(360,0)==1)inner_room(r);
    patina(r);
    if(tracks&&!lived)footprints(x,y);
    if(!deep&&day.active)live_scene(r,x,y);
    else if(current()->kasandra.room==r){
        pen=1;
        if(lived&&readout(282,0))night_pose(r,x,y);
        else kasandra(x,y);
    }
    pen=-1;
    if(lived)draw_cat(r);
    pen=0;
    set_exposure(style);
    engrave(fb);
    vapor(fb);
    if(panel){panel_legend(fb,r);ready=1;}
    else legend(fb,r);
}
