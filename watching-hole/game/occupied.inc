/* The Night Rounds. Every fitting lives at a fixed point in an address.
 * The rasterizer handles both back faces and the shadows on the deck.
 * Read the selected stop, including while a journal is being replayed. */

/* A folding trestle, hinged on both sides. The webbing is high enough
 * to keep the mattress just clear of the greatest possible flood. */
static void rounds_cot(int stage){
    if(stage==1){
        /* The bed arrives as two runners and a roll of ticking tied
         * with two belts. The trestles open on the following stop. */
        for(int j=-1;j<=1;j+=2){
            sc_tube(67,268+j*10,4,0,95,3,11);
            sc_tube(67,268+j*10,10,0,95,3,6);
        }
        sc_tube(77,268,21,0,74,12,13);
        for(int j=-1;j<=1;j+=2){
            int x=114+j*38;
            sc_ring(x,268,21,0,7,2,2);
            sc_ring(x,268,21,0,4,1,8);
            sc_tube(111+j*22,268,21,0,6,13,3);
            sc_box(111+j*22,264,33,117+j*22,272,35,12);
        }
        return;
    }
    for(int j=-1;j<=1;j+=2){
        int y=268+18*j;
        for(int k=-1;k<=1;k+=2){
            int x=114+31*k;
            sc_box(x-5,y-3,0,x+5,y+3,4,6);
            sc_line(x,y,3,114-31*k,y,35,6,0);
            sc_line(x,y,3,114-31*k,y,35,3,11);
            sc_line(x,y,4,114-31*k,y,36,1,16);
            if(j<0)sc_tube(x,250,5,1,36,2,9);
        }
        sc_disk(114,y+2*j,19,1,5,0);
        sc_disk(114,y+3*j,19,1,3,16);
        sc_disk(114,y+4*j,19,1,1,2);
        sc_tube(64,y,35,0,100,3,9);
        sc_tube(67,y,32,2,28,2,10);
        sc_tube(161,y,32,2,20,2,10);
        sc_tube(67,y,57,2,4,3,15);
    }
    sc_tube(67,250,57,1,36,2,9);
    sc_tube(161,250,50,1,36,2,10);
    for(int i=0;i<=90;i+=9)sc_box(67+i,249,35,71+i,287,37,12);
    if(stage==2)return;
    sc_box(68,249,37,160,287,43,14);
    /* A broad seam on the ticking and a tucked sheet. Leave a flat
     * resting place between the pillow and the blanket, at z=44. */
    for(int j=-1;j<=1;j+=2){
        int y=268+j*20;
        sc_line(68,y,39,159,y,39,1,0);
        for(int i=71;i<158;i+=5)sc_line(i,y,40,i,y,42,1,5);
        sc_line(69,y,43,158,y,43,1,16);
    }
    sc_quad(70,249,44,157,249,44,157,287,44,70,287,44,15);
    for(int i=-14;i<=14;i+=7){
        sc_line(90,268+i,45,98,268+i/2,45,1,8);
        sc_line(142,268+i,45,134,268+i/2,45,1,10);
    }
    /* Rounded feather pillow with a pinched welt down each edge. */
    for(int v=-16;v<16;v+=4){
        int a=50-v*v/55,b=50-square(v+4)/55;
        for(int j=-1;j<=1;j+=2){
            sc_quad(82,268+v,a,82,272+v,b,82+7*j,272+v,b-1,82+7*j,268+v,a-1,16);
            sc_quad(82+7*j,268+v,a-1,82+7*j,272+v,b-1,
                    82+11*j,272+v,45,82+11*j,268+v,45,j>0?11:15);
            sc_line(82+11*j,268+v,45,82+11*j,272+v,45,1,0);
        }
    }
    /* The blanket is folded twice across the foot. The end hangs
     * outside the frame, carrying the same ribs all the way to the fringe. */
    sc_box(140,248,44,158,287,48,5);
    sc_tube(140,248,48,1,40,3,10);
    for(int x=140;x<158;x+=3){
        int a=287+roll(3664+x,3),h=26+roll(3467+x,6);
        sc_quad(x,248,49,x+3,248,49,x+3,288,49,x,288,49,x%2?10:5);
        sc_quad(x,288,49,x+3,288,49,x+4,291,h,x,291,h,6);
        sc_line(x,248,50,x,a,50,1,x==143||x==155?16:2);
        sc_line(x,a,50,x,292,h,1,x==143||x==155?16:3);
        for(int i=0;i<3;i++)sc_line(x+i,291,h,x+i,292,h-4-roll(3850+x+i,4),1,14);
    }
    for(int i=0;i<=1;i++)sc_line(140,292,35+i*3,157,292,35+i*3,1,16);
}

