/* The Watershed. Survey fittings on the same 20 mm grid as the timber,
 * masonry and people. Keep them in the depth field for the light, shadows
 * and reflections in engrave(). No instrument stores its own history. */

/* Three hollow scoops. Each bowl opens along its tangent to the spindle.
 * The four ribs from rim to heel turn with the cups, including in reverse
 * views in which we see the dark inside of the pressing. */
static void survey_rotor(int x,int y,int z,int air){
    int phase=roll(6731,256)+day.minute*air/4;
    sc_tube(x,y,z-13,2,16,2,10);
    for(int i=0;i<3;i++){
        int a=phase+85*i,u=x+cosine(a,18),v=y+sine(a,18);
        int h=u+sine(a,6),k=v-cosine(a,6);
        sc_line(x,y,z,u,v,z,3,0);
        sc_line(x,y,z+1,u,v,z+1,1,16);
        for(int j=0;j<256;j+=32){
            int r=cosine(j,5),s=cosine(j+32,5);
            int X=u+cosine(a,r),Y=v+sine(a,r),Z=z+sine(j,5);
            int A=u+cosine(a,s),B=v+sine(a,s),C=z+sine(j+32,5);
            sc_quad(X,Y,Z,A,B,C,h+cosine(a,s/2),k+sine(a,s/2),z+sine(j+32,3),
                    h+cosine(a,r/2),k+sine(a,r/2),z+sine(j,3),7+sine(j+16,7));
            sc_line(X,Y,Z,A,B,C,1,16);
            if(!(j%64))sc_line(X,Y,Z,h,k,z,1,0);
        }
        sc_line(h,k,z-2,h,k,z+2,4,1);
    }
    sc_tube(x,y,z-3,2,7,4,11);
}

/* The southeast staff has enamel scales on all four sides. A long tooth
 * is 200 mm and a short one is 100 mm. The float can slide down while a
 * narrow salt line stays behind at the peak. */
static void survey_staff(int r,int waterline,int peak,int light,int air){
    int x=282,y=282;
    int temp=readout(244,r);
    sc_box(x-8,y-8,0,x+8,y+8,51,3);
    for(int w=0;w<4;w++){
        /* Turn a face about the staff, not about the room. */
#define STAFF(t,h,z) x-160+wx(w,160+(t),160-(h)),y-160+wy(w,160+(t),160-(h)),(z)
        sc_line(STAFF(-6,9,2),STAFF(-6,9,48),2,15);
        sc_line(STAFF(7,9,2),STAFF(7,9,49),1,9);
        for(int z=5;z<=45;z+=5)
            sc_line(STAFF(-6,10,z),STAFF(z%10?0:5,10,z),1,16);
        if(peak>waterline+2){
            sc_line(STAFF(-8,11,peak-1),STAFF(8,11,peak-1),2,0);
            sc_line(STAFF(-8,11,peak),STAFF(8,11,peak),1,16);
        }
#undef STAFF
    }
    /* A hollow cork collar and four small brass pins in the corners. */
    int f=hi(2,waterline+1);
    for(int j=-1;j<=1;j+=2){
        sc_box(x-14,y+12*j-2,f,x+14,y+12*j+2,f+3,13);
        sc_box(x+12*j-2,y-10,f,x+12*j+2,y+10,f+3,13);
        for(int i=-1;i<=1;i+=2)
            sc_disk(x+12*i,y+12*j,f+4,2,2,0);
    }
    if(waterline>0){
        sc_ring(x,y,waterline+1,2,20,1,0);
        sc_ring(x,y,waterline+2,2,21,1,15);
    }
    sc_box(x-10,y-10,49,x+10,y+10,54,8);
    sc_tube(x,y,54,2,46,5,8);
    /* The two thermometer dials each run clockwise when read from their
     * own side of the case. The end marks are at 0 and 40 degrees C. */
    sc_tube(x,y-6,72,1,12,17,7);
    int needle=144-lo(400,hi(0,temp))*160/400;
    for(int side=-1;side<=1;side+=2){
        int b=y+side*7;
        sc_disk(x,b,72,1,15,16);
        sc_ring(x,b,72,1,15,2,0);
        sc_ring(x,b,72,1,17,1,15);
        b+=side;
        for(int j=0;j<=8;j++){
            int a=144-j*20;
            sc_line(x+side*cosine(a,13),b,72+sine(a,13),
                    x+side*cosine(a,j%2?11:9),b,72+sine(a,j%2?11:9),1,0);
        }
        sc_line(x,b+side,72,x+side*cosine(needle,11),b+side,72+sine(needle,11),2,0);
        sc_disk(x,b+side,72,1,3,0);
        sc_disk(x,b+2*side,72,1,1,16);
        sc_line(x-6,b,66,x+6,b,66,1,0);
    }
    /* A fluted glass cell catches daylight, dimming under cover. */
    sc_tube(x,y,89,2,3,9,9);
    sc_tube(x,y,92,2,10,7,3+light*13/100);
    for(int a=0;a<256;a+=32){
        int u=x+cosine(a,8),v=y+sine(a,8);
        sc_line(u,v,91,u,v,103,1,0);
    }
    sc_tube(x,y,102,2,3,10,8);
    survey_rotor(x,y,116,air);
}

