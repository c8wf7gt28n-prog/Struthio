/* Fixed cameras in the annexes. Each shot is drawn into the caller's
 * packed canvas. The wet floor reuses rows above its tide line. */
#include "draw.h"
#include "folio.h"
#include "game.h"
#include "font.h"

typedef uint8_t *Paper;
enum { W = KAS_PAPER, B = KAS_INK, SHADE = KAS_PAT(KAS_PAT_GREY,50),
       LIGHT = KAS_PAT(KAS_PAT_GREY,15), MID = KAS_PAT(KAS_PAT_GREY,33),
       SOOT = KAS_PAT_DARK, MARL = KAS_PAT(KAS_PAT_CONCRETE,20) };

/* Compact notation for the path coordinates below. */
#define box(...) kas_rect_fill(f,__VA_ARGS__)
#define frame(...) kas_rect(f,__VA_ARGS__)
#define line(...) kas_line(f,__VA_ARGS__)
#define pen(...) kas_line_thick(f,__VA_ARGS__)
#define dot(...) kas_disc(f,__VA_ARGS__)
#define arc(...) kas_arc(f,__VA_ARGS__)
#define quad(p,a,b,c,d,e,g,h,j) do { \
    const kas_pt vtx[] = {{a,b},{c,d},{e,g},{h,j}}; \
    kas_poly_fill(f,vtx,4,p); } while (0)
#define paint(x,y,s,c,m) kas_text(f,x,y,s,-1,m,c,KAS_TEXT_STENCIL,19)
#define chalk(x,y,s,m) kas_text(f,x,y,s,-1,m,W,KAS_TEXT_HAND,107)

static int grain(int a, int b, int n)
{
    return (int)(kas_hash2(a,b) % (unsigned)n);
}

static void rivet(Paper f,int x,int y,int r)
{
    dot(x,y,r+2,B);
    dot(x-1,y-1,r,W);
    dot(x,y,r-1,B);
    line(x-r/2,y-r/2,x+r/2,y+r/2,W);
}

static void enamel(Paper f,int x,int y,const char *s,int scale)
{
    int w=kas_text_width(s,-1,scale)+40, h=10*scale+8;
    box(x-4,y-4,x+w+4,y+h+6,B);
    box(x,y,x+w,y+h,MARL);
    frame(x+2,y+2,x+w-2,y+h-2,B);
    paint(x+20,y+4,s,B,scale);
    rivet(f,x+9,y+h/2,3);
    rivet(f,x+w-9,y+h/2,3);
}

static void pool(Paper f,int y0,int seed)
{
    for(int y=y0;y<480;y++) {
        int h=y-y0;
        int yr=y0-1-(h*3/2+grain(y,seed,9));
        int dx=grain(y/2,seed,9+h/2)-4-h/4;
        for(int x=0;x<800;x++) {
            int sx=x+dx;
            int black=(sx<0 || sx>=800 || yr<0 || kas_px_get(f,sx,yr));
            if(grain(x/16,y,19)<5) black=1;
            kas_px(f,x,y,black);
        }
    }
    for(int i=0;i<200;i++) {
        int x=grain(i,seed,800),y=y0+grain(i,803,480-y0);
        line(x,y,x+grain(y,i,37),y,i%5==0?W:B);
    }
    kas_line_dash(f,0,y0,799,y0,26,9,W);
}


/* The labels are physical objects in the foreground. Field positions are
 * normalized to an 800 wide print, with room for the second exposure. */
