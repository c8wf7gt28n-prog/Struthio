/* The sixteen outer districts. Each district has a recurring relief.
 * Local geometry is a pure function of address so the same opening
 * reappears when the player adds chalk or removes a copper plate. */
#include "draw.h"
#include "font.h"
#include "folio.h"

typedef uint8_t *Page;
enum { W = KAS_PAPER, B = KAS_INK, SILVER = KAS_PAT(KAS_PAT_GREY,11),
       DARK = KAS_PAT(KAS_PAT_GREY,53), ASH = KAS_PAT(KAS_PAT_GREY,35),
       PIT = KAS_PAT(KAS_PAT_CONCRETE,21), COAL = KAS_PAT_DARK };

#define box(...) kas_rect_fill(f,__VA_ARGS__)
#define frame(...) kas_rect(f,__VA_ARGS__)
#define line(...) kas_line(f,__VA_ARGS__)
#define pen(...) kas_line_thick(f,__VA_ARGS__)
#define dot(...) kas_disc(f,__VA_ARGS__)
#define arc(...) kas_arc(f,__VA_ARGS__)
#define quad(p,a,b,c,d,e,g,h,j) do { \
    const kas_pt vtx[] = {{a,b},{c,d},{e,g},{h,j}}; \
    kas_poly_fill(f,vtx,4,p); } while (0)

static int dice(int seed,int stream,int n)
{
    return (int)(kas_hash2(seed,stream) % (unsigned)n);
}

static void bolt(Page f,int x,int y,int r)
{
    dot(x,y,r+2,B);
    dot(x,y,r,W);
    dot(x+1,y+1,r-1,B);
    line(x-r/2,y,x+r/2,y,W);
}

