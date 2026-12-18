#include "folio.h"
/* Freestanding, 800 x 480, row-major MSB first, 1 = ink. */
#include "game.h"
#include "section.h"
#include "draw.h"
#include "font.h"

void draw_place(uint8_t *,int,int,int,int,int);
void draw_bridges(uint8_t *);
void draw_berths(uint8_t *);
void draw_tidechart(uint8_t *);
void draw_wire(uint8_t *,int,int,int,int);
void draw_district(uint8_t *,int,int,int,int,int);
void draw_night(uint8_t *,int,int,int,int,int,int,int,int);
void draw_lock(uint8_t *,int,int,int,int);
static uint8_t ink[INK_SIZE], fb[KAS_FB_BYTES];
uint8_t *plates_buf(void) { return ink; }
static void plate(int n){folio(fb,n,0,0,800,0);}
static void lettering(int x,int y,const char *s,int scale,int color){
    kas_text(fb,x,y,s,-1,scale,color,KAS_TEXT_PLAIN,9);
}
static void label(int x,int y,const char *s){
    int len=kas_text_width(s,-1,2);
    kas_rect_fill(fb,x-6,y-2,x+len+6,y+21,1);
    lettering(x,y,s,2,0);
}
/* A turn of the crank changes the scatter of the peas over her head. */
static void roof(const wh_world *w){
    plate(71);
    for(int i=0;i<49;i++){
        unsigned k=kas_hash2(w->minute,i);
        int x=194+k%587,y=9+(k>>12)%114,r=2+y/49;
        kas_line_taper(fb,x-4,y-4-r*3,x,y,1,r,0);
        kas_disc(fb,x,y,r+1,1);kas_disc(fb,x-1,y-2,r-1,0);
    }
    label(25,436,"I STILL LIKE THE RAIN.");
}
/* The six points on the actual slip are repeated at finger scale. The
 * missing corner shows which end faces the reader. */
static void punches(void){
    const int code=readout(53,0),done=readout(52,0);
    kas_rect_fill(fb,240,390,560,464,1);
    kas_rect_fill(fb,244,394,556,460,0);
    for(int y=0;y<20;y++)kas_hspan(fb,244,264-y,394+y,1);
    for(int i=0;i<3;i++){
        int x=303+98*i,n=code/(i==0?100:i==1?10:1)%10;
        if(i)kas_line_dash(fb,x-49,399,x-49,456,4,5,1);
        for(int j=0;j<n;j++)kas_disc(fb,x+22*j-11*(n-1),424,8,1);
        if(i<done)kas_line_thick(fb,x-30,447,x+30,447,4,1);
    }
}
static void wall(const wh_world *w,int v){
    unsigned f=FLAGS(w);
    if(f&HOME){
        int stage=readout(51,0);
        if(!v && readout(57,0)){
            if(readout(57,0)==5)draw_bridges(fb);
            else plate(readout(63,0));
            return;
        }
        if(v==0 && stage){
            plate(108+stage);
            if(stage==4)punches();
            return;
        }
        if(v==1 && readout(56,0)>=105){plate(readout(56,0));return;}
        if(v==2 && (f&ROOF)){roof(w);return;}
        plate(12);
        if(v==1) plate(1);
        if(v==2) plate(76);
        if(v==3) plate(78);
        if(v==4) plate(86);
        if(plate_count(w)==48)label(545,14,"RAIN ON THE ROOF");
    }else if(f&RETURNING) plate(11);
    else if(w->state[0].water&&v==3)plate(2);
    else{
        if(v==1 && (f&NEVER) && w->minute%1440>=134 && w->minute%1440<240 && !(f&(KEPT|SAW)))plate(4);
        else if(v==1)plate(1);
        else if(v==2)plate(76);
        else if(v==3)plate(78);
        else if(v==4)plate(3);
        else plate(0);
        if(v==2){
            /* Tallies count earlier visits. */
            for(int i=0;i<w->state[0].memory-2&&i<25;i++){
                int x=227+13*i+(i/5)*9;
                if(i%5==4)kas_line_thick(fb,x-59,91,x-1,54,3,1);
                else kas_line_thick(fb,x,52,x+3,94,3,1);
            }
        }
        if(v==3 && (f&TAG))label(330,245,"H3");
        if((f&CLEARED) && v==0)kas_line_dash(fb,198,398,695,398,5,6,0);
        if(w->state[0].water && v!=2){
            for(int y=405;y<480;y++){
                kas_hspan(fb,0,799,y,1);
                for(int x=(int)(kas_hash2(y,8)%53);x<800;x+=59){
                    unsigned k=kas_hash2(x,y);
                    if(k%9<2)kas_hspan(fb,x,x+2+(int)(k%40),y,0);
                }
            }
            label(36,436,"FLOOR  /  80 MM");
        }
    }
}
/* The discarded repair instructions are riveted to the near railing.
 * The true crossing diagram remains legible on its separate full plate. */