static void slip(Paper f,int x,int y,const char *id,const char *a,const char *b){
    quad(B,x-7,y-7,x+234,y-9,x+242,y+153,x-4,y+165);
    quad(MARL,x,y,x+228,y-3,x+232,y+143,x+3,y+156);
    for(int i=8;i<225;i+=12)dot(x+i,y+139-i/24,3,B);
    for(int i=0;i<10;i++)line(x+7,y+8+i*3,x+14+grain(i,y,13),y+6+i*3,B);
    paint(x+39,y+8,id,B,3);
    pen(x+11,y+45,x+217,y+42,3,B);
    paint(x+19,y+53,a,B,2);
    paint(x+19,y+95,b,B,2);
    for(int i=0;i<2;i++)line(x+18,y+78+i*44,x+208,y+75+i*44,B);
    rivet(f,x+201,y+15,8);
}
static void light(Paper f,int x,int y,int on){
    dot(x,y,20,B);arc(x,y,16,10,236,2,W);
    dot(x,y,11,on?W:SOOT);dot(x-5,y-4,3,W);
    if(on)for(int i=0;i<8;i++) {
        int u=kas_icos(i*32),v=kas_isin(i*32);
        pen(x+u/46,y+v/46,x+u/35,y+v/35,5,B);
        pen(x+u/46,y+v/46,x+u/35,y+v/35,2,W);
    }
}
static void glints(Paper f,int x,int y,int n){
    for(int k=0;k<n;k++){
        int u=grain(k,x,214)-107,v=grain(k,y,292);
        dot(x+u-v/4,y+v,k%8?1:2,W);
    }
}
static void arrow(Paper f,int x,int y,int dir){
    for(int j=0;j<3;j++){
        int h=x+29*j*dir;
        for(int i=0;i<2;i++){
            int ink=i?W:B,w=i?4:12;
            pen(h,y-13,h+15*dir,y,w,ink);pen(h,y+13,h+15*dir,y,w,ink);
        }
    }
}
static void film(Paper f,int id){folio(f,id,0,0,800,0);}
void draw_place(uint8_t *fb,int room,int view,int water,int power,int flags)
{
    Paper f=fb;
    /* A drained channel still shows the tide line. Read these marks from
     * the selected turn, so looking back restores the flooded camera. */
    int drained=(flags&CLEARED) && !water;
    switch(room){
    case 2:
        film(f,view==1?77:view==2?81:drained?223:60);
        if(water)pool(f,view==1?369:415,2);
        if(view==2){
            kas_line_thick(f,507,395,755,395,47,B);
            chalk(538,376,"M I R A",4);pen(517,395,731,391,3,B);
        }else if(!view)enamel(f,604,25,"B5-03",3);
        break;
    case 4:
        if(!view){
            film(f,drained?221:61);
            if(water)pool(f,352,11);
            enamel(f,28,31,"B6-04",3);
        }else if(view==1){
            film(f,82);
            if(water) pool(f,416,6);
        }else{
            film(f,163);
            if(water)pool(f,350,12);
            enamel(f,578,362,"B6-07",4);arrow(f,541,387,-1);
        }
        break;
    case 6:
        if(!view)film(f,(flags&EYE)?227:62);
        else if(view==1)film(f,73);
        else film(f,168);
        if(!view)enamel(f,592,395,"A4-09",3);
        else if(view==1)enamel(f,69,356,"09-K",4);
        if(flags&HOME)enamel(f,28,30,"CLOSED",3);
        else if(power)light(f,57,53,!!(flags&EYE));
        break;
    case 8:
        film(f,view?84:63);
        if(!view){
            enamel(f,22,410,"D1-04",3);
            enamel(f,631,410,"B5-11",3);
        }
        break;
    case 9:
        if(!view){film(f,64);enamel(f,620,420,"B5-09",3);}
        else if(view==1){
            film(f,161);
            enamel(f,47,389,"B4-17",4);
            if(flags&FUSE)enamel(f,534,31,flags&LIFT?"IN LIFT":"09 / OUT",3);
        }else{
            /* The empty spring clips retain the outline of the fuse in dust. */
            film(f,(flags&FUSE)?162:72);
            enamel(f,635,38,"09",5);
        }
        break;
    case 10:
        if(!view)film(f,drained?222:65);
        if(view==1)film(f,(flags&CLEARED)?33:224);
        if(view==2)film(f,164);
        if(water)pool(f,view?427:352,2);
        if(!view)enamel(f,617,33,"B6-07",3);
        if(view==2){
            for(int i=0;i<4;i++){
                char h[]={'H',(char)('1'+i),0};
                enamel(f,626,37+i*108,h,4);
                if(i==2 && (flags&CLEARED))light(f,584,61+i*108,1);
            }
        }
        break;
    case 11:
        if(!view){
            film(f,66);
            enamel(f,23,23,"C3-01",3);
            light(f,206,41,power);
        }else if(view==1){
            film(f,165);glints(f,564,34,power?130:29);
        }else{
            film(f,166);slip(f,474,291,"DISPATCH","NAME","WEIGHT");
        }
        break;
    case 13:
        if(!view){film(f,67);enamel(f,25,410,"A4-01",3);}
        else if(view==1){
            film(f,(flags&LENS)?228:75);
            if(flags&LENS)enamel(f,622,393,"09-K",4);
        }
        else{
            film(f,167);
            slip(f,545,242,"09-K","MOUNT","A4-09");
            for(int i=0;i<3;i++)kas_ellipse(f,686+i*29,298,16,34,B);
            arrow(f,602,434,1);
        }
        break;
    case 14:
        film(f,view?169:68);
        if(!view)enamel(f,27,24,"D2-01",3);else enamel(f,25,387,"A4-09",4);
        break;
    case 15:
        if(!view)film(f,69);
        else if(view==1){
            film(f,(flags&LIFT)?171:170);
            enamel(f,571,324,"09",6);light(f,731,358,power);
        }else{
            film(f,172);
            slip(f,39,265,"FEED 09","B5-09","B4-17");arrow(f,181,341,1);
        }
        if(!view)enamel(f,38,382,"B4-17",3);
        break;
    default:kas_clear(f,B);break;
    }
}