/* Engraved icons use a common 200-unit square. */
#define X(u) (cx+(u)*r/100)
#define Y(u) (cy+(u)*r/100)
#define path(a,b,c,d,t) pen(X(a),Y(b),X(c),Y(d),1+(t)*r/100,W)
#define disk(a,b,d,p) dot(X(a),Y(b),(d)*r/100,p)
#define block(a,b,c,d,p) box(X(a),Y(b),X(c),Y(d),p)
#define wedge(p,a,b,c,d,e,g,h,j) quad(p,X(a),Y(b),X(c),Y(d),X(e),Y(g),X(h),Y(j))
static void relief(Page f,int district,int cx,int cy,int r,int seed)
{
    int n=dice(seed,7,4);
    switch(district) {
    case 0: /* Chalk Quay */
        for(int k=0;k<4;k++) path(k*25-41,-54,k*25-48,14,7);
        path(-64,10,59,-52,9);
        for(int k=0;k<3;k++) path(-61+k*14,31+k*14,60-k*14,31+k*14,4);
        break;
    case 1: /* Steam Court */
        for(int k=-1;k<2;k++) {
            for(int j=-6;j<3;j++) {
                int a=j*12+k*11+seed;
                path(k*34+kas_icos(a)/104,j*12+15,
                     k*34+kas_icos(a+12)/104,j*12+27,8);
            }
        }
        path(-39,61,39,61,6);
        break;
    case 2: /* Silt Exchange */
        path(0,-68,0,60,6); path(-30,60,30,60,8);
        path(-66,-30+n*9,66,-18-n*9,6);
        disk(0,-22,13,W); disk(0,-22,7,B);
        for(int k=-1;k<=1;k+=2) {
            int x=51*k,y=k<0?-30+n*9:-18-n*9;
            path(x-20,y+52,x,y,3); path(x+20,y+52,x,y,3);
            wedge(W,x-24,y+52,x+24,y+52,x+11,y+66,x-11,y+66);
        }
        break;
    case 3: /* Whisper Vault */
        block(-67,-16,-36,16,W);
        wedge(W,-39,-16,5,-54,5,54,-39,16);
        for(int i=0;i<3;i++) arc(cx,cy,(27+i*19)*r/100,226,285,1+r/16,W);
        break;
    case 4: /* Salt Orchard */
    case 12: /* Orchard of Keys */
        path(0,-20,0,67,9);
        for(int i=-2;i<=2;i++) {
            int x=i*25,y=-60+i*i*10;
            path(0,22-i*i*3,x,y,5);
            if(district==4) wedge(W,x,y-19,x+17,y,x,y+20,x-17,y);
            else {
                disk(x,y,14,W); disk(x,y,8,B);
                path(x,y+11,x,y+39,5); path(x,y+35,x+7,y+35,6);
            }
        }
        path(-26,66,26,66,6);
        break;
    case 5: /* Carbon Stacks */
        for(int i=0;i<3;i++) {
            int x=-49+37*i,y=-35-dice(seed,i,38);
            block(x,y,x+22,51,PIT);
            block(x+9,y+12,x+22,46,B);
            for(int j=0;j<4;j++) path(x+1,y+21+j*14,x+20,y+12+j*14,4);
        }
        path(-54,55,53,55,7);
        break;
    case 6: /* Mirror Ward */
        for(int i=0;i<3;i++) {
            int d=73-i*17;
            path(-d,0,0,-d,4); path(0,-d,d,0,4);
            path(d,0,0,d,4); path(0,d,-d,0,4);
        }
        disk(0,0,22,W); disk(n*4-6,-3,14,B);
        break;
    case 7: /* Terminal Nine */
        disk(0,0,73,W); disk(0,0,67,B);
        for(int i=0;i<12;i++) {
            int x=kas_icos(i*256/12),y=kas_isin(i*256/12);
            path(x/20,y/20,x/17,y/17,4);
        }
        path(0,0,-41,0,7); path(0,0,0,-46,6); disk(0,0,9,W);
        break;
    case 8: /* Brass Market */
        path(-46,-18,-46,48,6); path(46,-18,46,48,6);
        for(int i=-2;i<=2;i++) {
            wedge(W,i*20-8,-52,i*20+8,-52,i*27+11,-17,i*27-11,-17);
            disk(i*27,-17,11,W);
        }
        block(-58,15,58,43,W); block(-45,24,45,37,B);
        path(-37,53,37,53,5);
        break;
    case 9: /* Porcelain Kilns */
        disk(0,0,65,W); disk(0,0,54,B);
        block(-67,0,67,41,W); block(-54,0,54,31,B);
        wedge(W,-14,19,-27,-9,4,-47,-3,-7);
        wedge(W,-13,19,27,-24,20,11,7,19);
        path(-42,55,44,55,7);
        break;
    case 10: /* Weir Gardens */
        for(int i=-1;i<2;i++) {
            int x=i*39;
            path(x,15,x,-19,5);path(x,-16,x+13,-39,9);path(x,-6,x-14,-31,9);
            path(x-19,27,x,36,6);path(x,36,x+19,27,6);
            path(x-16,45,x,54,4);path(x,54,x+16,45,4);
        }
        break;
    case 11: /* Paper Mills */
        wedge(W,-65,-45,-8,-28,-8,56,-65,34);
        wedge(W,65,-45,8,-28,8,56,65,34);
        for(int i=0;i<5;i++) {
            wedge(B,-57,-30+i*12,-16,-16+i*12,-16,-12+i*12,-57,-26+i*12);
            wedge(B,57,-30+i*12,16,-16+i*12,16,-12+i*12,57,-26+i*12);
        }
        path(0,-33,0,60,3);
        break;
    case 13: /* Glassworks */
        disk(0,0,72,W); disk(0,0,63,B); disk(0,0,34,W); disk(0,0,26,B);
        for(int i=0;i<256;i+=32) {
            int a=i+seed;
            path(kas_icos(a)/16,kas_isin(a)/16,
                 kas_icos(a+48)/33,kas_isin(a+48)/33,5);
        }
        break;
    case 14: /* Bell Foundry */
        disk(0,-54,17,W); disk(0,-54,10,B); disk(0,-14,38,W);
        wedge(W,-38,-14,38,-14,46,26,-46,26);
        wedge(W,-46,26,46,26,58,43,-58,43);
        disk(0,48,15,W); block(-40,40,40,47,B);
        wedge(B,6,-39,22,-20,34,27,19,29);
        break;
    default: /* Copper Roofs */
        for(int i=0;i<3;i++) {
            int x=-20+i*18;
            path(x-40,-3+i*21,x,-53+i*21,7);
            path(x,-53+i*21,x+39,-3+i*21,7);
            path(x+16,-24+i*21,x+16,52,6);
        }
        path(-43,54,52,54,5);
        break;
    }
}
#undef X
#undef Y
#undef path
#undef disk
#undef block
#undef wedge


#define taper(...) kas_line_taper(f,__VA_ARGS__)
#define loop(...) kas_circle(f,__VA_ARGS__)
#define oval(...) kas_ellipse_fill(f,__VA_ARGS__)
#define edge(...) kas_ellipse(f,__VA_ARGS__)
#define shape(p,...) do { const kas_pt pts[] = { __VA_ARGS__ }; \
    kas_poly_fill(f,pts,(int)(sizeof pts/sizeof *pts),p); } while(0)
static int dx(int a,int r){ return kas_icos(a)*r/1024; }
static int dy(int a,int r){ return -kas_isin(a)*r/1024; }
static int clip(int u,int m){ return u<0?0:u>m?m:u; }

/* The underside of each casting falls into ink. Leave only the narrow
 * highlight that catches the light on its opposite, burnished edge. */