/* A fixed iron apron at the pivot of each real door. It survives when
 * the wall is cut away. The raised cleats run along the path of travel.
 * Only the outgoing watercourse has a split arrow in the grate. */
static void survey_sill(int w,int t,int wet,int peak,int out,int flow,int silt){
    beam(t-29,1,0,t+29,24,6,3);
    beam(t-26,2,6,t+26,23,7,0);
    for(int i=-23;i<=23;i+=5){
        rib(t+i,3,8,t+i,22,8,2,6);
        rib(t+i,3,9,t+i,22,9,1,16);
    }
    for(int j=-1;j<=1;j+=2){
        int u=t+31*j;
        beam(u-3,12,0,u+3,22,24,5);
        beam(u-4,11,22,u+4,23,26,9);
        face(u,23,15,2,16);
        /* The witness strip stands clear of the jamb even when the
         * wall is removed. Both rods stay in place in a dry room. */
        pole(u,19,24,21,2,8);
        pole(u,19,43,4,4,12);
        if(peak){
            beam(u-4,15,peak-1,u+4,24,peak+1,1);
            rib(u-4,25,peak,u+4,25,peak,2,16);
        }
    }
    if(out){
        for(int j=-1;j<=1;j+=2){
            rib(t,5,10,t+12*j,18,10,5,0);
            rib(t,5,11,t+12*j,18,11,2,16);
        }
    }
    if(wet>0||flow>0){
        /* Short broken menisci. An active spillway pulls a wake across
         * the threshold. Frozen pictures are tied to the selected minute. */
        for(int j=-24;j<24;j+=9){
            int h=25+roll(w*701+j,4);
            rib(t+j,h,wet+1,t+j+7,h,wet+1,1,16);
        }
        if(out&&flow>0){
            int lines=3+lo(9,flow/70),pace=2+lo(9,flow/88);
            for(int j=0;j<lines;j++){
                int offset=roll(1074+j,37)-18;
                int h=52-(day.minute*pace+roll(1048+j,38))%38;
                int z=hi(3,wet+1),tail=h+6+roll(398+j,9);
                rib(t+offset/2,h,z,t+offset,tail,z,2,1);
                rib(t+offset/2,h,z+1,t+offset,tail,z+1,1,16);
            }
        }
    }
    /* Gravel caught along the lip persists on the exposed deck. */
    for(int j=0;j<5*silt;j++){
        int i=1213+w*63+j*3,a=t+roll(i,53)-26,h=26+roll(i+1,9);
        int size=1+roll(i+2,3);
        sc_disk(ON(a,h,2),2,size,1);
        rib(a-1,h,3,a+1,h,3,1,16);
    }
}

