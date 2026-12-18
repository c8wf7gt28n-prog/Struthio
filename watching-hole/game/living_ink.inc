/* The Hours Between · weather, machinery and people in the cutaway.
 * All silhouettes use the existing depth buffer. Lighting is evaluated in
 * the room's coordinates, so wet stone stays put as the camera turns. */
static int wet_stone(int a,int b,int v){
    if(!day.wet)return v;
    /* Coalescing patches follow the low points round the drain. */
    int h=roll(900+a/12+b/7*29,5);
    int d=square(a-151)+square(2*(b-52));
    int k=square(a-66)+square(b-197);
    int rim=day.wet*(day.drain?450:1600)+h*220;
    if(d<rim || k<rim/2 || (day.wet==3 && (a+b/5+roll(61,34))%98<6+h)){
        int glint=roll(b*57+a/17+day.minute/3,21);
        v=glint>18?16:glint>5?v/3:hi(v,9);
    }
    return v;
}
/* A strip of sixteen punched constellations is projected twice,
 * through opposite faces of the cylinder. It stays fixed in world
 * space as the viewer turns. Raised trim takes the light too. */
static int tin_sky;
static int ambient(int x,int y,int z,int dist,int v,int lights){
    if(tin_sky&&dist<31&&z>24&&z<134){
        if(v>16)return v;
        return v/4;
    }
    if(!v)return 0;
    if(day.sun==0){
        /* Leave the edges, faces and enamel bright against the dark. */
        if(v<14)v=lights?v*3/4:v*2/3;
        if(dist<14&&z>20&&v<12)v-=1;
    }else if(day.sun==1||day.sun==3){
        int xx=day.sun==3?x:320-x;
        if((xx+y*2+z+day.hour*9)%227<49&&v>2)v+=2;
        else if(xx<103&&v<14)v-=2;
    }else if(z>1&&v>3)v++;
    if(day.sky>=2&&dist<23&&v<14)v--;
    if(day.drive&&z>4&&z<84&&x>207&&y>21&&y<95){
        int corona=hi(0,9-(square(x-244)+square(y-45)+square(z-64))/118);
        v+=corona*(day.drive==2?3:1)/4;
    }
    return v;
}

/* A collector sits in the gap between the service cage and lamp. A
 * replacement elbow on the drain carries a pair of polished clamps. */