static void casting(Page f,int x,int y,int r,int seed)
{
    dot(x+2,y+4,r+5,B);
    dot(x,y,r+1,W);
    dot(x,y,r,B);
    arc(x,y,r-3,29,114,4,W);
    arc(x,y,r-3,119,136,2,W);
    arc(x,y,r-3,191,223,2,W);
    for(int i=0;i<43;i++) {
        int a=8+dice(seed,i,102);
        int n=r-6-dice(i+2,seed,5);
        line(x+dx(a,n),y+dy(a,n),x+dx(a-1,r-4),y+dy(a-1,r-4),W);
    }
    loop(x,y,r-9,W);
}

static void crest(Page f,int district,int x,int y,int r,int seed)
{
    casting(f,x,y,r,seed);
    if(r>54){
        for(int j=0;j<32;j++){
            int a=j*8;
            if(j%4)dot(x+dx(a,r-14),y+dy(a,r-14),1,W);
            else bolt(f,x+dx(a,r-14),y+dy(a,r-14),4);
        }
        loop(x,y,r-20,W);
        arc(x,y,r-23,161,252,2,W);
    }
    relief(f,district,x,y,r>54?r-22:r-9,seed);
}

/* One rope hoist, many lengths. The dark gap at each link is open to
 * whatever is visible behind it, even when the chain passes a window. */
static void links(Page f,int x,int y,int r,int seed)
{
    for(int k=0;y>-r*3;k++,y-=r*4) {
        int a=x+dx(seed+k*17,2);
        edge(a,y,r+2,2*r+2,B);
        for(int i=0;i<r/2+2;i++)edge(a,y,r+1-i,r*2+1-i,B);
        edge(a-1,y-1,r-1,r*2-1,W);
        edge(a-2,y-1,r-1,r*2-2,W);
        pen(a,y-r,a,y-r*3,r+1,B);
        pen(a-1,y-r,a-1,y-r*3,r-3,W);
        taper(a,y-r-1,a-1,y-r*3,3,1,B);
    }
}

static void hook(Page f,int x,int y,int s,int seed)
{
    links(f,x,y-73,12,seed);
    casting(f,x,y-52,26,seed);
    dot(x,y-52,11,W);dot(x,y-52,9,B);
    pen(x,y-26,x,y,34,B);taper(x-11,y-26,x-11,y+6,7,2,W);
    for(int k=0;k<52;k++){
        int a=128+3*k,b=a+3;
        int q=x+s*(42+dx(a,42)),v=y+dy(a,42);
        int u=x+s*(42+dx(b,42)),w=y+dy(b,42);
        pen(q,v,u,w,34-3*k/5,B);
    }
    for(int i=0;i<3;i++){
        int r=53-9*i;
        for(int k=0;k<40-i*6;k++){
            int a=138+3*k;
            int t=r-(k>18?(k-18)/2:0);
            pen(x+s*(42+dx(a,t)),y+dy(a,t),x+s*(42+dx(a+3,t)),y+dy(a+3,t),i==0?3:1,W);
        }
    }
    taper(x+s*80,y-19,x+s*75,y-33,5,1,W);
    for(int i=-2;i<=2;i++){
        pen(x-21,y-16+i*4,x+20,y-18+i*4,5,B);
        line(x-20,y-17+i*4,x+18,y-19+i*4,W);
    }
}

/* A cast-iron cage lamp. The visible filament and dust hang in a cone
 * of raking light. Dust follows the room, never time or the object state. */
static void lamp(Page f,int x,int y,int s,int seed)
{
    for(int i=0;i<478;i++){
        int h=dice(seed,i+2,341);
        int u=x+s*(h/5+dice(i+4,seed,80+h)-40-h/2);
        if(i%17==0)dot(u,y+h,1,W);
        else kas_px(f,u,y+h,W);
    }
    links(f,x,y-55,7,seed);
    oval(x,y+25,48,63,B);oval(x,y+25,42,57,PIT);
    edge(x,y+25,45,59,W);edge(x,y+25,43,56,W);
    for(int i=-2;i<=2;i++){
        int a=x+i*21;
        taper(x+i*8,y-22,a,y+19,5,6,B);
        taper(a,y+19,x+i*12,y+68,6,4,B);
    }
    for(int i=0;i<=1;i++)edge(x,y+24+i,46,4,B);
    oval(x,y+73,32,11,B);edge(x,y+73,31,8,W);
    oval(x,y+79,28,6,B);edge(x,y+79,27,4,W);
    oval(x,y-6,75,14,B);
    quad(B,x-73,y-7,x-22,y-39,x+22,y-39,x+73,y-7);
    edge(x,y-6,72,13,W);edge(x,y-5,71,13,W);
    line(x-73,y-8,x-22,y-40,W);
    quad(PIT,x-52,y-16,x-19,y-37,x-10,y-37,x-24,y-18);
    box(x-19,y-57,x+19,y-35,B);frame(x-18,y-56,x+18,y-36,W);
    for(int i=-2;i<=2;i++)box(x+i*6-1,y-52,x+i*6+1,y-41,W);
    for(int i=0;i<5;i++)line(x-24-i*3,y-36+i*2,x-31-i*3,y-31+i*2,B);
}