/* The oil lamp is held in a forked stand. Turn each strip of the
 * glass chimney, reservoir and blackened shade around a common axis. */
static void rounds_lantern(int air,int lit){
    static const int8_t profile[][3]={
        {60,7,5},{64,14,9},{68,14,6},{71,11,13},{73,6,4},
        {76,7,15},{82,12,16},{91,13,16},{98,10,16},{103,8,15},
        {104,17,2},{108,14,5},{114,7,9},{120,6,5}
    };
    int x=44,y=91;
    for(int i=0;i<3;i++){
        int t=85*i+24,u=x+cosine(t,17),v=y+sine(t,17);
        sc_tube(u,v,0,2,4,4,9);
        sc_line(u,v,4,x,y,57,5,0);
        sc_line(u,v,4,x,y,57,2,12);
        sc_line(u,v,4,x,y,57,1,16);
    }
    sc_ring(x,y,17,2,13,2,10);
    sc_tube(x,y,48,2,14,5,12);
    for(int i=0;i<13;i++){
        int z=profile[i][0],u=profile[i][1],Z=profile[i+1][0],v=profile[i+1][1];
        for(int a=0;a<256;a+=16){
            int b=a+16,glass=i>=5&&i<=8;
            int val=glass&&!lit?4:profile[i][2]+(glass?0:sine(a+46,5));
            sc_quad(x+cosine(a,u),y+sine(a,u),z,x+cosine(b,u),y+sine(b,u),z,
                    x+cosine(b,v),y+sine(b,v),Z,x+cosine(a,v),y+sine(a,v),Z,val);
            if(glass&&!(a%64))
                sc_line(x+cosine(a,u+1),y+sine(a,u+1),z,
                        x+cosine(a,v+1),y+sine(a,v+1),Z,2,0);
        }
        if(i==1||i==3||i==10||i==12)sc_ring(x,y,z,2,u,1,16);
    }
    /* Black iron and a pair of raised bands break up the backlit glass. */
    sc_ring(x,y,64,2,14,2,0);
    sc_ring(x,y,69,2,14,2,0);
    sc_ring(x,y,76,2,8,2,0);
    sc_ring(x,y,104,2,17,3,0);
    sc_ring(x,y,108,2,15,2,0);
    sc_tube(x,y,119,2,4,7,7);
    for(int k=-1;k<=1;k+=2){
        int u=x+16*k;
        thread(x+11*k,y,67,u,y,74);
        thread(u,y,74,u,y,105);
        sc_tube(u,y-3,105,1,6,3,9);
        thread(u,y,105,x+13*k,y,128);
        thread(x+13*k,y,128,x+6*k,y,135);
        for(int j=-6;j<=6;j+=4)sc_line(x+j,y+8*k,112,x+j,y+7*k,116,2,0);
    }
    thread(x-6,y,135,x+6,y,135);
    sc_ring(x,y+14,67,1,4,2,16);
    if(!lit)return;
    /* Two pale wings close and open on opposite sides of each body. */
    for(int j=0;j<2;j++){
        int t=day.minute*(j?7:9)+j*143+roll(3711,256);
        int u=x+cosine(t,20+air/16),v=y+sine(t,19),h=91+sine(2*t,16);
        for(int k=-1;k<=1;k+=2){
            int a=u+5*k,b=v+2*k,z=h+sine(9*t,4);
            sc_line(u,v,h,a,b,z,5,1);sc_line(u,v,h,a,b,z,3,16);
        }
        sc_line(u,v,h-3,u,v,h+2,1,0);
    }
}