static void collector(void){
    int x=152,y=52;
    sc_disk(x,y,1,2,19,2);
    sc_ring(x,y,2,2,18,2,13);
    for(int i=-13;i<=13;i+=4){
        int len=15-pos(i)/2;
        sc_line(x+i,y-len,2,x+i,y+len,2,1,11);
    }
    if(day.drain){
        sc_tube(x+14,y,4,0,29,4,9);
        sc_tube(x+43,y,4,2,13,4,8);
        for(int i=19;i<42;i+=14)sc_tube(x+i,y,4,0,4,6,14);
        /* The torn sleeve winds around the joint. */
        for(int i=23;i<33;i+=2)
            sc_line(x+i,y-5,6,x+i+2,y+5,8,2,i%4==1?16:9);
        sc_ring(x+43,y,19,2,8,3,1);
        sc_ring(x+43,y,19,2,8,1,16);
        sc_line(x+35,y,19,x+51,y,19,2,13);
    }
    int h=water==2?20:water==1?10:3;
    if(day.basin){
        /* A shallow white bowl on a tripod with a dark line on the rim. */
        for(int i=0;i<3;i++){
            int a=22+i*85;
            sc_line(x+cosine(a,13),y+sine(a,13),2,x+cosine(a,9),y+sine(a,9),19,3,6);
        }
        for(int a=0;a<256;a+=16){
            int b=a+16;
            sc_quad(x+cosine(a,10),y+sine(a,10),18,x+cosine(b,10),y+sine(b,10),18,
                    x+cosine(b,17),y+sine(b,17),31,x+cosine(a,17),y+sine(a,17),31,12-cosine(a,4));
        }
        sc_disk(x,y,30,2,16,day.basin==1?1:day.basin==2?7:13);
        if(day.basin==1){
            sc_disk(x+6,y-4,31,2,4,16);
            sc_disk(x+5,y-4,32,2,1,0);
            sc_disk(x+8,y-4,32,2,1,0);
        }
        sc_ring(x,y,31,2,17,3,0);sc_ring(x,y,32,2,16,1,16);
        for(int i=-1;i<=1;i+=2)sc_ring(x+i*19,y,29,1,4,1,16);
        if(day.basin==3)sc_line(x+3,y-17,30,x+4,y-18,9,1,16);
        h=32;
    }
    if(day.rain&&(day.wet||day.basin)){
        /* Water drips from an out-of-frame joint. Fallout grows longer as
         * it nears the deck. The expanding rings use the same phase. */
        int phase=(day.minute*11+roll(739,41))%90;
        int spread=day.basin?11:day.drain?8:19;
        for(int i=0;i<day.rain*2;i++){
            int a=(phase+29*i)%90,dx=roll(i+308,9)-4;
            int z=h+4+(90-a)*(90-a)/77;
            sc_line(x+dx,y,z,x+dx,y,z+2+day.rain+a/21,1,16);
        }
        for(int i=0;i<2;i++)
            sc_ring(x,y,h+1,2,2+((phase+i*45)%90)*spread/90,1,i?16:2);
        for(int i=0;i<6;i++){
            int t=phase+i*47;
            sc_line(x+cosine(t,3),y+sine(t,3),h+1,
                    x+cosine(t,5),y+sine(t,5),h+2+i%4,1,16);
        }
    }
}
static void governor(void){
    /* The service trunk carries a moving flywheel, a pressure indicator
     * and three lamps. They are visible even in rooms without a motor. */
    int x=244,y=45,z=76;
    int turn=day.drive?day.minute*(day.drive==2?11:3):0;
    sc_tube(x,y,65,2,17,9,7);
    for(int k=-1;k<=1;k+=2){
        int v=y+k*13;
        sc_ring(x,v,z,1,12,3,0);sc_ring(x,v,z,1,12,1,16);
        for(int t=turn;t<turn+256;t+=51)
            sc_line(x,v,z,x+cosine(t,11),v,z+sine(t,11),2,day.drive?14:7);
        sc_tube(x,v-3,z,1,6,4,10);
        int dx=day.drive==0?-9:day.drive==1?-3:day.drive==2?9:4;
        sc_line(x,v,94,x+dx,v,101-pos(dx)/2,3,16);
        for(int i=-1;i<=1;i++){
            sc_disk(x+7*i,v,58,1,3,2);
            sc_disk(x+7*i,v+k,58,1,2,i+2<=day.drive?16:5);
        }
        /* Kas's six little chalk slashes, one per field note. */
        for(int i=0;i<6;i++)if(day.notes&(1<<i)){
            int u=x-11+4*i;
            sc_line(u,v+k,24,u+2,v+k,30,1,16);
        }
    }
    sc_tube(x,y-14,z,1,28,4,8);
}
static void moth_flight(void){
    int cx=lamp?stool_x():208,cy=lamp?249:45,cz=lamp?53:92;
    for(int i=0;i<day.moths*2;i++){
        int t=roll(880+i,256)+day.minute*(3+i);
        int blossom=day.tree>=3&&i%2==1;
        int x=(blossom?211:cx)+cosine(t,22+i*3),y=(blossom?258:cy)+sine(t,18+i);
        int z=(blossom?89:cz)+sine(t*3,14)+i*5;
        int flap=sine(t*9,4);
        /* Two white forewings, lower tails and a black abdomen. */
        for(int d=-1;d<=1;d+=2){
            int a=x+d*(5+i%3),b=y+d*3;
            sc_line(x,y,z,a,b,z+flap+1,5,0);
            sc_line(x,y,z,a,b,z+flap+1,3,16);
            sc_line(x,y,z,x+2*d,y+2*d,z-3,2,14);
        }
        sc_line(x,y,z-2,x,y,z+3,1,0);
        sc_line(x+1,y,z-2,x+1,y,z+1,1,16);
    }
}
static void plant(void){
    int x=211,y=258;
    /* Cast iron rim on four feet. Three black pits in the soil are the
     * three seeds visible in the picture of Kas's open hand. */
    for(int k=0;k<4;k++)
        sc_tube(x+cosine(k*64,17),y+sine(k*64,17),0,2,19,3,7);
    sc_tube(x,y,16,2,14,20,7);
    sc_tube(x,y,29,2,4,22,14);
    sc_disk(x,y,34,2,19,2);
    sc_ring(x,y,35,2,22,1,0);
    for(int k=0;k<11;k++)sc_disk(x+roll(k+160,23)-11,y+roll(k+221,23)-11,35,2,1,11);
    for(int k=0;k<3;k++)sc_disk(x+k*6-6,y,35,2,2,0);
    if(day.wick){
        sc_tube(x,y+20,28,2,38,2,7);
        sc_tube(x,y+9,64,1,14,2,11);
        sc_line(x,y+9,65,x,y+9,54,2,16);
        int z=51-day.minute%13;
        sc_line(x,y+9,z,x,y+9,z-2,2,16);
    }
    if(day.tree<2)return;
    int grown=day.tree>=3;
    for(int i=0;i<(grown?3:1);i++){
        int u=x+i*4-4,v=y,z=35;
        for(int n=0;n<(grown?7:3);n++){
            int t=roll(i*19+n,256),l=grown?5:2;
            int a=u+cosine(t,l)+i*3-3,b=v+sine(t,l),h=z+(grown?9+n%3:6);
            sc_line(u,v,z,a,b,h,5,0);
            sc_line(u-1,v-1,z,a-1,b-1,h,1,16);
            if(n>0){
                int d=t+70;
                int X=a+cosine(d,grown?9:6),Y=b+sine(d,grown?9:6),Z=h+6;
                sc_line(a,b,h,X,Y,Z,2,3);
                for(int j=-1;j<=1;j+=2){
                    int w=d+j*59;
                    int A=X+cosine(w,8),B=Y+sine(w,8);
                    sc_quad(X,Y,Z,A+1,B-3,Z+5,A+3,B,Z+8,A-2,B+2,Z+5,13);
                    sc_line(X,Y,Z,A,B,Z+6,1,2);
                }
                if(day.tree>=4&&i==2&&n==6&&(day.fruit||day.picked)){
                    /* Exactly one pear. After harvest the stem remains. */
                    X=a+12;Y=b;Z=h+4;
                    sc_line(a,b,h,X,Y,Z,3,3);
                    sc_line(X,Y,Z,X,Y,Z-7,2,2);
                    if(day.fruit){
                        sc_line(X,Y,Z-6,X,Y,Z-14,13,0);
                        sc_line(X,Y,Z-5,X,Y,Z-12,6,16);
                        sc_line(X,Y,Z-11,X,Y,Z-14,10,15);
                        sc_disk(X,Y,Z-16,2,3,2);
                    }
                }else if(day.tree>=4&&!day.picked){
                    for(int j=0;j<5;j++){
                        int a0=j*51;
                        int v0=X+cosine(a0,3),z0=Z+sine(a0,3);
                        sc_disk(v0,Y,z0,1,3,16);
                        sc_ring(v0,Y,z0,1,3,1,1);
                    }
                    sc_disk(X,Y,Z,1,2,day.pollen?16:0);
                }
            }
            u=a;v=b;z=h;
        }
    }
}
static void tea_service(int phase){
    int x=207,y=216;
    for(int i=-1;i<=1;i+=2)for(int j=-1;j<=1;j+=2)
        sc_tube(x+20*i,y+8*j,0,2,24,2,9);
    sc_box(x-25,y-13,22,x+25,y+13,27,5);
    sc_box(x-23,y-10,27,x+23,y+10,28,3);
    for(int i=0;i<day.cups;i++){
        int u=x+(i==0?-14:i==1?14:0),v=y+(i==2?4:-2);
        int upside=(i==1&&phase==0);
        sc_disk(u,v,29,2,8,16);sc_ring(u,v,30,2,7,1,0);
        sc_tube(u,v,30,2,9,5,15);
        sc_disk(u,v,40,2,4,upside?16:0);
        sc_ring(u,v,40,2,5,1,16);
        sc_ring(u+(i==0?-6:6),v,35,1,3,1,16);
        if(phase==2||phase==7){
            for(int h=0;h<14;h++){
                int d=sine(h*13+day.minute*5,2);
                sc_line(u+d,v,42+h,u+d,v,43+h,1,h%6?14:2);
            }
        }
    }
    /* A wet coat thrown over a rail, then one wet square where it hung. */
    if(phase==1||phase==2){
        sc_tube(283,207,0,2,67,2,10);
        sc_tube(271,207,65,0,24,2,13);
        sc_quad(271,206,65,294,206,65,297,202,24,275,202,19,3);
        for(int u=0;u<23;u+=5)sc_line(271+u,205,65,275+u,201,25,2,u%3?11:1);
        sc_line(271,206,62,267,207,36,6,5);
    }
    if(phase==3)for(int i=0;i<3;i++)
        sc_disk(281-3*i,207+i,2,2,7-i,2+i);
}