/* Deposits on the two standing elevations. Use the face of the timber
 * below the rail, then follow the masonry behind it. Keep the untouched
 * breaks where individual joints, pipes or door frames project forward. */
static void survey_strand(int w,int peak,int silt){
    int h=peak<=5||(peak>=20&&peak<=25)?8:3;
    for(int i=24;i<290;i+=13){
        int span=6+roll(w*867+i,8);
        rib(i,h,peak,i+span,h,peak,2,1);
        rib(i,h+1,peak+1,i+span,h+1,peak+1,1,15);
        for(int j=0;j<silt;j++){
            int t=i+roll(w*113+i+j,span);
            int z=lo(peak,2+roll(w*85+i-j,5));
            rib(t,h,peak-1,t,h,peak-z,1,j==1?12:3);
        }
    }
}

/* A square street hatch with grab rails. The lower floors have their
 * own stair or lift built into the district furnishing. */
static void survey_hatch(void){
    sc_box(26,185,0,60,219,4,8);
    sc_box(29,188,4,57,216,5,0);
    for(int i=1;i<=4;i++){
        int x=31+i*5;
        sc_line(x,190,6,x,214,6,2,14-i*3);
    }
    for(int j=-1;j<=1;j+=2){
        int y=202+13*j;
        sc_tube(30,y,4,2,47,2,9);
        sc_tube(30,y,51,0,13,2,13);
        sc_tube(43,y,34,2,17,2,10);
        sc_line(29,y,8,29,y,50,1,16);
    }
    for(int z=8;z<=34;z+=10){
        sc_line(30,189,z,30,215,z,4,0);
        sc_line(30,189,z+1,30,215,z+1,2,16);
    }
}

/* At the bottom of the stack, a slotted outfall replaces the street
 * hatch. The same eddy also forms over each flooded stair opening. */
static void survey_outlet(int x,int y){
    sc_tube(x,y,0,2,4,19,4);
    sc_disk(x,y,5,2,16,0);
    for(int j=0;j<256;j+=16)
        sc_line(x+cosine(j,4),y+sine(j,4),6,x+cosine(j,16),y+sine(j,16),6,2,13);
    sc_ring(x,y,7,2,10,1,0);
    sc_ring(x,y,7,2,17,1,16);
}
static void survey_eddy(int x,int y,int wet,int flow){
    int phase=day.minute*(4+lo(14,flow/80));
    for(int j=0;j<256;j+=64)for(int k=0;k<18;k++){
        int a=j+phase+k*9,r=5+k;
        sc_line(x+cosine(a,r),y+sine(a,r),wet+2,
                x+cosine(a+9,r+1),y+sine(a+9,r+1),wet+2,1,k%4?16:0);
    }
}

static void survey_ink(int r){
    int to=readout(236,r);
    int down=to<0?0:street(r,to,6);
    int wet=(survey_mm+10)/20,peak=(readout(242,r)+10)/20;
    int flow=readout(249,r),silt=readout(258,r);
    int light=readout(246,r),air=readout(247,r);
    survey_staff(r,wet,peak,light,air);
    if(peak>2&&silt){
        survey_strand((angle+2)&3,peak,silt);
        survey_strand((angle+3)&3,peak,silt);
    }
    for(int w=0;w<4;w++)if(survey_wall&(1<<w)){
        int t=64+roll(1002+500*w,3)*96;
        survey_sill(w,t,wet,peak,down==(1<<w),flow,silt);
    }
    if(r<512&&(survey_wall&32))survey_hatch();
    if(to<0)survey_outlet(43,202);
    if(flow){
        if((to<0||(down==32&&r<512))&&wet>=7)survey_eddy(43,202,wet,flow);
        if(down==32&&r>=512&&wet>=10)survey_eddy(105,143,wet,flow);
    }
}