/* A tall X of timber and two iron shoes. Pick a section of the eastern
 * elevation clear of the aperture. The wider foot is inside the room. */
static void rounds_brace(int stage){
    int door=64+96*roll(1502,3);
    int mid=(survey_wall&2)&&door==64?216:80;
    for(int j=-1;j<=1;j+=2){
        int y=mid+j*35;
        sc_box(277,y-6,0,299,y+6,8,6);
        sc_box(289,y-4,8,297,y+4,131,8);
        for(int k=-1;k<=1;k+=2){
            sc_disk(282,y+3*k,9,2,2,16);
            for(int z=20;z<130;z+=30)sc_disk(293+5*k,y,z,0,2,15);
        }
        sc_line(280,y,8,291,y,61,8,0);
        sc_line(280,y,8,291,y,61,5,10);
        sc_line(279,y,9,290,y,62,1,16);
        if(stage<2||(j>0&&stage<3))continue;
        /* Offset the two planks so they lap at the bolt. */
        int x=289+j*4,a=mid-35*j,b=mid+35*j;
        for(int k=-1;k<=1;k+=2){
            int u=x+k*3;
            sc_quad(u,a-5,12,u,a+5,12,u,b+5,120,u,b-5,120,k<0?11:6);
            sc_line(u,a-4,12,u,b-4,120,1,0);
            sc_line(u,a+4,12,u,b+4,120,1,16);
            sc_line(u,a+1,12,u,b+1,120,1,5);
            sc_quad(x-3,a+k*5,12,x+3,a+k*5,12,x+3,b+k*5,120,x-3,b+k*5,120,k==j?4:14);
        }
        sc_box(281,y-7,114,300,y+7,124,6);
        sc_tube(279,y,119,0,23,3,13);
    }
    sc_box(285,mid-43,125,302,mid+43,133,10);
    sc_box(281,mid-46,133,305,mid+46,138,8);
    if(stage<3)return;
    sc_tube(278,mid,66,0,23,5,9);
    for(int j=-1;j<=1;j+=2){
        int u=j>0?302:277;
        sc_disk(u,mid,66,0,5,14);
        sc_line(u+j,mid-2,64,u+j,mid+2,68,2,1);
    }
}

/* A single rope, weighted by the garments. The wire is sampled at each
 * peg as well as at each panel edge, so the top hems stay pinned. */
typedef struct {int sag,air,phase,wet;} Washing;
static int rounds_rope(const Washing *c,int x){
    return 143-c->sag*(x-32)*(200-x)/(84*84);
}
/* Each strip keeps its length as the draught lifts the hem. The folds
 * vary across the warp. Gravity pulls the soaked fabric closer to plumb. */
static Point rounds_cloth(const Washing *c,int x,int drop){
    int a=c->phase+x*2-drop*3;
    int sway=drop*(sine(a,c->air)+sine(x*17-drop,39))/255;
    int creep=drop*sine(a/2,5)/40;
    int rise=(int)kas_isqrt((unsigned)(drop*drop-sway*sway-creep*creep));
    Point p={x+creep,75+sway,rounds_rope(c,x)-rise};
    return p;
}
#define FAB(p) (p).x,(p).y,(p).z
static void rounds_peg(const Washing *c,int x){
    int h=rounds_rope(c,x);
    for(int j=-1;j<=1;j+=2){
        sc_line(x,75+j,h-4,x+1,75+2*j,h+5,4,0);
        sc_line(x,75+j,h-4,x+1,75+2*j,h+5,2,16);
        sc_disk(x+1,75+3*j,h+1,1,1,0);
    }
}
/* Shape zero is a loose shirt, one is striped linen, two is a stocking.
 * Omit the corners of the mesh for the collar, sleeve and turned toe. */