/* Each moving bow is both the point the artist draws and the point
 * Kas reaches for. No second clock for the hand when the wind changes. */
typedef struct { Point hook,bow; int lean; } ChimeSwing;
static const int chime_span[]={34,23,36,24};
static ChimeSwing chime_swing(int stage,int i){
    int bar=stage==6?120:91,wide=stage>=5?20:stage>=4?15:17;
    int x=104-3*wide/2+i*wide,h=bar+2-square(x-104)/500;
    int dx=0,dy=0,length=stage<4?1:stage==4?19:chime_span[i];
    if(stage==6){
        int air=2+day.rain+(day.drive==2?2:0),t=day.minute;
        dx=sine(t*11,air)+sine(t*3,2)+sine(t*(i%2?17:13)+i*71,air/2);
        dy=cosine(t*7+i*24,air);
    }
    int drop=(int)kas_isqrt((unsigned)(square(length)-square(dx)-square(dy)));
    return (ChimeSwing){{x,284,h},{x+dx,284+dy-(stage<4?5:0),h-drop-(i%2?5:8)},dx/2};
}

/* Shoulder S, elbow E and grip G. The two spheres |E-S|=16 and
 * |E-G|=15 meet in a circle perpendicular to G-S. Pick the point on
 * that circle nearest an outward, downward pole. Work in 1/64 units
 * until rounding to the world grid. An impossible reach stops short.
 * The camera is only consulted after all three joints have been solved. */
