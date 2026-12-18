/* Living Engravings · the visible surface is the only geometry buffer.
 * Pass 1 has already placed objects and the matte. The projector uses the
 * same bays as wall(), even for light entering through the removed walls. */
static struct {
    int style,dx,dy,side,strength,skylight;
    /* 0 opaque, 1 arch, 2 circular, 3 flat, 4 slats */
    uint8_t pane[4][3];
} sun;
static void set_exposure(int style){
    sun.style=style;
    sun.dx=day.active?day.beamx:5;
    sun.dy=day.active?day.beamy:3;
    sun.side=angle==0?sun.dx+sun.dy:angle==1?sun.dy-sun.dx:
             angle==2?-sun.dx-sun.dy:sun.dx-sun.dy;
    sun.strength=day.active?(day.sun?hi(4,16-3*day.sky):3):11;
    sun.skylight=day.active&&day.sun!=0;
    for(int w=0;w<4;w++)for(int i=0;i<3;i++){
        int n=1000+500*w+77*i;
        sun.pane[w][i]=bay_kind(w,i)!=GLAZING?0:
            style==2||(style==0&&roll(n,3)==1)?2:
            style==1?3:style==3&&!roll(n+2,3)?4:1;
    }
}
/* Evaluate the lead, spokes and louvres in wall coordinates. Return the
 * fraction of open sky in sixteenths with a narrow penumbra at the edge. */
static int transmission(int w,int t,int h){
    if(t<16||t>303||h<26||h>119)return 0;
    int k=(t-16)/96,form=sun.pane[w][k];
    if(!form)return 0;
    int x=pos(t-64-96*k);
    if(form==2){
        int y=pos(h-74),r=x*x+y*y;
        if(r>=36*36)return 0;
        int spoke=lo(lo(x,y),lo(pos(x-y),lo(pos(5*x-2*y),pos(5*y-2*x))/4));
        return lo(cap((36*36-r)/17),lo(16,5+4*spoke));
    }
    if(x>33)return 0;
    if(h>85&&form!=3)return cap((1089-x*x-square(h-85))/13);
    int gap=lo(x%16,16-x%16);
    int rail=form==4?pos((h+2)%6-3):pos((h+2)%18-9);
    return lo(cap(4*lo(h-26,34-x)),lo(16,4+lo(gap,rail)*5));
}
/* Intersect a ray towards the sky with the first wall it touches.
 * dx,dy are horizontal travel per RAY_RISE units of vertical descent. */
static int daylight(int a,int b,int z){
    if(z<0||z>119||a<1||a>=320||b<1||b>=320)return 0;
    int x=sun.dx,y=sun.dy,u=x<0?320-a:a,v=y<0?320-b:b;
    int w,t,h;
    if(x&&(!y||u*pos(y)<=v*pos(x))){
        w=x>0?3:1;
        int k=b-u*y/pos(x);
        t=w==3?320-k:k;h=z+RAY_RISE*u/pos(x);
    }else if(y){
        w=y>0?0:2;
        int k=a-v*x/pos(y);
        t=w==0?k:320-k;h=z+RAY_RISE*v/pos(y);
    }else return 0;
    return transmission(w,t,h)*sun.strength/16;
}
/* A 1-bit figure stencil travels through the outgoing framebuffer. Only
 * the previous and current stencil rows survive their replacement by ink. */
static uint8_t band[2][100];
static int actor_at(const uint8_t *row,int x){
    return !(row[x>>3]&(128>>(x&7)));
}
static int silhouette(int x,int y){
    const uint8_t *row=band[y&1];
    if(!x||x>=799||!y||y>=479)return 1;
    return !actor_at(row,x-1)||!actor_at(row,x+1)||
        !actor_at(band[(y-1)&1],x)||!actor_at(matte+(y+1)*100,x);
}
/* Screen-space cavity estimate. Do not outline blind relief in white.
 * Four axial rays test the near lip at one dot and blockage at three. */