static int rounds_cut(int shape,int i,int j){
    if(!shape)return ((i>=3&&i<11&&j<11)||(j<4&&i<14))&&!(j==0&&i>=6&&i<8);
    if(shape==1)return i<9&&j<13;
    return (i<2&&j<8)||(i<4&&j>=6&&j<8);
}
static void rounds_garment(const Washing *c,int x,int shape){
    int width=shape==2?4:shape?9:14,height=shape==2?8:shape?13:11;
    for(int j=0;j<height;j++)for(int i=0;i<width;i++){
        if(!rounds_cut(shape,i,j))continue;
        int u=x+4*i,h=4*j;
        Point a=rounds_cloth(c,u,h),b=rounds_cloth(c,u+4,h);
        Point d=rounds_cloth(c,u,h+4),e=rounds_cloth(c,u+4,h+4);
        int light=(shape?13:16)+lo(3,hi(-6,b.y-a.y))-c->wet;
        if(shape==1&&(j==1||j==10||j==11||i==2))light=4;
        if(shape==2)light=j==1||j==7||i>1?16:4;
        sc_quad(FAB(a),FAB(b),FAB(e),FAB(d),light);
        if(!j||(shape==2&&j==6&&i>=2))sc_line(FAB(a),FAB(b),2,1);
        if(!shape&&j==3&&(i<3||i>10))sc_line(FAB(a),FAB(b),2,0);
        if(i==0||(shape==0&&i==3&&j>=4))sc_line(FAB(a),FAB(d),1,0);
        if(i==width-1||!rounds_cut(shape,i+1,j))sc_line(FAB(b),FAB(e),1,0);
        if(!rounds_cut(shape,i,j+1)){
            sc_line(FAB(d),FAB(e),3,0);
            sc_line(FAB(d),FAB(e),1,16);
        }
        if(!shape&&i==7){
            sc_line(FAB(a),FAB(d),1,4);
            if(!(j%2))sc_line(FAB(d),FAB(d),2,0);
        }
        if(!shape&&i==9&&j==4){
            sc_line(FAB(a),FAB(b),2,1);
            sc_line(FAB(b),FAB(e),1,3);
            sc_line(FAB(e),FAB(d),1,3);
        }
    }
    if(!shape){
        for(int j=-1;j<=1;j+=2){
            Point a=rounds_cloth(c,x+28+8*j,0),b=rounds_cloth(c,x+28,9);
            Point d=rounds_cloth(c,x+28+7*j,12);
            sc_quad(FAB(a),FAB(b),FAB(d),FAB(d),3);
            sc_line(FAB(a),FAB(b),1,16);
        }
    }
    rounds_peg(c,x+4);
    if(shape!=2)rounds_peg(c,x+width*4-4);
    if(c->wet){
        int t=(c->phase+x*7)%78;
        int dx=shape==2?4:shape?8:16;
        Point p=rounds_cloth(c,x+dx,height*4);
        int floor=hi(4,(survey_mm+10)/20+1);
        int z=p.z-(p.z-floor)*t*t/(78*78);
        sc_line(p.x,p.y,z,p.x,p.y,z+2+t/20,1,16);
        sc_ring(p.x,p.y,floor,2,2+t/8,1,14);
    }
}
#undef FAB
static void rounds_washing(int hung,int damp,int air){
    const Washing c={hung?(damp?19:12):5,damp?air/2:air,day.minute*7+roll(8211,256),damp};
    for(int x=32;x<=200;x+=168){
        sc_box(x-5,68,0,x+5,82,6,6);
        sc_tube(x,75,6,2,141,2,10);
        sc_tube(x,75,134,2,6,4,7);
        sc_ring(x,75,143,1,4,2,16);
        sc_line(x,69,4,x,75,36,3,8);
    }
    for(int x=32;x<200;x+=4)
        thread(x,75,rounds_rope(&c,x),x+4,75,rounds_rope(&c,x+4));
    if(hung){
        rounds_garment(&c,50,0);
        rounds_garment(&c,114,1);
        rounds_garment(&c,157,2);
        rounds_garment(&c,176,2);
    }else for(int x=157;x<194;x+=6)rounds_peg(&c,x);
}

/* Water beads on the glazing. Select the same bay as wall(), which
 * moves the window one space round when the pivot is a door. */