static int joint_round(int q,int d){
    return q<0?-((-q+d/2)/d):(q+d/2)/d;
}
static int joint_dot(Point a,Point b){
    return a.x*b.x+a.y*b.y+a.z*b.z;
}
static Point joint_elbow(Point s,Point *grip,int dir,int side){
    Point d={grip->x-s.x,grip->y-s.y,grip->z-s.z};
    int q=joint_dot(d,d);
    if(q>31*31){
        int n=(int)kas_isqrt((unsigned)q);
        n+=(n*n<q);
        d=(Point){31*d.x/n,31*d.y/n,31*d.z/n};
    }else if(q<16){
        d=(Point){4*dir,0,0};
    }
    *grip=(Point){s.x+d.x,s.y+d.y,s.z+d.z};
    q=joint_dot(d,d);
    Point pole={-6*dir,8*side,-12};
    int t=joint_dot(d,pole);
    Point p={64*pole.x-joint_round(64*t*d.x,q),
             64*pole.y-joint_round(64*t*d.y,q),
             64*pole.z-joint_round(64*t*d.z,q)};
    if(joint_dot(p,p)<64){
        /* Parallel pole, take a perpendicular in the horizontal plane. */
        p=(Point){-d.y,d.x,0};
    }
    int len=hi(1,(int)kas_isqrt(64u*(unsigned)joint_dot(p,p)));
    int h=q+16*16-15*15;
    int radius=(int)kas_isqrt((unsigned)((4*16*16*q-h*h)*1024/q));
#define ELB(c) s.c+joint_round(joint_round(32*h*d.c,q)+joint_round(p.c*radius*8,len),64)
    Point elbow={ELB(x),ELB(y),ELB(z)};
#undef ELB
    return elbow;
}
static void posed_arm(Point shoulder,Point grip,int dir,int k,int guest){
    Point e=joint_elbow(shoulder,&grip,dir,k);
    /* Cuff four units behind the grip, with a slim crescent of thumb
     * across the tool. The white stroke stays inside the dark contour. */
    Point cuff={(3*grip.x+e.x+2)/4,(3*grip.y+e.y+2)/4,(3*grip.z+e.z+2)/4};
    Point a=pr(shoulder.x,shoulder.y,shoulder.z),b=pr(e.x,e.y,e.z);
    Point c=pr(cuff.x,cuff.y,cuff.z),g=pr(grip.x,grip.y,grip.z);
    pencil(a,b,9,0);pencil(b,c,7,0);pencil(c,g,6,0);
    a.z++;b.z++;c.z++;g.z++;
    pencil(a,b,6,guest?5:14);pencil(b,c,4,guest?7:16);
    pencil(c,c,4,1);pencil(c,g,3,15);
    Point thumb=pr(grip.x-dir,grip.y-k*2,grip.z+2);
    pencil(g,thumb,2,16);
    if(guest){
        a.y-=2;b.y-=2;c.y--;
        pencil(a,b,1,14);pencil(b,c,1,14);
    }
}

/* Grounded legs, torso, forearms, props and head. The two women face each
 * other along the room's X axis. Distances along X use each figure's
 * forward vector so the book and cups still face them in the reverse cut. */
