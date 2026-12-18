/* The Tin Mouse. Rendered into the shared depth field before the room
 * is lit. All geometry belongs to its room regardless of camera. */
static void tin_mouse(int x,int y,int z,int dir,int loaded){
#define TIN(a,b,c) x+(a)*dir,y+(b),z+(c)
    /* Wire tail, bent to catch a thumb. */
    int swing=sine(day.minute+readout(210,0)*31,5);
    thread(TIN(-10,0,11),TIN(-21,4,8));
    thread(TIN(-21,4,8),TIN(-29,swing+6,3));
    thread(TIN(-29,swing+6,3),TIN(-32,swing+1,3));
    thread(TIN(-32,swing+1,3),TIN(-28,swing,3));
    /* Thin chassis, bulbous pressing, tapering nose. */
    sc_box(TIN(-14,-8,4),TIN(15,8,8),1);
    sc_tube(TIN(-10,0,12),0,15*dir,9,6);
    sc_tube(TIN(-14,0,12),0,5*dir,7,4);
    sc_tube(TIN(5,0,12),0,6*dir,8,9);
    for(int t=0;t<256;t+=16){
        int u=t+16;
        sc_quad(TIN(11,cosine(t,8),12+sine(t,8)),TIN(11,cosine(u,8),12+sine(u,8)),
                TIN(23,cosine(u,2),10+sine(u,2)),TIN(23,cosine(t,2),10+sine(t,2)),6+sine(t,5));
    }
    sc_tube(TIN(21,0,10),0,4*dir,3,1);
    for(int k=-1;k<=1;k+=2){
        /* Gilded ear rim and a black bead for an eye. */
        sc_disk(TIN(8,8*k,22),1,8,0);
        sc_ring(TIN(8,8*k,22),1,6,2,16);
        sc_ring(TIN(8,8*k,22),1,3,1,9);
        sc_disk(TIN(15,6*k,15),1,3,0);
        sc_disk(TIN(16,7*k,16),1,1,16);
        for(int j=-1;j<=1;j+=2)thread(TIN(19,3*k,11),TIN(26,12*k,11+j*3));
        for(int j=-1;j<=1;j+=2){
            int a=9*j;
            sc_disk(TIN(a,10*k,6),1,6,0);
            sc_ring(TIN(a,10*k,6),1,5,1,16);
            sc_disk(TIN(a,11*k,6),1,2,15);
        }
    }
    /* The bow of the key stands clear of the roll. */
    thread(TIN(-10,0,18),TIN(-10,0,37));
    for(int k=-1;k<=1;k+=2){
        sc_ring(TIN(-10+5*k,0,37),1,5,4,0);
        sc_ring(TIN(-10+5*k,0,37),1,5,1,16);
    }
    if(loaded){
        sc_tube(TIN(-2,-12,20),1,24,4,15);
        sc_tube(TIN(-2,-2,20),1,4,5,0);
        for(int k=-1;k<=1;k+=2){
            sc_ring(TIN(-2,12*k,20),1,4,1,0);
            sc_disk(TIN(-2,13*k,20),1,2,1);
        }
    }
#undef TIN
}
/* Light falls on whatever surface is nearest the wall, including
 * raised stone or a shallow arch. Interior objects occlude the stars.
 * The spare high intensities in the depth field are emissive samples. */