/* The connecting pipes have eccentric rings where a spanner has bitten
 * the collar. The gauge has a glass reflection and individually worn ticks. */
static void pipe(Page f,int x,int top,int bottom,int r,int seed)
{
    box(x-r-3,top,x+r+3,bottom,B);
    box(x-r+1,top,x-r/2,bottom,SILVER);line(x+r,top,x+r,bottom,W);
    line(x-r/2+3,top,x-r/2+3,bottom,W);
    for(int i=0;i<66;i++){
        int y=top+dice(seed,i,bottom-top);
        line(x-r-1,y,x-r+dice(i,seed,2*r/3),y-3,B);
    }
    int y=bottom-12-dice(seed,67,36);
    for(int j=0;j<3;j++,y-=9){
        box(x-r-9,y-7,x+r+9,y+3,B);
        frame(x-r-7,y-6,x+r+6,y+1,W);
        box(x-r+2,y-5,x-2,y,W);
    }
}
static void dial(Page f,int x,int y,int r,int d,int seed)
{
    pipe(f,x,y,544,r/5,seed);
    casting(f,x,y,r,seed);
    dot(x,y,r-13,W);
    dot(x,y,r-16,B);
    dot(x,y,r-20,PIT);
    for(int i=0;i<=60;i++){
        int a=165-i*202/60,b=r-23,c=b-(i%5?7:17);
        pen(x+dx(a,b),y+dy(a,b),x+dx(a,c),y+dy(a,c),i%5?1:3,B);
        if(!(i%10))dot(x+dx(a,c-6),y+dy(a,c-6),2,B);
    }
    for(int i=0;i<42;i++){
        int a=125+i/2,q=r-21-dice(seed,i,12);
        line(x+dx(a,q),y+dy(a,q),x+dx(a+2,r-21),y+dy(a+2,r-21),B);
    }
    int a=155-dice(seed,33,165);
    int h=r-40;
    taper(x-dx(a,r/5),y-dy(a,r/5),x+dx(a,h),y+dy(a,h),10,1,B);
    bolt(f,x,y,10);
    dot(x,y+r/2,r/4,B);
    relief(f,d,x,y+r/2,r/4,seed);
    bolt(f,x-r/2,y+r/2,5);bolt(f,x+r/2,y+r/2,5);
    for(int i=0;i<3;i++){
        int p=i*8;
        taper(x-r+5+p,y-3,x+4+p,y-r+7,2+i,1,W);
    }
}


/* A string-bound folio, deckled leaves and all. The two torn corners
 * repeat on the close view. No lettering competes with the room id. */
static void ledger(Page f,int x,int y,int s,int d,int seed)
{
    int l=x-109,r=x+109;
    int t=y-90;
    for(int j=0;j<5;j++){
        int a=l+j*3,b=t-j*3;
        quad(B,a,b,a+211,b-24,a+275,510,a+52,540);
        line(a,b,a+211,b-24,W);line(a,b,a+52,540,W);
        if(!j)pen(a,b+10,a+55,540,5,B);
    }
    quad(PIT,l+20,t-13,r+11,t-35,r+74,510,l+71,510);
    quad(SILVER,l+28,t+35,l+153,t-27,l+177,t-30,l+32,t+56);
    for(int i=0;i<13;i++){
        int a=l+i*2+31,b=t+i*17;
        line(a,b,a+174,b-19,B);
        dot(a,b,2,B);
        if(i<3||i>10)for(int k=0;k<18;k++){
            int u=dice(seed+i,k,150);
            line(a+6+u,b-2-u/9,a+9+u,b-7-u/9,B);
        }
    }
    int a=x+22,u=t-32;
    pen(a-45,u+14,a+42,u+4,23,B);
    pen(a-44,u+8,a+39,u-1,3,W);
    pen(a-38,u+19,a+41,u+10,2,W);
    bolt(f,a-34,u+14,5);bolt(f,a+30,u+6,5);
    crest(f,d,x+37,y+8,68,seed);
    if(s<0)taper(r+44,t-11,r-18,504,12,7,B);
}
static void rail(Page f,int x,int y,int s,int d,int seed)
{
    int rise=42+dice(seed,10,45);
    for(int i=0;i<=5;i++){
        int a=x+s*(i-2)*95,b=y+(i-2)*rise/3;
        pen(a,b,a,509,19,B);line(a-6,b,a-6,482,W);
        pen(a-12,b+17,a+12,b+17,8,B);line(a-10,b+16,a+10,b+16,W);
        for(int k=0;k<3;k++){
            int v=b+48+6*k;
            oval(a,v,15,6,B);edge(a,v-1,13,4,W);
        }
    }
    for(int i=0;i<2;i++){
        int a=x-s*285,b=x+s*380,h=y+i*117;
        pen(a,h-rise,b,h+rise*4/3,26,B);
        pen(a,h-rise-9,b,h+rise*4/3-9,3,W);
        line(a,h-rise-6,b,h+rise*4/3-6,W);
        line(a,h-rise+11,b,h+rise*4/3+11,W);
    }
    pen(x,y-64,x,496,44,B);
    pen(x-16,y-55,x-16,496,4,W);
    casting(f,x,y-64,26,seed);
    crest(f,d,x,y,57,seed);
}