static void resident(int x,int y,int dir,int pose,int guest){
    int seat=pose==3||pose==6||pose==8,low=pose==2||pose==4;
    int r=current()->kasandra.room;
    int night=!guest&&readout(280,0)&&readout(282,0);
    int job=night?readout(298,0):0,stage=night?readout(333,0):0;
    int cot=pose==4&&job==2,shoe=pose==2&&job==4,cat=pose==2&&job==6;
    int wash=pose==7&&(job==1||job==7),oil=pose==7&&job==3;
    int fur=cat?readout(299,0):0,tucked=fur==1||fur==2;
    int bedcat=cat&&(readout(308,r)&2)&&tucked;
    int deepcat=cat&&!bedcat&&r>=512;
    /* The post, laundry, cot and animal are fixed. Move the feet into
     * reach before solving for each elbow. Keep the worker off the cot. */
    if(cot){x=151;y=stage==1?241:229;}
    if(oil){x=73;y=96;}
    if(cat){
        x=bedcat?117:200;
        y=bedcat?240:260;
        low=!(bedcat||deepcat);
    }
    int hip=seat?26:low?17:41,bend=low?12:seat?4:0;
    if(pose==2)bend=shoe?15:14;
    if(oil||pose==9||pose==6)bend=6;
    if(wash)bend=3;
    if(cat)bend=bedcat?8:10;
    int top=hip+(int)kas_isqrt((unsigned)(23*23-bend*bend)),head=top+11;
    int rope=0;
    if(wash){
        int sag=(readout(308,r)&1)?(readout(332,r)>0?19:12):5;
        rope=143-sag*(118-32)*(200-118)/(84*84);
    }
#define FIG(l,v,h) x+dir*(l),y+(v),h
#define ARM(l,v,h,L,V,H,d,s) sc_line(FIG(l,v,h),FIG(L,V,H),d,s)
    if(seat){
        for(int k=-1;k<=1;k+=2)
            for(int i=-1;i<=1;i+=2)
                sc_tube(x+k*7,y+i*7,0,2,20,2,9);
        sc_tube(x,y,19,2,4,12,10);
    }
    sc_disk(x,y,2,2,11,1);
    for(int k=-1;k<=1;k+=2){
        int knee=seat?18:low?(k<0?8:20):k*4;
        int z=seat?23:low?(k<0?6:19):22;
        int heel=seat?16:low?(k<0?-10:18):k*6;
        ARM(0,k*4,hip,knee,k*5,z,11,0);
        ARM(knee,k*5,z,heel,k*6,6,10,0);
        ARM(0,k*8,hip+1,knee,k*9,z+1,1,15);
        ARM(knee,k*9,z,heel,k*10,5,1,14);
        ARM(heel-2,k*6,4,heel+7,k*6,3,6,1);
        ARM(heel-2,k*8,1,heel+7,k*8,1,1,16);
    }
    ARM(0,0,hip+1,bend,0,top-2,20,0);
    ARM(bend,-8,top-1,bend,8,top-1,11,0);
    for(int i=-7;i<=7;i+=2)
        ARM(0,i,hip+3,bend,i,top-3,6,guest?2:12);
    for(int k=-1;k<=1;k+=2){
        ARM(-2,k*10,hip+1,bend,k*11,top,1,16);
        ARM(1,k*8,hip+3,bend,k*10,top-4,2,3);
        Point hand;
#define GRIP(f,b,h) ((Point){FIG(f,b,h)})
        if(pose==9){
            /* The first plank has no centre bolt yet. Support its face
             * above and below the future joint. Later the ring spanner
             * sits on the outboard washer at x=277. */
            if(stage==2)hand=k<0?GRIP(19,-17,74):GRIP(19,-2,51);
            else hand=k<0?GRIP(24,-17,73):GRIP(19,-4,53);
        }else if(pose==8){
            hand=k<0?GRIP(24,-10,33):GRIP(22,3,47);
        }else if(oil){
            /* Steady the upright. Turn the little ring on the reservoir. */
            hand=k<0?GRIP(13,-5,78):GRIP(28,9,67);
        }else if(wash){
            /* A notched prop lets a standing woman lift washing to the
             * line. Both grips fall on its shaft, even while it sags. */
            int h=k<0?83:53;
            hand=GRIP(16,7-(h-38)*33/(rope-38),h);
        }else if(pose==7){
            int step=readout(191,0);
            int key=step==4||step==6?2:3;
            ChimeSwing mobile=chime_swing(step,key);
            if(k>0){
                hand=mobile.bow;
                if(step==3){hand.x=mobile.hook.x+7;hand.z=mobile.hook.z-19;}
            }else hand=GRIP(15,-5,step==6?47:55);
            if(k>0&&(step==3||step==4)){
                Point bow=pr(hand.x,hand.y,hand.z);
                Point slack=pr(FIG(18,3,51)),end=pr(FIG(15,-5,55));
                pencil(end,slack,3,0);pencil(slack,bow,3,0);
                pencil(end,slack,1,16);pencil(slack,bow,1,16);
            }
        }else if(cot){
            /* Unbuckle the bedroll, then steady the rail. */
            if(stage==1)hand=k<0?GRIP(8,14,30):GRIP(15,23,35);
            else hand=k<0?GRIP(8,16,35):GRIP(24,21,stage==2?37:44);
        }else if(cat){
            int wet=hi(0,(survey_mm+10)/20);
            int pad=bedcat?44:hi(deepcat?47:31,wet+11);
            if(k>0)hand=GRIP(bedcat?13:22,bedcat?39:23,pad+(tucked?18:22));
            else hand=GRIP(12,-9,hip+2);
        }else if(shoe){
            hand=GRIP(31,3*k,k<0?10:14);
        }else if(pose==2){
            hand=k<0?GRIP(29,-6,12):GRIP(34,1,14);
        }else if(pose==3){
            hand=GRIP(19,11*k,top-4);
        }else if(pose==4){
            hand=GRIP(27,7*k,k<0?35:30);
        }else if(pose==5){
            hand=k<0?GRIP(9,-7,head-3):GRIP(8,10,top-17);
        }else if(pose==6){
            /* The handles face the two sitters at x=187 and x=227.
             * If a cup is missing, leave the hand on the table edge. */
            hand=k<0&&day.cups>guest?GRIP(26,-2,35):GRIP(22,8*k,29);
        }else hand=GRIP(k<0?11:9,3*k,44);
        posed_arm(GRIP(bend,k*9,top),hand,dir,k,guest);
#undef GRIP
    }
    if(wash){
        ARM(16,7,38,16,-26,rope,4,0);
        ARM(16,7,38,16,-26,rope,1,16);
        for(int k=-1;k<=1;k+=2)
            ARM(16,-25,rope-4,16+k*3,-27,rope+3,2,15);
    }
    if(shoe){
        ARM(31,3,9,31,3,18,3,1);
        ARM(31,3,9,31,3,18,1,16);
    }
    if(pose==9&&stage!=2){
        sc_ring(FIG(19,-12,66),0,6,4,0);
        sc_ring(FIG(19,-12,66),0,6,1,16);
        ARM(19,-9,61,19,-2,49,4,0);
        ARM(19,-9,61,19,-2,49,1,16);
    }
    if(pose==8){
        sc_box(FIG(14,-15,26),FIG(37,15,30),6);
        sc_box(FIG(17,-13,30),FIG(32,13,31),15);
        sc_tube(FIG(30,-13,33),1,26,3,14);
        sc_ring(FIG(30,-13,33),1,3,1,1);
        sc_ring(FIG(30,13,33),1,3,1,1);
        for(int j=0;j<9;j++){
            int a=18+(j*5)%10,b=2*j-8;
            ARM(a,b,32,a+1,b,32,2,0);
        }
        ARM(23,3,32,21,3,55,3,0);
        ARM(23,3,32,21,3,55,1,16);
        sc_ring(FIG(21,3,56),1,2,1,16);
    }
    if(pose==3){
        for(int k=-1;k<=1;k+=2){
            sc_quad(FIG(17,0,top-8),FIG(17,11*k,top-6),
                    FIG(27,12*k,top+6),FIG(27,0,top+4),16);
            for(int j=0;j<4;j++)
                ARM(19+j*2,k*2,top-5+j*2,19+j*2,k*9,top-4+j*2,1,1);
            ARM(17,11*k,top-6,27,12*k,top+6,1,0);
        }
        ARM(17,0,top-8,27,0,top+4,1,2);
    }
    if(pose==2&&!cat&&!shoe){
        sc_box(FIG(25,-12,2),FIG(40,10,10),6);
        ARM(30,-6,11,39,6,16,3,16);
        sc_ring(FIG(40,7,16),1,4,1,16);
    }
    if(pose==4&&!cot){
        sc_tube(FIG(27,0,22),2,14,8,12);
        sc_ring(FIG(26,0,36),1,6,1,16);
        ARM(31,0,26,43,0,34,4,9);
        ARM(43,0,34,46,0,29,1,16);
    }
    if(guest){
        for(int i=-10;i<=10;i++)
            ARM(-6,i,top,-10,i,hip-11,3,4+(i%3==0?3:0));
        ARM(-10,-10,hip-11,-10,10,hip-11,1,15);
        ARM(bend,-8,top+2,bend,8,top+2,4,16);
    }
    int u=bend+(low?6:seat?4:2);
    ARM(bend,0,top-2,u,0,head,8,10);
    /* Face and bangs are upright at every angle. */
    Point a=pr(FIG(u,0,head));
    int s=(angle==0||angle==3?-1:1)*dir;
    int front=(angle<2)==(dir>0);
#define TIP(l,h) ((Point){a.x+s*(l),a.y-(h),a.z+(h)})
#define F(l,h,L,H,d,v) pencil(TIP(l,h),TIP(L,H),d,v)
    sprite_plane=a.z+a.y+2;
    F(-3,2,-2,-1,20,0);F(-7,1,-11,-10,9,0);
    if(front){
        F(1,3,3,-4,10,16);F(0,1,7,1,1,0);
        F(4,0,5,0,1,0);F(7,0,9,-3,1,16);
        F(5,-5,7,-5,1,0);F(4,-6,2,-8,1,14);
    }
    for(int i=0;i<10;i++){
        int l=-11+i*2,h=9-(i-5)*(i-5)/5;
        int c=guest?(i%4==0?12:1):i%3?16:8;
        F(-2,10,l,h,1,c);
        if(front&&i>5){F(l,h,l+1,h-3,1,c);continue;}
        int end=guest?-12:-10-roll(813+i,11);
        int X=l-2;
        F(l,h,X,-1,1,c);F(X,-1,X+(guest?0:2),-6,1,c);
        F(X+(guest?0:2),-6,X-2,end,1,c);
    }
    if(guest)F(-11,-12,front?-2:6,-12,1,16);
    F(-10,5,-4,10,1,16);F(-4,10,6,8,1,16);
    sprite_plane=0;
#undef F
#undef TIP
#undef ARM
#undef FIG
}
static void dozing(int r,int x,int made){
    /* A completed folding cot leaves just enough space at the southern
     * edge for the cat. Elsewhere keep the original bench and coat. */
    int cot=r==0&&readout(81,0)<2;
    int shared=made&&readout(283,0)==r&&(readout(299,0)==1||readout(299,0)==2);
    int u=made?83:cot?117:x,v=made?(shared?260:268):cot?119:96;
    int z=made?48:cot?37:water==2?18:water?9:3;
    int dx=made||cot,dy=1-dx;
#define BED(t,b,h) u+dx*(t)-dy*(b),v+dy*(t)+dx*(b),z+(h)
    if(!cot&&!made)sc_box(BED(-13,-14,-2),BED(76,14,1),4);
    sc_line(BED(10,0,8),BED(41,0,8),19,0);
    sc_line(BED(0,0,8),BED(4,0,8),15,2);
    for(int i=-6;i<=6;i+=2){
        sc_line(BED(1,i,14),BED(-6,i,12),2,16);
        sc_line(BED(-6,i,12),BED(-9,2*i,3),1,14);
        sc_line(BED(2,i,13),BED(6,i,5),1,10);
    }
    if(made){
        /* Hair spread over the pillow, cheek turned towards the south edge. */
        sc_line(BED(-2,0,9),BED(2,0,11),20,0);
        sc_line(BED(3,3,12),BED(6,5,11),10,15);
        sc_line(BED(2,6,15),BED(5,7,14),1,0);
        sc_line(BED(5,8,13),BED(7,8,12),1,16);
        for(int i=-6;i<6;i+=3){
            sc_line(BED(-4,i,17),BED(-9,i+2,12),1,16);
            sc_line(BED(-9,i+2,12),BED(-11,i+3,6),1,14);
        }
    }
    for(int k=-1;k<=1;k+=2){
        sc_line(BED(8,3*k,10),BED(3,11*k,4),5,15);
        sc_line(BED(45,5*k,7),BED(69,6*k,4),9,1);
        sc_line(BED(62,7*k,9),BED(70,9*k,7),2,16);
        sc_quad(BED(11,0,18),BED(61,0,11),BED(60,15*k,2),BED(14,14*k,3),6);
        for(int i=14;i<=59;i+=4)
            sc_line(BED(i,0,19-(i-11)/7),BED(i,15*k,3),1,i%5?11:1);
    }
    sc_line(BED(11,-14,3),BED(11,0,19),3,16);
    sc_line(BED(11,14,3),BED(11,0,19),3,16);
#undef BED
}
/* The four keys in the picture. Each bow and bit is drawn in its own
 * hanging plane. The double stroke keeps the brass highlight visible in
 * either direction, even seen through the bars or against the windows. */