static void rounds_dew(int w,int moisture){
    int pivot=roll(1002+w*500,3);
    int centre=64+96*((pivot+((survey_wall>>w)&1))%3);
    for(int j=0;j<moisture/3;j++){
        int n=1549+w*191+j*3;
        int x=centre-21+roll(n,43),z=62+roll(n+1,27);
        int drop=roll(n+2,3),h=2+drop*moisture/15;
        if(drop==2)z-=(day.minute/3+roll(n,9))%8;
        rib(x,10,z,x,10,z+h,1,6);
        face(x,11,z,drop==2?2:1,1);
        rib(x,12,z,x,12,z+1,1,16);
    }
    if(moisture>55){
        int x=centre+roll(w+3608,31)-15;
        int bottom=hi(3,(survey_mm+10)/20+1),t=(day.minute*7+w*17)%40;
        int z=bottom+hi(0,26-bottom)*(1600-t*t)/1600;
        rib(x,16,z,x,16,z+3,1,16);
        if(bottom<26)sc_ring(ON(x,17,bottom),2,2+t/7,1,16);
    }
}

/* Wear follows the channels leading in from real doors. Long scores
 * outlast the wet bootprints. The cat lays a narrower trail of its own. */
static void rounds_wear(int r){
    int wear=readout(307,r),back=readout(305,r),ago=readout(303,r);
    int wet=(survey_mm+10)/20;
    for(int w=0;w<4;w++)if(survey_wall&(1<<w)){
        int t=64+96*roll(1002+w*500,3);
        for(int j=0;j<wear/4;j++){
            int n=5247+w*137+j*3;
            int x=t+roll(n,49)-24,h=26+roll(n+1,48),len=3+roll(n+2,14);
            int dir=t<160?1:-1;
            rib(x,h,2,x+dir*len/4,h+len,2,1,1);
            rib(x+1,h,2,x+1+dir*len/4,h+len,2,1,13);
        }
    }
    int life=wet?60:240;
    if(!back||ago<0||ago>=life||wet>2)return;
    int w=back==1?0:back==2?1:back==4?2:3;
    int pivot=back>8?(r<512?118:177):64+96*roll(1002+w*500,3);
    int shade0=lo(8,8*ago/life);
    for(int i=0;i<6-5*ago/life;i++){
        int s=i&1?1:-1,t=pivot+13+s*5+(pivot<160?i*i:-i*i)/2;
        int u=(back>8?(r<512?68:132):31)+14*i;
        int z=wet+3;
        sc_disk(ON(t,u,z),2,3,shade0);
        sc_disk(ON(t+s,u+6,z),2,4,shade0);
        rib(t-2,u+5,z+1,t+2,u+6,z+1,1,15-shade0);
        rib(t-2,u,z+1,t+2,u,z+1,1,10-shade0);
    }
}

/* Little signs of life on the open strip between the benches and the
 * south rail. Furnishings are chosen by actual room use, so, for example,
 * either side of a stair can have boots and a kitchen has a kettle. */