/* Ropes sag under their own weight. Stops and stray wire pick up the
 * light in a broken line. The centre of the painting stays unobscured. */
static void lead(Page f,int s,int drop,int n,int seed)
{
    for(int k=0;k<n;k++){
        int a=-8,b=drop-k*13;
        int reach=410+dice(seed,k,360);
        int sag=dice(seed,21+k,43);
        for(int j=1;j<=40;j++){
            int u=reach*j/40;
            int v=drop-k*13+sag*j*(40-j)/400-j*j*(drop+24)/1600;
            int l=s==1?a:799-a,r=s==1?u:799-u;
            pen(l,b,r,v,7,B);
            if(dice(seed+j,k,6))line(l,b-2,r,v-2,W);
            if(j%9==5){
                pen(l,b+3,l+4*s,b-5,5,B);
                line(l,b+1,l+4*s,b-5,W);
            }
            a=u;b=v;
        }
    }
}
static void drapery(Page f,int s,int seed)
{
    int hem=70+dice(seed,3,71),waist=225+dice(seed,28,140);
    for(int j=0;j<480;j++){
        int h=j-waist;
        int w=22+(hem*h*h)/(waist*waist);
        int k=w+dx(j*2,1);
        int u=s>0?0:799;
        line(u,j,u+s*k,j,B);
        kas_px(f,u+s*(k-2),j,W);
        for(int i=2;i<=7;i++){
            int p=k*i/9+dx(j+i,1);
            int r=dy(j/2+seed*i,3);
            if(r>0)line(u+s*p,j,u+s*(p+r),j,W);
        }
    }
    for(int j=0;j<4;j++){
        int b=waist+5*j;
        pen(s>0?0:799,b,s>0?30:769,b-7,6,B);
        line(s>0?0:799,b-1,s>0?30:769,b-8,W);
    }
}
static void pool(Page f,int y,int seed)
{
    for(int h=0;y+h<480;h++){
        int delta=dice(h,seed,6+h/4)-3-h/8;
        int a=y-h*2/3-1;
        for(int i=0;i<800;i+=16){
            int v=dice(i,h,9);
            for(int j=i;j<i+16;j++)
                kas_px(f,j,y+h,v<3||kas_px_get(f,j+delta+v/3,a));
        }
    }
    for(int k=0;k<255;k++){
        int x=dice(seed,k,800),b=y+dice(k,seed,480-y);
        line(x,b,x+8+dice(k,1,42),b,k%4?B:W);
    }
    for(int k=0;k<3;k++){
        int x=dice(seed,k,800),b=y+dice(k,seed,480-y);
        edge(x,b,55,6,W);edge(x,b,37,4,W);
    }
}
static void scratches(Page f,int x,int y,int w,int h,int seed)
{
    for(int i=0;i<126;i++){
        int a=x+dice(seed,i,w),b=y+dice(i+111,seed,h);
        line(a,b,a-dice(seed,i+22,5),b+1,B);
    }
}

/* A punched enamel number on a cast mount. Its supporting chains stay
 * fixed even when the plate underneath is gone. */