/* A round wire has a bright crest slightly nearer than its edges.
 * Bias the engraving along the viewing ray to put the highlight on
 * top of the cylinder instead of burying it inside the black outline. */
static void wire_line(int x,int y,int z,int u,int v,int h,int width,int ink){
    Point a=pr(x,y,z),b=pr(u,v,h);
    if(ink){a.z+=8;b.z+=8;}
    pencil(a,b,width,ink);
}
static void thread(int x,int y,int z,int u,int v,int h){
    sc_line(x,y,z,u,v,h,3,0);
    wire_line(x,y,z,u,v,h,1,16);
}
static void brass_key(int x,int y,int z,int i,int lean){
    int l=(i&1)?19:22;
    int dir=lean>2?-1:lean<-2?1:i==1?-1:1;
    /* Bow, shoulder, shaft and two teeth. Tilt increases towards the tip. */
#define KEY(u,h) x+(u)+(h)*lean/24,y,z-(h)
    for(int pass=0;pass<2;pass++){
        int w=pass?1:4,v=pass?16:0;
        wire_line(KEY(0,4),KEY(0,l),w+1,v);
        wire_line(KEY(0,l-5),KEY(dir*5,l-5),w,v);
        wire_line(KEY(0,l-2),KEY(dir*5,l-2),w,v);
        wire_line(KEY(dir*5,l-4),KEY(dir*5,l-3),w,v);
        wire_line(KEY(-2,6),KEY(2,6),w,v);
        if(i&1){
            for(int t=0;t<256;t+=16)
                wire_line(KEY(cosine(t,6),sine(t,5)),KEY(cosine(t+16,6),sine(t+16,5)),w,v);
        }
        else{
            /* A pierced trefoil, one continuous outline. */
            static const int8_t curve[][2]={
                {0,4},{-4,4},{-6,2},{-6,-1},{-4,-3},{-2,-3},
                {-3,-5},{-2,-7},{0,-8},{2,-7},{3,-5},{2,-3},
                {4,-3},{6,-1},{6,2},{4,4},{0,4}};
            for(int j=0;j<16;j++)
                wire_line(KEY(curve[j][0],curve[j][1]),KEY(curve[j+1][0],curve[j+1][1]),w,v);
        }
    }
    wire_line(KEY(-2,8),KEY(2,8),1,15);
#undef KEY
}
static void key_chime(int stage){
    /* A free-standing vent on the south rail. Its narrow legs remain
     * when the camera cuts away the adjacent wall. */
    int x=104,y=284;
    for(int j=-1;j<=1;j+=2){
        int a=x+j*46;
        sc_box(a-5,y-4,0,a+5,y+21,6,7);
        sc_tube(a,y+10,4,2,139,3,7);
        sc_tube(a,y+10,4,2,21,4,9);
        sc_line(a,y+10,114,a,y-2,137,4,2);
        sc_line(a+1,y+10,114,a+1,y-2,137,1,16);
    }
    sc_box(x-48,y-5,138,x+48,y+17,151,5);
    for(int j=-1;j<=1;j+=2){
        int a=y+6+j*12;
        wire_line(x-47,a,150,x+47,a,150,1,16);
        wire_line(x-47,a,139,x+47,a,139,1,16);
        for(int k=-40;k<=40;k+=5)
            thread(x+k-1,a,141,x+k+1,a,147);
    }
    for(int k=-40;k<=40;k+=5){
        thread(x+k,y-2,152,x+k,y+14,152);
        if(day.sun)wire_line(x+k+2,y-2,152,x+k+2,y+14,152,2,16);
    }
    for(int j=-1;j<=1;j+=2)
        for(int k=-1;k<=1;k+=2)
            sc_disk(x+j*44,y+6+k*13,145,1,2,16);
    sc_ring(x,y,137,1,4,3,0);sc_ring(x,y,137,1,4,1,16);
    if(stage<6){
        /* A low pair of clamps holds the stick at hand height while
         * the knots are being tied. Chalk marks the intended top eye. */
        for(int j=-1;j<=1;j+=2){
            sc_tube(x+46*j,y+10,88,0,-7*j,3,9);
            sc_tube(x+46*j,y+10,83,2,9,5,11);
        }
        for(int j=-1;j<=1;j+=2){
            int a=x+j*40;
            sc_line(a,y+10,87,a,y-3,87,4,2);
            sc_line(a,y+10,88,a,y-3,88,1,16);
            sc_line(a,y-3,87,a,y-3,94,3,7);
            wire_line(x-7*j,y-5,141,x+7*j,y-5,150,2,16);
        }
    }
    if(stage==1)return;
    if(stage==3){
        int a=x+46;
        sc_tube(a,y+10,45,2,21,6,11);
        for(int j=0;j<2;j++)
            sc_tube(a,y+10,44+20*j,2,3,9,5);
        for(int h=48;h<63;h+=3)sc_ring(a,y+10,h,2,6,1,15);
        thread(a,y+4,53,a+8,y,38);
        thread(a+8,y,38,a+5,y-1,31);
    }
    int hung=stage==6,bar=hung?120:91;
    if(hung){
        for(int j=-1;j<=1;j+=2)thread(x,y,134,x+j*32,y,bar);
    }
    /* A curved stick and the pale knot near either broken end. */
    for(int k=-40;k<40;k+=8){
        int h=bar+2-square(k)/500;
        int l=bar+2-square(k+8)/500;
        sc_line(x+k,y,h,x+k+8,y,l,6,0);
        sc_line(x+k,y,h+1,x+k+8,y,l+1,3,9);
        wire_line(x+k,y,h+2,x+k+8,y,l+2,1,16);
    }
    for(int j=-1;j<=1;j+=2){
        for(int k=30;k<=34;k+=3)sc_ring(x+k*j,y,bar,0,3,1,16);
        sc_line(x+40*j,y,bar-2,x+43*j,y-3,bar+3,3,10);
    }
    /* Wind and local machinery drive a shared gust. Shorter strings
     * swing faster. Keep the drop to the arc of each individual cord. */
    for(int i=0;i<4;i++){
        ChimeSwing key=chime_swing(stage,i);
        int a=key.hook.x,h=key.hook.z;
        sc_ring(a,y,h,0,3,2,0);sc_ring(a,y,h,0,3,1,16);
        if(stage>=4)thread(a,y,h-1,key.bow.x,key.bow.y,key.bow.z+(i%2?5:8));
        else{
            thread(a,y-3,h,a,y-5,h-5);
            if(stage==3){
                thread(a+6,y,h,a+7,y-4,h-chime_span[i]);
                thread(a+7,y-4,h-chime_span[i],a+4,y-3,h-chime_span[i]-4);
            }
        }
        brass_key(key.bow.x,key.bow.y,key.bow.z,i,key.lean);
    }
}