static void tin_spot(Point p,int dx,int dy,int val){
    int x=p.x+dx,y=p.y+dy;
    if((unsigned)x>=WIDTH||(unsigned)y>=HEIGHT)return;
    uint16_t *pix=&depth[y][x];
    int d=*pix>>5;
    if(!d||d>p.z+119||(*pix&31)>16)return;
    *pix=(uint16_t)((d<<5)|val);
}
static void tin_projection(void){
    static const int8_t height[16]={76,106,91,58,68,97,77,108,70,58,91,106,71,101,57,85};
    for(int wallno=angle+2;wallno<angle+4;wallno++){
        int w=wallno&3;
        for(int i=0;i<8;i++){
            int j=i+8*(w&1),t=20+i*40,h=height[j];
            if(!(tin_sky&(1<<j)))continue;
            Point p=pr(ON(t,1,h));
            /* Each bright hole has a fringe of fainter pinpricks. */
            for(int y=-13;y<=13;y++)for(int x=-11;x<=11;x++){
                int u=pos(x),v=pos(y),q=x*x+y*y;
                if((!u&&v<13)||(!v&&u<10)||u+v<5||(u==v&&u<5))
                    tin_spot(p,x,y,30);
                else if(q<155&&kas_hash2(x,j*66+y)%180u<(unsigned)(155-q))
                    tin_spot(p,x,y,10);
            }
            for(int m=0;m<6;m++){
                int s=t+((m*67+j*19)%29)-14,z=35+((m*19+j*7)%86);
                Point a=pr(ON(s,1,z));
                tin_spot(a,0,0,28);
                if(!(m%3))tin_spot(a,1,0,25);
            }
            if(i<7&&(tin_sky&(1<<(j+1)))){
                for(int a=6;a<36;a+=5){
                    int z=h+(height[j+1]-h)*a/40;
                    Point b=pr(ON(t+a,1,z));
                    tin_spot(b,0,0,23);
                    tin_spot(b,1,0,19);
                }
            }
        }
    }
}
static void tin_lantern(void){
    int x=175,y=151;
    /* A brass frame suspends the pierced drum from two ceiling hooks. */
    for(int k=-1;k<=1;k+=2){
        thread(x+k*12,y,125,x+k*31,y,149);
        sc_ring(x+k*31,y,149,1,4,2,15);
    }
    sc_tube(x,y,76,2,7,17,8);
    sc_tube(x,y,83,2,35,20,1);
    sc_tube(x,y,118,2,7,17,8);
    for(int i=0;i<2;i++){
        int z=i?118:83;
        sc_ring(x,y,z,2,21,3,0);
        sc_ring(x,y,z+1,2,21,1,16);
    }
    for(int t=0;t<256;t+=32)
        thread(x+cosine(t,20),y+sine(t,20),83,x+cosine(t,20),y+sine(t,20),117);
    for(int i=0;i<16;i++)if(tin_sky&(1<<i)){
        for(int side=0;side<2;side++){
            int t=i*8+4+128*side,u=x+cosine(t,21),v=y+sine(t,21),h=89+i*7%22;
            sc_line(u,v,h-1,u,v,h+1,2,16);
            sc_line(u,v,h+4,u,v,h+4,1,16);
        }
    }
    sc_tube(x,y,72,2,5,10,tin_sky?16:5);
    sc_disk(x,y,126,2,14,3);
    sc_ring(x,y,126,2,10,2,16);
    sc_tube(x,y,126,2,6,5,12);
}
static void tin_scene(int r,int piercing,int rail){
    if(tin_sky)tin_projection();
    if(!r)tin_lantern();
    if(readout(223,0)==r){
        /* A second, tiny shade on the post where Kas returns to rest. */
        int y=rail+9;
        sc_tube(118,y,23,2,57,2,5);sc_tube(118,y,69,2,24,10,1);
        sc_ring(118,y,92,2,10,2,16);sc_tube(118,y,93,2,3,8,13);
        for(int j=0;j<6;j++){
            int a=j*43,z=77+((j*11)%8);
            sc_disk(118+sine(a,10),y+cosine(a,10),z,1,2,16);
        }
        if(readout(222,0)==2){
            sc_line(118,y,98,118,y,126,2,16);sc_line(104,y,112,132,y,112,2,16);
            sc_line(118,y-14,112,118,y+14,112,2,16);
        }
    }
    int here=readout(202,0)==r,answered=readout(215,r);
    if(!here&&!answered)return;
    /* High rails keep the wheels out of floodwater. A pierced pennant
     * stays tied to the near post after the mouse has left. */
    for(int k=-1;k<=1;k+=2){
        int y=rail+9*k;
        for(int j=-1;j<=1;j+=2){
            int x=86+j*32;
            sc_box(x-4,y-3,0,x+4,y+3,4,10);
            sc_tube(x,y,4,2,20,2,5);
        }
        sc_line(54,y,3,118,y,22,2,5);
        sc_line(54,y,22,118,y,3,2,5);
        sc_box(44,y-2,22,130,y+2,26,5);
        sc_line(44,y,27,130,y,27,1,16);
    }
    for(int i=48;i<130;i+=12)
        sc_line(i,rail-11,22,i,rail+11,22,2,9);
    if(answered){
        sc_tube(47,rail+9,22,2,40,2,5);
        sc_quad(47,rail+9,62,47,rail+9,47,45,rail+25,44,45,rail+25,59,15);
        sc_line(46,rail+12,54,45,rail+22,52,2,0);
        sc_line(46,rail+17,58,46,rail+17,48,2,0);
        sc_tube(47,rail+9,62,2,4,3,16);
    }
    if(here){
        int phase=readout(203,0);
        int x=phase==1?88:phase==3?81:80;
        tin_mouse(x,rail,27,phase==2&&!piercing?-1:1,phase<=2&&!piercing);
    }
}