static void enamel(Page f,int x,int y,int w,int h,int r,int ink)
{
    shape(ink,{x+r,y},{x+w-r,y},{x+w,y+r},{x+w,y+h-r},
         {x+w-r,y+h},{x+r,y+h},{x,y+h-r},{x,y+r});
}
static void address(Page f,int district,int local,int x,int y,int zoom)
{
    int w=zoom*36+38,h=zoom*10+13;
    char id[]="R00-00";
    id[1]=(char)('0'+(district+1)/10);id[2]=(char)('0'+(district+1)%10);
    id[4]=(char)('0'+(local+1)/10);id[5]=(char)('0'+(local+1)%10);
    for(int i=0;i<2;i++)links(f,x+16+i*(w-32),y-2,6,local);
    enamel(f,x-6,y-6,w+12,h+17,11,B);
    enamel(f,x-3,y-3,w+6,h+7,11,W);
    enamel(f,x-1,y-1,w+2,h+3,9,B);
    enamel(f,x+2,y+2,w-4,h-3,7,PIT);
    scratches(f,x+3,y+2,w-6,4,local);
    scratches(f,x+3,y+h-6,w-6,6,local+11);
    kas_text(f,x+19,y+6,id,6,zoom,B,KAS_TEXT_STENCIL,0);
    bolt(f,x+11,y+h/2,5);bolt(f,x+w-11,y+h/2,5);
    line(x+13,y+h+6,x+81,y+h+6,W);
}
static void recess(Page f,int x,int y,int found,int seed)
{
    for(int i=-1;i<=1;i+=2)links(f,x+i*52,y-35,6,seed);
    enamel(f,x-80,y-49,160,106,15,B);
    enamel(f,x-76,y-45,152,94,12,W);
    enamel(f,x-74,y-43,148,89,10,B);
    enamel(f,x-67,y-37,134,78,9,ASH);
    enamel(f,x-65,y-36,130,72,8,B);
    if(!found) {
        enamel(f,x-60,y-32,120,64,7,PIT);
        quad(SILVER,x-58,y+5,x-19,y-31,x+13,y-31,x-57,y+28);
        frame(x-54,y-26,x+54,y+26,B);
        kas_text(f,x-22,y-19,"Cu",2,4,B,KAS_TEXT_PLAIN,0);
    }else{
        for(int i=0;i<4;i++)line(x-57,y+29-i,x-13+i*11,y+27-i,W);
        line(x-60,y-25,x-60,y+24,W);
    }
    for(int i=-1;i<=1;i+=2) {
        bolt(f,x+i*44,y-20,4);
        bolt(f,x+i*44,y+20,4);
    }
}


/* Scene and inspection pairs follow observations.csv in the exact same
 * rotation as validate_world.py. Zero selects the district vista. The
 * other source numbers describe connecting stairs, dormitories, pumps
 * or loading bays. Rotate within each such family for each district.
 * An inspection can reveal a new object or come in on the same angle. */
enum { OPEN, ROPE, LIGHT, PIER, HOOK, CURTAIN, GLASS, POOL, BOOK, SEAL };
typedef struct { uint8_t wide, near, frame, prop; } Shot;
static const Shot shots[31]={
    {63,34, ROPE, SEAL }, {65,26, OPEN,BOOK }, {29,35, ROPE,GLASS },
    {31,31, HOOK, HOOK }, {21, 0, SEAL,PIER }, {68,66, OPEN,ROPE },
    { 0,32, PIER,LIGHT }, {38,27, OPEN,SEAL }, {61,65, POOL,ROPE },
    {62, 0,CURTAIN,HOOK}, {39,42,CURTAIN,SEAL},{36,36,ROPE,BOOK },
    {25,25, ROPE, GLASS}, {32,72, OPEN,SEAL }, {67,75, OPEN,BOOK },
    {66,29, PIER, ROPE }, {40,41,CURTAIN,BOOK},{60,30, POOL,HOOK },
    {20,26, OPEN, BOOK }, { 0,33, HOOK, ROPE }, {70,74,ROPE,GLASS},
    { 0, 0, POOL, GLASS}, {23,43, SEAL,SEAL }, {30,60, OPEN,PIER },
    {24,24, OPEN, BOOK }, {37,37, LIGHT,LIGHT},{64,64, OPEN,BOOK },
    {69,69, ROPE, HOOK }, {22,27, OPEN,SEAL }, {28,73, SEAL,GLASS},
    {68, 0, OPEN,CURTAIN}
};
static int source(int p,int district)
{
    if(!p)return 44+district;
    if(p>=20&&p<=22)return 20+(p-20+district)%3;
    if(p>=23&&p<=25)return 23+(p-23+district)%3;
    if(p>=28&&p<=30)return 28+(p-28+2*district)%3;
    if(p>=31&&p<=33)return 31+(p-31+district)%3;
    if(p>=36&&p<=38)return 36+(p-36+2*district)%3;
    if(p>=39&&p<=41)return 39+(p-39+district)%3;
    if(p==63||p==68)return (p==63)==(district%2==0)?63:68;
    if(p==60||p==61)return 60+(p-60+district)%2;
    return p;
}

/* Compose with the focus safely clear of the bracket. These marks are
 * unscaled coordinates on the source ink, not absolute screen positions. */