/* The travelling stool becomes a writing surface. The last action marks
 * the heading. The two leaves acquire another line each time Kas stops
 * here. The slips are tucked below the seat when it carries the lamp. */
static void field_book(int count,int kind){
    int x=stool_x(),y=249;
    if(lamp){
        for(int i=0;i<lo(count,3);i++)
            sc_box(x-21+i,y-12+i,28+i,x-12+i,y+7+i,29+i,14);
        return;
    }
    sc_box(x-18,y-12,27,x+18,y+11,30,1);
    for(int j=-1;j<=1;j+=2){
        int a=x+j*16;
        sc_quad(x,y-11,31,a,y-11,34,a,y+10,34,x,y+10,31,16);
        sc_line(a,y-11,34,a,y+10,34,1,1);
        int page=(count-1)/10,lines=lo(5,hi(0,1+(count-1)%10-(j<0?0:5)));
        if(lines){
            int span=4+kind%5;
            wire_line(x+2*j,y-9,32,x+(2+span)*j,y-9,34,2,0);
        }
        for(int k=0;k<lines;k++){
            int b=y-6+k*3,u=roll(711+page*23+j*7+k,6);
            sc_line(x+2*j,b,32,x+(13-u)*j,b,34,1,1);
        }
    }
    sc_line(x,y-10,32,x,y+12,32,1,1);
    sc_line(x,y+12,32,x+1,y+18,24,2,14);
    sc_line(x+6,y-8,35,x+14,y+9,35,2,0);
    sc_line(x+6,y-8,35,x+7,y-6,35,1,16);
}