static int relief(int v,int x,int y,int d,int dist,int z,int raw){
    static const int8_t dx[4]={-1,1,0,0},dy[4]={0,0,-1,1};
    if(x<3||x>796||y<3||y>476)return v;
    int lit=0,dark=0,occlusion=0;
    for(int k=0;k<4;k++){
        int other=depth[y+dy[k]][x+dx[k]];
        int grad=d-(other>>5);
        if(grad>36&&pos(raw-(other&31))<9){
            int dot=sun.side*dx[k]-8*dy[k];
            if(dot>0)lit=hi(lit,dot);
            else dark=1;
        }
        if((depth[y+dy[k]*3][x+dx[k]*3]>>5)>d+45)occlusion++;
    }
    if(z>=0&&z<126)v-=occlusion;
    if(dark&&v>=4&&v<14)v-=3;
    if(lit&&v<12)v+=dist>15?6+lit/5:4;
    return cap(v);
}
static int plate_tone(int v,int x,int y,Point p,int d,int dist,int wet,int on,int actor){
    int a=p.x,b=p.y,z=p.z,raw=depth[y][x]&31;
    if(actor&&!wet){
        if(z>3&&silhouette(x,y)&&v<11)return 16;
        return raw>=9?hi(cap(v),15):raw<4?0:cap(v+2);
    }
    if(raw>16)return 16; /* the pinholes in the tin sky */
    int ray=daylight(a,b,z);
    int gain=on?11:14;
    if(dist<24&&z>0)gain-=2;
    if(dist>20&&z<3)gain--;
    if(wet){
        int f=cap(v)*(gain+1+ray/2)/16;
        if(f<5)f=(f*3+2)/4;
        if(f>8&&ray>10)f=16;
        return cap(f);
    }
    /* Warm pools have local reach even when the horizon is dark. */
    if(on&&z<90&&a>90&&b<164){
        int s=square(a-208)+square(b-45);
        gain+=hi(0,6-s/1600);
    }
    if(lamp&&z<74)gain+=hi(0,7-(square(a-stool_x())+square(b-249))/660);
    if(lit_stand)gain+=hi(0,7-(square(a-44)+square(b-91)+square(z-65))/1460);
    v=cap(v);
    if(v>0&&v<16)v=cap(v+(v-8)/3);
    if(z>8&&dist>24&&v>=14)gain+=2;
    /* Nickel highlights on vertical fixtures and the working faces of
     * furniture retain detail in a dark corner. */
    if(z>8&&z<119&&dist>19&&raw>=10&&raw<=14)gain+=2;
    int mx=lo(20,gain+ray*11/16);
    if(dist<16&&z>120)mx=lo(11,mx);
    if(z<0)mx=11;
    if(z>130&&dist<24&&v>=12)mx=lo(16,mx+3);
    if(z>=12&&z<=120&&v>=14&&dist<24)mx=lo(16,mx+2);
    if(v>=15&&dist>14)mx=hi(15,mx);
    v=v*mx/16;
    /* Window glass and the exposed edge of riveted steel. Grain stays
     * on the wood, even when the screen is redrawn from the other end. */
    if(z>25&&z<118&&dist>=1&&dist<13){
        int w=dist==a?3:dist==b?0:dist==320-a?1:2;
        int t=w==0?a:w==1?b:w==2?320-a:320-b;
        if(transmission(w,t,z)&&raw>5){
            v+=sun.skylight?2:1;
            if((t*2+z+seed%121)%87<5)v+=3;
        }
    }else if(z>=-1&&z<4&&dist>20&&raw>4){
        if(sun.style==3){
            int grain=(b*5+a/22+(a/52+b/16)%3)%17;
            v+=grain==0?2:grain==1?-2:0;
        }else if(sun.style==0&&ray>2){
            int seam=(2*a+b)%64;
            if(seam<6)v+=4;
        }else if(sun.style==2&&ray>6&&((a^b)&16))v++;
    }
    return relief(cap(v),x,y,d,dist,z,raw);
}
/* Half resolution is a separate exposure, not a scan of the print.
 * No extra full-frame luminance or depth buffers. */
static uint8_t *panel;
static int ready;
static uint8_t paper[2][WIDTH];
void section_panel(uint8_t *target){panel=target;ready=0;}
int section_ready(void){
    int done=ready;
    ready=0;panel=0;return done;
}
static const uint8_t screen4[4][4]={{0,8,2,10},{12,4,14,6},{3,11,1,9},{15,7,13,5}};
static void panel_line(int y){
    int j=y/2;
    uint8_t *dst=panel+j*52;
    dst[0]=dst[51]=255;
    for(int i=0;i<400;i++){
        int sum=0,low=16,high=0,moving=0;
        for(int k=0;k<4;k++){
            int t=paper[k>>1][2*i+(k&1)];
            moving|=t&32;
            t&=31;sum+=t;low=lo(low,t);high=hi(high,t);
        }
        int threshold=screen4[j&3][i&3]*4+2;
        if(high-low>8)threshold=(threshold+32)/2;
        if(moving&&high>=15&&low<5&&sum>12)threshold=lo(threshold,16);
        if(!(i&7))dst[1+i/8]=0;
        if(sum<=threshold)dst[1+i/8]|=128>>(i&7);
    }
}
static void panel_legend(uint8_t *fb,int r){
    const wh_room_def *room=&current()->room[r];
    static const char *const cam[]={"NE","SE","SW","NW"};
    /* Reuse the outgoing top strip for the bitmap font and compass. */
    for(int i=0;i<4400;i++)fb[i]=255;
    kas_text(fb,19,6,room->code,7,2,0,KAS_TEXT_PLAIN,4);
    kas_text(fb,19,26,room->name,23,1,0,KAS_TEXT_PLAIN,4);
    kas_line(fb,19,38,73,38,0);kas_line(fb,19,40,38,40,0);
    kas_text(fb,355,14,cam[angle],-1,1,0,KAS_TEXT_PLAIN,2);
    int x=383,y=18;
    kas_circle(fb,x,y,11,0);
    for(int k=0;k<256;k+=32)kas_line(fb,x+cosine(k,11),y+sine(k,11),x+cosine(k,13),y+sine(k,13),0);
    int t=32-angle*64;
    const kas_pt arrow[]={{x+cosine(t,10),y+sine(t,10)},
        {x+cosine(t+64,3),y+sine(t+64,3)},{x+cosine(t+128,8),y+sine(t+128,8)},
        {x+cosine(t-64,3),y+sine(t-64,3)}};
    kas_poly(fb,arrow,4,0);
    const kas_pt barb[]={arrow[0],arrow[1],arrow[3]};
    kas_poly_fill(fb,barb,3,0);
    for(int j=0;j<44;j++)for(int i=0;i<52;i++)panel[j*52+i]&=fb[j*100+i];
}
static void haze_dot(uint8_t *fb,int x,int y){
    if(!panel)kas_px(fb,x,y,0);
    else if(!(x&1)&&!(y&1))panel[(y/2)*52+1+x/16]&=(uint8_t)~(128>>((x/2)&7));
}