static const int16_t focus[56][2]={
    {493,243},{492,274},{339,219},{456,139}, /* exchange */
    {450,132},{462,117},{376,278},{455,237},
    {440,227},{357,214},{466,249},{310,132}, /* pump hall */
    {330,154},{308,112},{399,219},{408,229},
    {515,192},{333,163},{213,192},{390,161}, /* dormitory */
    {511,183},{340,140},{388,284},{489,229},
    {488,324},{527,129},{579,212},{270,148}, /* district gates */
    {429,118},{523,318},{332,157},{414,246},
    {422,144},{558,299},{493,298},{424,140},
    {404,263},{342,157},{481,180},{282,169},
    {298,167},{526,275},{199,136},{199,148}, /* access and workshops */
    {303,133},{519,220},{325,103},{535,152},
    {391,231},{347,184},{439,202},{201,170},
    {410,236},{464,222},{299,154},{352,221}
};
/* Postmark in envelope coordinates. The die remains readable from either
 * inspection angle. Its sloping cancellation lines follow the folded flap. */
static void postmark(Page f,int d,int seed,int left,int top,int width,int flip)
{
    int cx=(327-left)*800/width,cy=(196-top)*800/width;
    int r=37*800/width,dir=flip?-1:1;
    if(flip)cx=799-cx;
    for(int k=-2;k<=2;k++){
        for(int i=35;i<135;i++){
            int x=cx+dir*i*800/width;
            int y=cy+(k*8-i/15+kas_isin(i*5+seed)/255)*800/width;
            if(dice(seed+11*k,i,21))pen(x,y,x+dir,y,2+(k==0),B);
        }
    }
    dot(cx,cy,r,B);dot(cx,cy,r-4,W);dot(cx,cy,r-7,B);
    dot(cx,cy,r-9,W);
    int a=cy-r/5;
    dot(cx,a,r/2,B);relief(f,d,cx,a,r/2-1,seed);
    char n[]={'0'+(d+1)/10,'0'+(d+1)%10,0};
    int w=kas_text_width(n,2,2);
    kas_text(f,cx-w/2,cy+r/2-7,n,2,2,B,KAS_TEXT_PLAIN,0);
    for(int s=-1;s<2;s+=2) {
        pen(cx+s*17,cy+r/2,cx+s*(r/2),cy+r/2,2,B);
        dot(cx+s*(r*2/3),cy,2,B);
    }
    /* Patchy ink along the outer ring, away from the small digits. */
    for(int i=0;i<85;i++) {
        int t=dice(seed,i+190,256),h=r-dice(seed,i+314,11);
        int x=cx+h*kas_icos(t)/1024,y=cy+h*kas_isin(t)/1024;
        line(x,y,x+dice(seed,i+153,4),y,W);
    }
}
/* The two street landmarks in each district each have a wide and a detail.
 * Follow a detail from the wide shot without moving the object, lighting
 * or the side Kas stands on. Signs are kept clear of the focal point.
 * The captions follow district order in landmarks.csv and emblems.csv. */
typedef struct {
    int16_t left,top,width;
    int8_t sign_wide,sign_detail;
} Landmark;
static const Landmark landmarks[16]={
    {359,211,441,-1, 1}, /* the floating pass */
    {325, 39,475, 1, 1}, /* cloth and roller */
    {304,206,445,-1, 1}, /* signet and clay */
    {  0,178,488, 1,-1}, /* the wax records */
    {194, 76,470, 1, 1}, /* a tree of salt */
    { 75,168,477, 1,-1}, /* the lever */
    {217, 78,472,-1,-1}, /* the strip of silver */
    {  0,210,450, 1,-1}, /* ticket punch */
    {150,208,452,-1,-1}, /* the upright coin */
    {  0, 26,428,-1,-1}, /* porcelain faces */
    {357,181,443, 1, 1}, /* garden gate */
    {364, 49,436, 1,-1}, /* Kas and the sheets */
    {373,127,427, 1, 1}, /* padlock and key */
    {399,120,401,-1, 1}, /* the room inside the glass */
    { 36, 99,462, 1,-1}, /* the lantern under the bell */
    {163,221,431, 1, 1}  /* tin bucket */
};
/* At the seventeenth address the district emblem turns up with its token.
 * These inspection windows keep the small objects legible in both sizes. */