#include "tin_ink.inc"
static void live_scene(int r,int x,int y){
    int mouse=readout(201,0)==1;
    tin_sky=mouse&&!r?readout(205,0):0;
    int piercing=mouse&&current()->kasandra.room==r&&readout(193,r)==10&&
        readout(202,0)==r&&readout(203,0)==2&&readout(204,0)==r;
    int rail=readout(190,0)==r?220:278;
    if(mouse)tin_scene(r,piercing,rail);
    int phase=readout(150,0);
    int at_home=r==0&&phase==2;
    collector();governor();moth_flight();
    if(day.tree)plant();
    if(day.cups)tea_service(phase);
    int fitting=0;
    if(readout(180,0)>0){
        int n=readout(192,r),k=readout(193,r);
        if(n>0&&k>=0)field_book(n,k);
        if(readout(190,0)==r&&readout(191,0)>0){
            key_chime(readout(191,0));
            if(day.act==2&&k==6)fitting=lo(readout(191,0),6);
        }
    }
    pen=1;
    if(day.guest){
        if(at_home)resident(253,216,-1,6,1);
        else if(!r)resident(274,117,-1,0,1);
        else resident(320-x,118,x<160?-1:1,0,1);
    }
    if(current()->kasandra.room!=r)return;
    if(readout(280,0)&&readout(282,0)&&!at_home)night_pose(r,x,y);
    else if(piercing)resident(141,rail,-1,8,0);
    else if(at_home)resident(161,216,1,6,0);
    else if(day.act==1)dozing(r,x,0);
    else if(fitting==1)resident(102,268,-1,2,0);
    else if(fitting){
        static const int reach[7]={0,0,141,149,93,114,105};
        resident(reach[fitting],271,fitting==2||fitting==3?-1:1,7,0);
    }
    else if(day.act==2)resident(108,51,1,2,0);
    else if(day.act==3)resident(x,y,x<160?1:-1,3,0);
    else if(day.act==4&&day.tree){
        int left=travel==2;
        resident(left?165:257,268,left?1:-1,4,0);
    }else if(day.act>=4)resident(x,y,x<160?-1:1,5,0);
    else kasandra(x,y);
}