static void rounds_mug(int x,int y,int z,int dir){
    sc_tube(x,y,z,2,9,5,14);
    sc_disk(x,y,z+10,2,4,1);
    sc_ring(x+5*dir,y,z+5,1,3,2,15);
    sc_ring(x,y,z+10,2,5,1,16);
}
static void rounds_pail(int x,int y,int z){
    sc_tube(x,y,z,2,18,11,8);
    sc_ring(x,y,z+3,2,11,1,16);
    sc_disk(x,y,z+19,2,10,0);
    sc_ring(x,y,z+19,2,11,2,15);
    for(int j=0;j<128;j+=16)
        thread(x+cosine(j,12),y,z+17+sine(j,14),
               x+cosine(j+16,12),y,z+17+sine(j+16,14));
}
static void rounds_shelf(int x,int y){
    for(int i=-1;i<=1;i+=2)for(int j=-1;j<=1;j+=2)
        sc_tube(x+i*16,y+j*8,0,2,21,2,7);
    sc_box(x-20,y-12,18,x+20,y+12,23,7);
    sc_line(x-19,y,24,x+19,y,24,1,3);
}
static void rounds_keepsake(int r){
    int x=92+roll(412,12),y=readout(190,0)==r?247:229,use=readout(256,r);
    switch(use){
    case 0:case 11:{
        /* Tall split boots on a mat at the landing. In a bedroom the
         * tops have been turned down, with one lace left trailing. */
        int h=use==0?24:11;
        sc_box(x-16,y-11,0,x+17,y+11,2,4);
        for(int j=-1;j<=1;j+=2){
            int u=x+j*7,v=y+j*2;
            sc_tube(u,v-7,6,1,14,5,4);
            sc_tube(u,v-4,6,2,h-5,5,5);
            sc_tube(u,v-4,h-2,2,3,6,13);
            sc_disk(u,v-4,h+2,2,4,0);
            for(int z=10;z<h-2;z+=4)sc_line(u-3,v+2,z,u+3,v+2,z+2,1,15);
            sc_line(u-4,v+7,3,u+4,v+7,3,2,16);
        }
        thread(x+11,y+3,h,x+14,y+9,3);
        thread(x+14,y+9,3,x+22,y+6,2);
        break;
    }
    case 1:
        /* A coil of line and a stiff brush. */
        for(int i=0;i<4;i++)sc_ring(x-6,y,3+i*2,2,11,3,i%2?13:7);
        thread(x-6,y+10,6,x+7,y+11,1);
        thread(x+7,y+11,1,x+17,y+5,1);
        sc_box(x+7,y-7,3,x+21,y+2,7,9);
        for(int i=7;i<=21;i+=2)sc_line(x+i,y+1,2,x+i,y+1,5,1,16);
        sc_line(x+14,y,7,x+6,y,42,3,12);
        break;
    case 2:case 7:case 14:{
        /* Packing crate, letters waiting in a rack, or an archive stack. */
        int n=use==2?1:use==7?3:6;
        int pitch=use==2?23:5;
        for(int i=0;i<n;i++){
            int u=x+roll(328+i,5)-2;
            sc_box(u-16,y-10,i*pitch,u+16,y+10,(i+1)*pitch-1,i%2?14:7);
        }
        int h=n*pitch;
        for(int j=-1;j<=1;j+=2){
            int u=x+10*j;
            sc_line(u,y-11,h,u,y+11,h,2,1);
            sc_line(u,y-11,1,u,y-11,h,2,12);
            sc_line(u,y+11,1,u,y+11,h,2,12);
            if(use==2)sc_line(x-16,y+j*11,2,x+16,y+j*11,h,3,13);
        }
        if(use==7)for(int i=0;i<4;i++){
            int a=x+roll(191+i,7)-4,b=y+i*5-9,z=h+10+roll(221+i,9);
            sc_box(a-10,b,h,a+10,b+1,z,15);
            for(int j=-1;j<=1;j+=2)sc_line(a,b+2,z-6,a+10*j,b+2,z,1,0);
        }
        break;
    }
    case 3:
        rounds_shelf(x,y);
        sc_tube(x-8,y+4,26,0,20,2,8);
        sc_tube(x-9,y-3,27,1,14,4,6);
        for(int j=0;j<4;j++)sc_ring(x+3+4*j,y-4,25,2,3,2,16);
        sc_line(x-18,y+10,24,x+15,y+10,24,1,0);
        break;
    case 4:case 10:
        rounds_pail(x-6,y,0);
        if(use==4){
            sc_tube(x+12,y,0,2,21,6,7);
            sc_tube(x+12,y,20,2,7,3,12);
            sc_line(x+14,y,25,x+22,y,34,3,15);
            sc_ring(x+6,y,14,1,5,2,12);
        }else{
            for(int j=-1;j<=1;j+=2)thread(x+3,y+j*8,2,x+14,y+j*8,30);
            for(int i=0;i<9;i++)sc_line(x+4+i,y-8,5+i*3,x+4+i,y+8,5+i*3,2,14);
        }
        break;
    case 5:
        rounds_shelf(x,y);
        sc_box(x-16,y-9,23,x+6,y+9,24,16);
        for(int i=0;i<4;i++)sc_line(x-14,y-6+3*i,25,x+2-i,y-6+3*i,25,1,2);
        sc_tube(x+12,y,23,2,9,5,4);
        sc_line(x+12,y,31,x+18,y,54,2,15);
        for(int i=0;i<6;i++)sc_line(x+14+i/2,y,39+i*2,x+19+i/2,y,45+i*2,1,16);
        break;
    case 6:
        rounds_shelf(x,y);
        sc_tube(x,y,23,2,22,2,12);
        thread(x-16,y,46,x+16,y,44);
        for(int j=-1;j<=1;j+=2){
            int u=x+j*14;
            for(int i=-1;i<=1;i+=2)sc_line(u,y,45-j,u+i*6,y,30-j,1,15);
            sc_tube(u,y,28-j,2,3,7,9);
        }
        break;
    case 8:
        for(int i=0;i<3;i++)thread(x+cosine(i*85,14),y+sine(i*85,14),2,x,y,36);
        sc_tube(x-17,y,38,0,16,4,10);
        sc_tube(x-2,y,38,0,14,6,8);
        sc_tube(x+10,y,38,0,10,8,12);
        sc_disk(x+21,y,38,0,6,1);
        sc_disk(x+22,y-2,40,0,2,16);
        break;
    case 9:case 12:
        rounds_shelf(x,y);
        rounds_mug(x+10,y,23,1);
        if(use==12){
            rounds_mug(x-10,y,23,-1);
            sc_tube(x,y-7,23,2,3,4,14);
        }else{
            sc_tube(x-7,y,23,2,13,9,8);
            sc_tube(x-7,y,36,2,3,7,13);
            sc_ring(x-7,y,37,1,9,2,16);
            sc_line(x-13,y,29,x-21,y,39,5,11);
            sc_line(x-21,y,41,x-13,y,31,1,16);
        }
        break;
    case 13:
        sc_tube(x-10,y,14,0,20,10,4);
        for(int i=-9;i<10;i+=3)sc_ring(x+i,y,14,0,10,1,15);
        for(int j=-1;j<=1;j+=2){
            sc_tube(x+9*j,y,14,0,3*j,14,9);
            sc_disk(x+13*j,y,14,0,4,1);
        }
        thread(x+2,y+9,10,x+9,y+16,2);
        thread(x+9,y+16,2,x+21,y+15,2);
        break;
    case 15:
        sc_tube(x,y,0,2,16,13,8);
        sc_disk(x,y,17,2,11,2);
        for(int i=0;i<8;i++){
            int a=i*89,u=x+cosine(a,13),v=y+sine(a,13),h=30+roll(i*9,16);
            sc_line(x,y,17,u,v,h,1,16);
            sc_quad(u,v,h,u+4,v-3,h+3,u+1,v,h+11,u-4,v+2,h+5,i%2?16:9);
        }
        break;
    }
}

static void occupied(int r){
    int work=readout(308,r);
    int air=readout(316,r),dew=readout(326,r);
    /* The line stays up after the washing has been collected, even
     * when the most recent job was something else. Each other fixture
     * can be made once. Additional completions belong to the line. */
    int permanent=!!(work&2)+!!(work&4)+!!(work&8);
    int washed=readout(331,r)>permanent;
    int progress=readout(284,0)==r?readout(333,0):0;
    int job=progress?readout(285,0):0;
    rounds_wear(r);
    if(dew>2){
        rounds_dew((angle+2)&3,dew);
        rounds_dew((angle+3)&3,dew);
    }
    /* Keep the little domestic objects as work progresses. Only clear
     * them away when the line of key rails and the cot need the same space. */
    int cot=(work&2)||job==2;
    if(!cot||readout(190,0)!=r)rounds_keepsake(r);
    if((work&1)||washed||job==1)rounds_washing(work&1,readout(332,r)>0,air);
    if(cot)rounds_cot(work&2?3:progress);
    if((work&4)||job==3)rounds_lantern(air,work&4);
    if((work&8)||job==4)rounds_brace(work&8?3:progress);
}