static const Landmark emblems[16]={
    {209, 63,397, 1,-1}, /* gull's button */
    {177,  0,456, 1, 1}, /* stopper and cloud */
    {216,249,385,-1, 1}, /* pebble on riverbed */
    {158,213,445,-1, 1}, /* needle and record */
    {395,191,405, 1, 1}, /* two seeds */
    {258,113,412, 1, 1}, /* marble at the typewriter */
    { 34,223,425,-1,-1}, /* safety pin on the pillow */
    {231, 23,474,-1, 1}, /* coin slot on the telescope */
    {122,119,425, 1,-1}, /* the two halves */
    {302,208,452, 1, 1}, /* molar in the saucer */
    {195, 29,421,-1, 1}, /* the rose on the bridge */
    {126, 90,510, 1,-1}, /* crumbs under the hare */
    {153, 30,431, 1, 1}, /* iron key and fox */
    {213, 99,437, 1,-1}, /* bead on her fingertip */
    {  0,217,437, 1,-1}, /* nut and bolt */
    {370, 79,430,-1, 1}  /* the wren's rivet */
};
static int paint_view(Page f,int d,int local,int view,int seed,Shot shot)
{
    if(local==1 || local==16){
        const Landmark *l=(local==1?landmarks:emblems)+d;
        int picture=(local==1?121:201)+d;
        if(view)folio(f,picture,l->left,l->top,l->width,0);
        else folio(f,picture,0,0,800,0);
        return view?l->sign_detail:l->sign_wide;
    }
    int p=source(view?shot.near:local?shot.wide:0,d);
    int flip=local!=0 && dice(seed,79,2);
    int a=focus[p-20][0],b=focus[p-20][1];
    int anchor=a>400?524:276;
    int w=view?500+dice(seed,91,139):655+dice(seed,72,129);
    if(local==0&&!view)w=800;

    int left=clip(a-(anchor+dice(seed,3,70)-35)*w/800,800-w);
    int top=clip(b-(180+dice(seed,4,90))*w/800,480-(w*3+4)/5);
    folio(f,p,left,top,w,flip);
    if(p==26)postmark(f,d,seed,left,top,w,flip);
    /* Dust caught at the lip of the light. Keep the centre of a face clear. */
    if(local||view){
        int sx=(flip?799:0),dir=flip?-1:1;
        for(int i=0;i<93;i++){
            int x=sx+dir*dice(seed,367+i,168),y=dice(seed+2,i+72,480);
            if(i%11==0)line(x,y,x+1,y-1,W);
            else kas_px(f,x,y,W);
        }
    }
    int u=800*(a-left)/w;
    if(flip)u=799-u;
    return u>=400?1:-1;
}

static void foreground(Page f,int d,int seed,int side,int style,int view)
{
    int x=side==1?0:799;
    int c=x+side*(109+dice(seed,13,39));
    int y=270+dice(seed,26,74);
    switch(style){
    case HOOK: hook(f,c-side*34,y-5,side,seed);break;
    case ROPE: lead(f,side,41+dice(seed,2,50),2+dice(seed,10,2),seed);break;
    case LIGHT: lamp(f,c,y-36,side,seed);break;
    case GLASS: dial(f,c+side*14,348+dice(seed,7,79),99+dice(seed,31,31),d,seed);break;
    case CURTAIN:drapery(f,side,seed);break;
    case PIER: rail(f,c,355+dice(seed,20,80),side,d,seed);break;
    case POOL: pool(f,382+dice(seed,20,50),seed);break;
    case BOOK: ledger(f,c,361+dice(seed,1,29),side,d,seed);break;
    case SEAL: {
        int r=(view?78:52)+dice(seed,15,24);
        links(f,c,y-r+10,9,seed);
        crest(f,d,c,y,r,seed);
        break;
    }
    default:break;
    }
}
void draw_district(uint8_t *fb,int district,int local,int view,int found,int chalk)
{
    Page f=fb;
    if((unsigned)district>=16 || (unsigned)local>=31){kas_clear(f,B);return;}
    int seed=31*district+local;
    Shot shot=shots[(local+11*district)%31];
    int side=paint_view(f,district,local,view,seed,shot);
    int style=(local==1 || local==16)?OPEN:view?shot.prop:local?shot.frame:OPEN;
    int copper=(local==5||local==21||local==30);
    foreground(f,district,seed,side,style,view);
    int z=view?4:3,w=z*36+38;
    int x=side==1?20:779-w;
    int y=16+dice(seed,17,26);
    if(copper)recess(f,x+w/2,y+117,found,seed);
    address(f,district,local,x,y,z);
    if(chalk){
        int a=x+w/2,b=y+(copper?212:109);
        for(int j=-1;j<=1;j+=2)pen(a-29,b+28*j,a+30,b-31*j,12,B);
        for(int j=-1;j<=1;j+=2) {
            taper(a-29,b+28*j,a+30,b-31*j,5,3,W);
            line(a-31,b+30*j,a+27,b-25*j,W);
            line(a-25,b+33*j,a+34,b-31*j,W);
        }
    }
}