static void repair(void){
    plate(220);
    kas_rect_fill(fb,32,99,310,446,1);
    kas_rect(fb,35,102,307,443,0);
    kas_rect(fb,41,108,300,437,0);
    const uint8_t *s=ink+5*KAS_FB_BYTES;
    for(int y=0;y<315;y++)for(int x=0;x<245;x++)
        kas_px(fb,50+x,119+y,kas_px_get(s,x+9,y+89));
    for(int j=0;j<4;j++){
        int a=43+(j%2)*255,b=112+(j/2)*319;
        kas_disc(fb,a,b,6,1);kas_circle(fb,a,b,4,0);
        kas_line(fb,a-3,b+2,a+3,b-2,0);
    }
    label(406,414,"FOLLOW THE BANDS.");
}
/* A white routing diagram on a glass door. The reflected pipes fade
 * out beneath the lettering. Keep all paths and crossings at 1:1. */
static void routing_glass(void){
    const uint8_t *p=ink+5*KAS_FB_BYTES;
    plate(70);
    for(int y=0;y<480;++y)for(int x=0;x<800;++x){
        int k=kas_px_get(p,x,y);
        int fixed=x<252 || (y>=302 && y<363 && x<686) ||
                  (x>270 && x<700 && y>409) || (x>=690 && y<80) ||
                  (y>=77 && y<=140 && x>309 && x<747);
        if(k && !fixed && !kas_px_get(fb,x,y)){
            int pattern=(x+y*2)%9;
            if(pattern<3 && x>273){
                int open=1;
                for(int j=-4;j<=4 && open;j++)
                    for(int i=-4;i<=4;i++)
                        if(!kas_px_get(p,x+i,y+j)){open=0;break;}
                if(open)k=0;
            }
        }
        kas_px(fb,x,y,k);
    }
    /* Channel steel, riveted enamel and a battered maker's plate. */
    kas_rect(fb,10,92,253,311,0);
    kas_rect(fb,13,95,250,308,0);
    for(int j=0;j<4;j++){
        int x=j%2?241:23,y=j<2?105:299;
        kas_disc(fb,x,y,6,1);kas_circle(fb,x,y,4,0);
        kas_line(fb,x-2,y+2,x+2,y-2,0);
    }
    for(int j=0;j<2;j++){
        int a=j?273:257;
        kas_rect_fill(fb,a,0,a+2,479,0);
        kas_line(fb,a+5,0,a+5,479,0);
    }
    for(int j=0;j<7;j++){
        int y=24+71*j;
        kas_disc(fb,266,y,9,1);kas_circle(fb,266,y,7,0);
        kas_arc(fb,266,y,5,41,141,2,0);
        kas_line(fb,263,y+2,269,y-2,0);
    }
    for(int j=0;j<4;j++){
        int x=350+110*j;
        kas_circle(fb,x,111,28,0);
        kas_arc(fb,x,111,30,34,102,2,0);
        kas_circle(fb,x,111,8,1);
        kas_disc(fb,x,111,6,0);
        kas_disc(fb,x,111,4,1);
        kas_line(fb,x-3,113,x+3,109,0);
    }
    kas_rect(fb,288,302,681,358,0);
    kas_line_taper(fb,20,407,199,401,2,1,0);
    kas_line_taper(fb,66,410,166,403,1,3,0);
    kas_line_taper(fb,135,406,180,405,2,1,0);
}
#include "return.inc"
static int seen_room(int r,int c){
    return r>=0&&r<512&&c>=0&&c<4&&readout(30,r)>0&&!(FLAGS(current())&CLOSED)&&!readout(154,0)&&!(r==0&&readout(150,0)==5);
}
uint8_t *round_frame(int i,int who,int camera){
    if((unsigned)who>1||(unsigned)camera>=4||!round_begin(i))return 0;
    int r=who?readout(283,0):readout(0,0);
    if((unsigned)r>=2048||(r==0&&readout(150,0)==5)){memory_end();return 0;}
    draw_section(fb,r,camera);
    memory_end();return fb;
}
uint8_t *view_place(int r,int c){
    if((unsigned)r>=2048||(unsigned)c>=4||!readout(230,0)||(r==0&&readout(150,0)==5))return 0;
    draw_section(fb,r,c);
    return fb;
}
uint8_t *section_frame(int r,int c){
    if(!seen_room(r,c))return 0;
    draw_section(fb,r,c);
    return fb;
}
uint8_t *window_frame(int r,int c){
    if(!seen_room(r,c)||(r!=0&&r!=4))return 0;
    plate(readout(108,r)+c);
    return fb;
}
uint8_t *mouse_frame(int i,int camera){
    if(camera<0||camera>3||episode(i,74)<0||!memory_begin(i))return 0;
    draw_section(fb,readout(202,0),camera);
    memory_end();return fb;
}
uint8_t *life_frame(int i,int camera){
    if(camera<0||camera>4||!memory_begin(i))return 0;
    int r=current()->kasandra.room;
    if(camera==4)plate(episode(i,29));else draw_section(fb,r,camera);
    memory_end();return fb;
}
static void room(const wh_world *w){
    int lens=readout(99,0);
    if(lens==13){
        int image=readout(141,0);
        if(image>=0)plate(image);
        else draw_section(fb,w->kasandra.room,0);
        return;
    }
    if(lens>0){
        if(lens<=4)draw_section(fb,w->kasandra.room,lens-1);
        else if(lens<=8)window_frame(w->kasandra.room,lens-5);
        else plate(297+lens-9);
        return;
    }
    int r=w->kasandra.room;
    const wh_room_state *s=&w->state[r];
    int v=s->view;
    if(!r && !v && readout(81,0)){
        if(readout(81,0)==4)draw_table(fb);
        else plate(readout(85,0));
        return;
    }
    const int where=readout(79,0),story=readout(67,0),image=readout(74,0);
    if(story==6 && !v && r==readout(78,0)){draw_berths(fb);return;}
    if(image>=0){
        plate(image);
        if(where && image>=241){
            /* Water mark at the left edge. The inspection view is clear
             * of the gauge. The route map uses the same tide clock. */
            if(!v){
                char tag[]="R00-24";
                tag[1]=(char)('0'+where/10);tag[2]=(char)('0'+where%10);
                label(22,16,tag);
                if(story>=3){
                    int hi=readout(70,0);
                    kas_rect_fill(fb,17,319,45,461,1);
                    kas_rect(fb,20,322,42,458,0);
                    for(int i=0;i<9;i++)kas_hspan(fb,23,29+(i%2?0:5),332+14*i,0);
                    int y=hi?345:430;
                    kas_line_thick(fb,21,y,43,y,5,0);
                    for(int i=0;i<10;i++)kas_hspan(fb,44+i,55,y-i/2,0);
                    label(60,429,hi?"HIGH":"LOW");
                }
            }
            if(s->object_bits&CHALK){
                kas_disc(fb,754,44,24,1);
                kas_line_thick(fb,742,30,765,61,3,0);
                kas_line_thick(fb,739,57,769,34,3,0);
            }
        }
        return;
    }
    if(r>=512){
        int d=(r-512)/96;
        draw_night(fb,d,((r-512)/32)%3,(r-512)%32,v,!!(s->object_bits&CHALK),
                   night_stamp(r),!!(s->object_bits&TICKET),night_solved(w,d));
        traces(fb,r,v,(int)s->memory-2,readout(14,0)/1440,s->object_bits);
        return;
    }
    if(r>=16){
        draw_district(fb,(r-16)/31,(r-16)%31,v,s->object_bits&FOUND,s->object_bits&CHALK);
        traces(fb,r,v,(int)s->memory-2,readout(14,0)/1440,s->object_bits);
        return;
    }
    switch(r){
    case 0: wall(w,v);break;
    case 1:
        if(v==1)plate(74);
        else if(v==2)routing_glass();
        else if(v==3)repair();
        else plate(70);
        if(FLAGS(w)&HOME)label(24,427,"04 / WARM");
        else if(FLAGS(w)&FLOOD)label(24,427,"04 / SHUT");
        break;
    case 3:
        if(v==1)plate(79);
        else if(v==2)plate(88);
        else plate((FLAGS(w)&SIGNAL)?225:6);
        if(FLAGS(w)&SIGNAL)for(int k=0;k<3;k++)kas_disc(fb,646+38*k,423,10,0);
        break;
    case 5:
        if(v==0)plate(7);
        if(v==1)plate(83);
        if(v==2){plate(80);label(43,412,"DRAWER 08");}
        if(v==3)plate(8);
        if(v==4){plate(217);label(45,401,"DRAWER 10");}
        break;
    case 7:
        if(v==0)plate(10);
        if(v==1)plate(218);
        if(v==2)plate(87);
        break;
    case 12:
        if(v==0)plate(9);
        if(v==1)plate(219);
        if(v==2)plate((FLAGS(w)&KITCHEN)?226:85);
        break;
    default:
        draw_place(fb,r,v,r==10?w->state[4].water:s->water,s->power,(int)FLAGS(w));
    }
}
#include "paper.inc"
#include "key_ink.inc"
#include "diorama.inc"
#include "thinking.inc"
#include "sill.inc"
#include "longportrait.inc"
uint8_t *frame(int mode){
    const wh_world *w=current();
    if(FLAGS(w)&CLOSED)kas_clear(fb,1);
    else if(readout(154,0))plate(318);
    else if(mode>=58&&mode<=61&&readout(430,0)==1){
        int n=readout(431,0),season=n?year_step(n-1,15)&3:0;
        int day=readout(432,0),seed=readout(443,0),mask=readout(434,0);
        if(mode<60)yr_sill(fb,mode-58,day,season,seed,mask);
        else yr_portrait(fb,mode-60,day,season,seed,mask);
    }
    else if(mode>=52&&mode<=57&&readout(360,0)==1){
        int stage=readout(362,0),seed=readout(363,0);
        if(mode>=55)il_think(fb,mode-55,stage,seed);
        else if(mode==54&&readout(372,0))il_model(fb,2,readout(372,0)==2?6:5,seed);
        else il_model(fb,mode==53&&stage==6?1:0,stage,seed);
    }
    else if(mode>=47&&mode<=51&&readout(340,0))key_ink(mode-47);
    else if(mode>=43&&mode<=46&&view_place(w->kasandra.room,mode-43))return fb;
    else if(mode>=39&&mode<=42&&readout(201,0)==1){
        draw_section(fb,readout(202,0),mode-39);return fb;
    }
    else if(mode==38&&readout(120,0)&&readout(141,0)>=0)plate(readout(141,0));
    else if(mode>=200 && mode<200+INK_SIZE/KAS_FB_BYTES)plate(mode-200);
    else if(mode>=30&&mode<=33&&section_frame(w->kasandra.room,mode-30))return fb;
    else if(mode>=34&&mode<=37&&window_frame(w->kasandra.room,mode-34))return fb;
    else if(mode==1)chart(w);
    else if(mode==2)pocket(w);
    else if(mode==3 && FLAGS(w)&RECORD)plate(14);
    else if(mode==4 && FLAGS(w)&HOME)survey(w);
    else if(mode==6)draw_lock(fb,letter_count(w),readout(46,0),readout(47,0),readout(48,0));
    else if(mode==7)postal_map(w);
    else if(mode==9 && readout(67,0)>=3)draw_tidechart(fb);
    else if(mode==17 && readout(81,0)>=4)draw_table(fb);
    else if(mode==16 && readout(67,0)>=5)draw_berths(fb);
    else if(mode==8 && readout(57,0)>=4)draw_bridges(fb);
    else if(mode>=100&&mode<148){
        int a=mode-100;
        draw_night(fb,a/3,a%3,0,0,0,0,0,0);
    }
    else if(mode==5)draw_wire(fb,readout(13,0),readout(15,0),!!w->state[0].water,
                             !!(FLAGS(w)&SAW) || w->observer.intrusion>=10);
    else if(mode>=10 && mode<=10+readout(13,0))
        draw_wire(fb,mode-10,0,!!w->state[0].water,!!(FLAGS(w)&SAW)||w->observer.intrusion>=10);
    else room(w);
    return fb;
}

/* The early 416 x 240 format. Keep the aspect ratio by leaving eight
 * ink columns at each end. Use the area of the four source dots and a
 * small ordered screen. No resampling by the CSS or the image decoder. */
static uint8_t small[SMALL_BYTES];
static uint8_t *reduce_panel(const uint8_t *src){
    /* Dynamic sections are screened once at their final resolution.
     * Consume the request even on a rejected camera or missing stop. */
    int ready=section_ready();
    if(!src)return 0;
    if(ready)return small;
    static const uint8_t level[2][2]={{0,2},{3,1}};
    for(int y=0;y<240;y++){
        uint8_t *row=small+52*y;
        row[0]=row[51]=255;
        for(int col=0;col<50;col++){
            unsigned out=0;
            for(int bit=0;bit<8;bit++){
                int x=col*8+bit;
                int i=200*y+x/4, shift=6-2*(x%4);
                unsigned a=src[i]>>shift,b=src[i+100]>>shift;
                unsigned dots=(a&1)+((a>>1)&1)+(b&1)+((b>>1)&1);
                out=(out<<1)|(dots>level[y&1][x&1]);
            }
            row[1+col]=(uint8_t)out;
        }
    }
    return small;
}
uint8_t *year_frame(int i,int who,int camera){
    if((unsigned)who>2||(unsigned)camera>=4||!year_begin(i))return 0;
    uint8_t *p=0;
    if(who==2)p=frame(58+camera);
    else {
        int r=who?readout(283,0):readout(0,0);
        if((unsigned)r<2048&&(r||readout(150,0)!=5)){draw_section(fb,r,camera);p=fb;}
    }
    memory_end();return p;
}
uint8_t *small_year_frame(int i,int who,int camera){
    section_panel(small);return reduce_panel(year_frame(i,who,camera));
}
uint8_t *small_round_frame(int i,int who,int camera){
    section_panel(small);return reduce_panel(round_frame(i,who,camera));
}
uint8_t *inner_frame(int i,int mode){
    if(mode<52||mode>57||round_step(i,32)<0||!round_begin(i))return 0;
    uint8_t *result=readout(360,0)==1?frame(mode):0;
    memory_end();return result;
}
uint8_t *small_place(int r,int c){section_panel(small);return reduce_panel(view_place(r,c));}
uint8_t *small_frame(int mode){section_panel(small);return reduce_panel(frame(mode));}
uint8_t *small_section_frame(int r,int camera){section_panel(small);return reduce_panel(section_frame(r,camera));}
